use crate::network::{Network, Registration, Slot, TrackLabels, CAPACITY};
use arc_swap::{ArcSwap, ArcSwapOption};
use nih_plug::params::internals::LinkedParam;
use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;
use std::{
    collections::{BTreeMap, HashMap},
    ops::Deref,
    sync::{
        atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering},
        Arc, Mutex, OnceLock,
    },
};

pub fn float(name: &str, default: f32, min: f32, max: f32, unit: &'static str) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min, max })
        .with_unit(unit)
        .with_value_to_string(formatters::v2s_f32_rounded(1))
}

#[derive(Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicGroup {
    #[name = "Voice"]
    #[id = "voice"]
    Voice,
    #[name = "Other"]
    #[id = "other"]
    Other,
    #[name = "Drums"]
    #[id = "drums"]
    Drums,
}

#[derive(Params)]
pub struct MicParams {
    #[id = "weight"]
    pub weight: FloatParam,
    #[id = "sweight"]
    pub spectral_weight: FloatParam,
    #[id = "eqblend"]
    pub eq_blend: FloatParam,
    #[id = "midich"]
    pub midi_channel: IntParam,
    #[id = "midicc"]
    pub midi_cc: IntParam,
    #[id = "group"]
    pub group: EnumParam<MicGroup>,
    #[persist = "midi-weight"]
    pub midi_value: Arc<AtomicI32>,
    #[persist = "mic-name"]
    pub name: Mutex<String>,
}

impl MicParams {
    fn new(index: usize) -> Self {
        let midi_value = Arc::new(AtomicI32::new(-1));
        let reset = midi_value.clone();
        Self {
            weight: float(
                &format!("Mic {} weight", index + 1),
                0.0,
                -12.0,
                12.0,
                " dB",
            )
            .with_callback(Arc::new(move |_| {
                reset.store(-1, Ordering::Relaxed);
            })),
            spectral_weight: float("Spectral weight", 0.0, -12.0, 12.0, " dB"),
            eq_blend: float("EQ blend", 0.0, -100.0, 100.0, " %"),
            midi_channel: IntParam::new("MIDI channel", 1, IntRange::Linear { min: 0, max: 16 })
                .with_value_to_string(Arc::new(|value| {
                    if value == 0 {
                        "Off".into()
                    } else {
                        value.to_string()
                    }
                }))
                .with_string_to_value(Arc::new(|value| {
                    let value = value.trim();
                    if value.eq_ignore_ascii_case("off") {
                        Some(0)
                    } else {
                        value.parse().ok()
                    }
                })),
            midi_cc: IntParam::new(
                "Weight CC",
                20 + index as i32,
                IntRange::Linear { min: 0, max: 119 },
            ),
            group: EnumParam::new(format!("Mic {} group", index + 1), MicGroup::Voice),
            midi_value,
            name: Mutex::new(format!("MIC {:02}", index + 1)),
        }
    }

    pub fn is_voice(&self) -> bool {
        self.group.value() == MicGroup::Voice
    }

    pub fn is_drums(&self) -> bool {
        self.group.value() == MicGroup::Drums
    }

    pub fn effective_weight(&self) -> f32 {
        match self.midi_value.load(Ordering::Relaxed) {
            value @ 0..=127 if self.midi_channel.value() != 0 => cc_weight(value as u8),
            _ => self.weight.value(),
        }
    }

    pub fn manual_edit(&self) {
        self.midi_value.store(-1, Ordering::Relaxed);
    }
}

/// MIDI 64 is exactly neutral; both endpoints reach the full priority range.
pub fn cc_weight(value: u8) -> f32 {
    if value <= 64 {
        (value as f32 - 64.0) * (12.0 / 64.0)
    } else {
        (value.min(127) as f32 - 64.0) * (12.0 / 63.0)
    }
}

#[derive(Params)]
pub struct SharedParams {
    #[id = "gbypass"]
    pub gain_bypass: BoolParam,
    /// Off by default. Enabling spectral processing reports FFT latency.
    #[id = "sbypass"]
    pub spectral_bypass: BoolParam,
    pub spectral_audition: AtomicBool,
    #[id = "samount"]
    pub spectral_amount: FloatParam,
    #[id = "scut"]
    pub spectral_cut: FloatParam,
    #[id = "slo"]
    pub spectral_low: FloatParam,
    #[id = "shi"]
    pub spectral_high: FloatParam,
    #[id = "satt"]
    pub spectral_attack: FloatParam,
    #[id = "srel"]
    pub spectral_release: FloatParam,
    #[id = "ssmooth"]
    pub spectral_smooth: FloatParam,
    #[id = "strength"]
    pub strength: FloatParam,
    #[id = "voices"]
    pub voices: IntParam,
    #[id = "thresh"]
    pub threshold: FloatParam,
    #[id = "hold"]
    pub hold: FloatParam,
    #[id = "fade"]
    pub fade: FloatParam,
    #[id = "assist"]
    pub assist: FloatParam,
    #[nested(array, group = "Microphones")]
    pub mics: [MicParams; CAPACITY],
}

impl Default for SharedParams {
    fn default() -> Self {
        Self {
            gain_bypass: BoolParam::new("Bypass gain sharing", false),
            spectral_bypass: BoolParam::new("Bypass spectral", true).non_automatable(),
            spectral_audition: AtomicBool::new(false),
            spectral_amount: float("Spectral duck amount", 100.0, 0.0, 100.0, " %"),
            spectral_cut: float("Spectral max cut", 9.0, 0.0, 24.0, " dB"),
            spectral_low: float("Spectral low frequency", 80.0, 20.0, 20000.0, " Hz"),
            spectral_high: float("Spectral high frequency", 12000.0, 20.0, 20000.0, " Hz"),
            spectral_attack: float("Spectral attack", 30.0, 5.0, 500.0, " ms"),
            spectral_release: float("Spectral release", 250.0, 20.0, 2000.0, " ms"),
            spectral_smooth: float("Spectral smoothing", 50.0, 0.0, 100.0, " %"),
            strength: float("Strength", 100.0, 0.0, 100.0, " %"),
            voices: IntParam::new(
                "Chorus above N (0 = off)",
                3,
                IntRange::Linear {
                    min: 0,
                    max: CAPACITY as i32,
                },
            ),
            threshold: float("Active microphone threshold", -40.0, -80.0, 0.0, " dBFS"),
            hold: float("Activity / chorus hold", 300.0, 50.0, 2000.0, " ms"),
            fade: float("Amount / chorus fade", 400.0, 20.0, 3000.0, " ms"),
            assist: float("Voice detection assist", 0.0, 0.0, 100.0, " %"),
            mics: std::array::from_fn(MicParams::new),
        }
    }
}

impl SharedParams {
    pub fn midi(&self, channel: u8, cc: u8, value: f32) {
        if channel >= 16 || cc >= 120 || !value.is_finite() {
            return;
        }
        let value = (value.clamp(0.0, 1.0) * 127.0).round() as i32;
        for mic in &self.mics {
            if mic.midi_channel.value() == channel as i32 + 1 && mic.midi_cc.value() == cc as i32 {
                mic.midi_value.store(value, Ordering::Relaxed);
            }
        }
    }
}

#[derive(Params)]
pub struct LocalParams {
    #[persist = "editor-state"]
    pub editor_state: Arc<ViziaState>,
    #[id = "mic"]
    pub mic: IntParam,
    // Low 7 bits hold the one-based mixer number, followed by the hardware input.
    #[persist = "auto-mic"]
    pub auto_mic: AtomicU32,
    #[id = "bypass"]
    pub bypass: BoolParam,
    #[persist = "strip-bypass"]
    strip_bypass: AtomicBool,
}

#[derive(Clone)]
pub struct GroupName {
    pub label: String,
    pub key: String,
}

impl GroupName {
    fn new(name: &str) -> Self {
        let label = name.trim().chars().take(28).collect::<String>();
        let key = label.to_lowercase();
        if key.is_empty() || key == "default" {
            Self {
                label: "Default".into(),
                key: String::new(),
            }
        } else {
            Self { label, key }
        }
    }
}

struct GroupRequest {
    name: GroupName,
    saved: Option<Arc<SharedParams>>,
}

pub struct Membership {
    pub network: Arc<Network>,
    pub index: Option<usize>,
    pub token: u64,
    pub name: GroupName,
}

struct ParameterBank {
    shared: Arc<SharedParams>,
    pointers: Vec<ParamPtr>,
    indices: HashMap<ParamPtr, usize>,
}

impl ParameterBank {
    fn new(shared: Arc<SharedParams>) -> Self {
        let pointers: Vec<_> = shared
            .param_map()
            .into_iter()
            .map(|(_, ptr, _)| ptr)
            .collect();
        let indices = pointers
            .iter()
            .enumerate()
            .map(|(index, ptr)| (*ptr, index))
            .collect();
        Self {
            shared,
            pointers,
            indices,
        }
    }
}

#[derive(Params)]
struct SavedParams {
    #[nested]
    local: Arc<LocalParams>,
    #[nested(group = "Linked mixer")]
    shared: Arc<SharedParams>,
    #[persist = "active-link-group"]
    active_name: Mutex<String>,
    #[persist = "requested-link-group"]
    requested_name: Mutex<String>,
}

pub struct AutomixerParams {
    local: Arc<LocalParams>,
    #[cfg(test)]
    pub shared: Arc<SharedParams>,
    handles: Vec<(String, LinkedParam, String)>,
    bank: Arc<ArcSwap<ParameterBank>>,
    binding: Arc<ArcSwapOption<MicBinding>>,
    pub membership: ArcSwapOption<Membership>,
    pub host_labels: Mutex<TrackLabels>,
    request: Mutex<GroupRequest>,
    restoring: Arc<AtomicBool>,
}

struct MicBinding {
    slot: Arc<Slot>,
    token: u64,
}

impl MicBinding {
    fn pin(&self, id: i32) {
        if id > 0 && self.slot.owner.load(Ordering::Acquire) == self.token {
            self.slot.withdraw();
            self.slot.mic.store(id as usize - 1, Ordering::Release);
            self.slot.assigned.store(true, Ordering::Release);
        }
    }
}

impl Deref for AutomixerParams {
    type Target = LocalParams;
    fn deref(&self) -> &LocalParams {
        &self.local
    }
}

impl AutomixerParams {
    pub fn new(shared: Arc<SharedParams>, slot: Option<Arc<Slot>>, token: u64) -> Self {
        let binding = Arc::new(ArcSwapOption::new(
            slot.map(|slot| Arc::new(MicBinding { slot, token })),
        ));
        let restoring = Arc::new(AtomicBool::new(false));
        let callback_binding = binding.clone();
        let callback_restoring = restoring.clone();
        let bank = Arc::new(ArcSwap::from_pointee(ParameterBank::new(shared.clone())));
        static METADATA: OnceLock<SharedParams> = OnceLock::new();
        let handles = METADATA
            .get_or_init(SharedParams::default)
            .param_map()
            .into_iter()
            .enumerate()
            .map(|(index, (id, template, group))| {
                let bank = bank.clone();
                // Both banks use the same SharedParams layout. The metadata is held
                // for this handle's lifetime and each lookup leases the current bank.
                let handle = unsafe {
                    LinkedParam::new(template, move || {
                        let current = bank.load_full();
                        let ptr = current.pointers[index];
                        (current, ptr)
                    })
                };
                (
                    id,
                    handle,
                    format!("Linked mixer/{group}")
                        .trim_end_matches('/')
                        .to_owned(),
                )
            })
            .collect();

        Self {
            local: Arc::new(LocalParams {
                auto_mic: AtomicU32::new(0),
                editor_state: ViziaState::new_screen_sized("Automixer", || {
                    (1120, 922 + pleasant_ui::draw::TOOLTIP_HEIGHT as u32)
                }),
                mic: IntParam::new(
                    "This microphone (0 = Auto)",
                    0,
                    IntRange::Linear {
                        min: 0,
                        max: CAPACITY as i32,
                    },
                )
                .non_automatable()
                .with_value_to_string(Arc::new(|id| {
                    if id == 0 {
                        "Auto".into()
                    } else {
                        id.to_string()
                    }
                }))
                .with_string_to_value(Arc::new(|value| {
                    if value.trim().eq_ignore_ascii_case("auto") {
                        Some(0)
                    } else {
                        value.trim().parse().ok()
                    }
                }))
                .with_callback(Arc::new(move |id| {
                    if !callback_restoring.load(Ordering::Acquire) {
                        if let Some(binding) = callback_binding.load().as_ref() {
                            binding.pin(id);
                        }
                    }
                })),
                bypass: BoolParam::new("Bypass this microphone", false).make_bypass(),
                strip_bypass: AtomicBool::new(false),
            }),
            #[cfg(test)]
            shared: shared.clone(),
            handles,
            bank,
            binding,
            membership: ArcSwapOption::empty(),
            host_labels: Mutex::default(),
            request: Mutex::new(GroupRequest {
                name: GroupName::new(""),
                saved: None,
            }),
            restoring,
        }
    }

    #[cfg(test)]
    pub fn set_test_bypass(&mut self, bypass: bool) {
        Arc::get_mut(&mut self.local).unwrap().bypass =
            BoolParam::new("Bypass this microphone", bypass).make_bypass();
    }

    pub fn route(&self, shared: &SharedParams, pointer: ParamPtr) -> Option<ParamPtr> {
        let bank = self.bank.load();
        let index = if std::ptr::eq(shared, bank.shared.as_ref()) {
            bank.indices.get(&pointer).copied()
        } else {
            shared
                .param_map()
                .iter()
                .position(|(_, ptr, _)| *ptr == pointer)
        };
        index.map(|index| self.handles[index].1.as_ptr())
    }

    pub fn bind(self: &Arc<Self>, registration: &Registration, name: GroupName) {
        let bank = self.bank.load();
        if !Arc::ptr_eq(&bank.shared, &registration.network.params) {
            self.bank.store(Arc::new(ParameterBank::new(
                registration.network.params.clone(),
            )));
        }
        let labels = self.host_labels.lock().unwrap_or_else(|e| e.into_inner());
        self.binding.store(registration.slot().map(|slot| {
            *slot.labels.lock().unwrap_or_else(|e| e.into_inner()) = labels.clone();
            slot.bind_editor_params(registration.token, self);
            Arc::new(MicBinding {
                slot: slot.clone(),
                token: registration.token,
            })
        }));
        self.membership.store(Some(Arc::new(Membership {
            network: registration.network.clone(),
            index: registration.index,
            token: registration.token,
            name,
        })));
    }

    pub fn requested_group(&self) -> GroupName {
        self.request
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .name
            .clone()
    }

    pub fn request_group(&self, name: &str) {
        let mut request = self.request.lock().unwrap_or_else(|e| e.into_inner());
        request.name = GroupName::new(name);
        request.saved = None;
    }

    pub fn take_requested_group(&self) -> (GroupName, Option<Arc<SharedParams>>) {
        let mut request = self.request.lock().unwrap_or_else(|e| e.into_inner());
        (request.name.clone(), request.saved.take())
    }

    fn state_bank(&self) -> SavedParams {
        let membership = self.membership.load();
        let request = self.request.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(saved) = request.saved.as_ref() {
            return SavedParams {
                local: self.local.clone(),
                shared: saved.clone(),
                active_name: Mutex::new(request.name.label.clone()),
                requested_name: Mutex::new(request.name.label.clone()),
            };
        }
        SavedParams {
            local: self.local.clone(),
            shared: membership.as_ref().map_or_else(
                || self.bank.load().shared.clone(),
                |membership| membership.network.params.clone(),
            ),
            active_name: Mutex::new(membership.as_ref().map_or_else(
                || GroupName::new("").label,
                |membership| membership.name.label.clone(),
            )),
            requested_name: Mutex::new(request.name.label.clone()),
        }
    }

    pub fn strip_bypassed(&self) -> bool {
        self.strip_bypass.load(Ordering::Relaxed)
    }

    pub fn toggle_strip_bypass(&self) {
        self.strip_bypass.fetch_xor(true, Ordering::Relaxed);
    }

    pub fn bypassed(&self) -> bool {
        self.bypass.value() || self.strip_bypassed()
    }

    pub fn prepare_mic_assignment(&self, network: &Network, index: usize, token: u64) {
        let Some(slot) = network.slots.get(index) else {
            return;
        };
        let pinned = self.mic.value();
        if pinned != 0 {
            if let Some(binding) = self.binding.load().as_ref() {
                binding.pin(pinned);
            }
            return;
        }
        let preferred = slot
            .labels
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .input
            .as_ref()
            .map(|input| input.first_channel);
        let saved = self.auto_mic.load(Ordering::Relaxed);
        let saved_mic = ((saved & 127) as usize).checked_sub(1);
        let saved_input = ((saved >> 7) as usize).checked_sub(1);
        let retained = if preferred.is_none() || preferred == saved_input {
            saved_mic
        } else {
            None
        };
        if let Some(assigned) = network.assign_automatic(index, token, retained, preferred) {
            let input = preferred
                .or(saved_input)
                .map_or(0, |input| input as u32 + 1);
            self.auto_mic
                .store((input << 7) | (assigned as u32 + 1), Ordering::Relaxed);
        }
    }

    pub fn mic_index(&self) -> Option<usize> {
        self.binding
            .load()
            .as_ref()
            .map(|binding| binding.slot.mic.load(Ordering::Acquire))
    }
}

// SAFETY: All returned parameter pointers refer to fields owned by this instance or its retained Arc handles.
unsafe impl Params for AutomixerParams {
    fn param_map(&self) -> Vec<(String, ParamPtr, String)> {
        let mut map = self.local.param_map();
        map.extend(
            self.handles
                .iter()
                .map(|(id, handle, group)| (id.clone(), handle.as_ptr(), group.clone())),
        );
        map
    }

    fn state_save_params(&self) -> Option<Arc<dyn Params>> {
        Some(Arc::new(self.state_bank()))
    }

    fn serialize_fields(&self) -> BTreeMap<String, String> {
        self.state_bank().serialize_fields()
    }

    fn deserialize_fields(&self, fields: &BTreeMap<String, String>) {
        self.local.deserialize_fields(fields);
    }

    fn load_state(&self, state: &PluginState, sample_rate: Option<f32>) -> bool {
        let staged = SavedParams {
            local: self.local.clone(),
            shared: Arc::default(),
            active_name: Mutex::new(String::new()),
            requested_name: Mutex::new(String::new()),
        };
        self.restoring.store(true, Ordering::Release);
        state.apply_to(&staged, sample_rate);
        self.restoring.store(false, Ordering::Release);
        let active = GroupName::new(&staged.active_name.into_inner().unwrap());
        let requested = if state.fields.contains_key("requested-link-group") {
            GroupName::new(&staged.requested_name.into_inner().unwrap())
        } else {
            active.clone()
        };
        let saved = (active.key == requested.key).then_some(staged.shared);
        *self.request.lock().unwrap_or_else(|e| e.into_inner()) = GroupRequest {
            name: requested,
            saved,
        };
        true
    }
}
