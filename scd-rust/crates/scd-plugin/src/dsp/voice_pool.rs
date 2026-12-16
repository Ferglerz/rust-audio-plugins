use crate::dsp::voice::Voice;
use scd_core::{KitPieceId, MicChannel, ScdPack, StrikeEntry};

pub const MAX_VOICES: usize = 48;

pub struct VoicePool {
    voices: [Voice; MAX_VOICES],
    pack: Option<ScdPack>,
    active: u64,
}

impl Default for VoicePool {
    fn default() -> Self {
        Self {
            voices: std::array::from_fn(|_| Voice::default()),
            pack: None,
            active: 0,
        }
    }
}

impl VoicePool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn has_voices(&self) -> bool { self.active != 0 }

    pub fn reset(&mut self) {
        self.active = 0;
        for v in self.voices.iter_mut() {
            v.active = false;
        }
    }

    pub fn pack(&self) -> Option<&ScdPack> {
        self.pack.as_ref()
    }

    pub fn set_pack(&mut self, pack: ScdPack) {
        self.reset();
        self.pack = Some(pack);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn trigger_strike(
        &mut self,
        strike: &StrikeEntry,
        velocity: f32,
        pitch_semi: f32,
        punch: f32,
        pan: f32,
        sample_rate: f32,
    ) {
        let Some(pack) = self.pack.as_ref() else {
            return;
        };
        let free = (!self.active).trailing_zeros() as usize;
        let voice_idx = if free < MAX_VOICES {
            free
        } else {
            self.voices
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.playhead_frame.total_cmp(&b.playhead_frame))
                .map_or(0, |(index, _)| index)
        };
        self.active |= 1 << voice_idx;
        self.voices[voice_idx].trigger(strike, pack, velocity, pitch_semi, punch, pan, sample_rate);
    }

    pub fn choke_hihat(&mut self, fade_ms: f32, sample_rate: f32) {
        for v in self.voices.iter_mut() {
            if v.active && v.is_hihat {
                v.start_choke(fade_ms, sample_rate);
            }
        }
    }

    #[inline(always)]
    pub fn process_sample(
        &mut self,
        mic_accum: &mut [[f32; 2]; MicChannel::COUNT],
        mix_gains: &[[f32; MicChannel::COUNT]; KitPieceId::COUNT],
        kit_peaks: &mut [f32; KitPieceId::COUNT],
    ) {
        let Some(pack) = self.pack.as_ref() else {
            return;
        };
        let audio_samples = pack.audio_samples();
        let mut active = self.active;
        while active != 0 {
            let index = active.trailing_zeros() as usize;
            active &= active - 1;
            let voice = &mut self.voices[index];
            let piece = voice.kit_piece as usize;
            let peak = voice.process_sample(audio_samples, mic_accum, &mix_gains[piece]);
            kit_peaks[piece] = kit_peaks[piece].max(peak);
            if !voice.active {
                self.active &= !(1 << index);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scd_core::{PackIndex, SampleSlice, SCD_MAGIC};
    use std::io::Write;

    #[test]
    fn pool_owns_pack_for_triggered_voice() -> Result<(), Box<dyn std::error::Error>> {
        check_pool()
    }

    fn check_pool() -> Result<(), Box<dyn std::error::Error>> {
        let mut file = tempfile::NamedTempFile::new()?;
        let strike = StrikeEntry::new(
            36,
            1,
            127,
            1,
            0,
            KitPieceId::Kick,
            [
                Some(SampleSlice {
                    offset_bytes: 0,
                    length_frames: 4,
                    sample_rate: 44_100,
                    channels: 1,
                }),
                None,
                None,
                None,
                None,
                None,
            ],
        );
        let index = rkyv::to_bytes::<_, 256>(&PackIndex {
            strikes: vec![strike.clone()],
        })?;
        file.write_all(SCD_MAGIC)?;
        file.write_all(&(index.len() as u64).to_le_bytes())?;
        file.write_all(&index)?;
        for _ in 0..4 {
            file.write_all(&16384i16.to_le_bytes())?;
        }
        file.flush()?;

        let pack = ScdPack::open(file.path())?;
        drop(file);
        let mut pool = VoicePool::new();
        pool.set_pack(pack);
        pool.trigger_strike(&strike, 1.0, 0.0, 0.0, 0.0, 44_100.0);

        let mut mic_accum = [[0.0; 2]; MicChannel::COUNT];
        let mix_gains = [[1.0; MicChannel::COUNT]; KitPieceId::COUNT];
        let mut kit_peaks = [0.0; KitPieceId::COUNT];
        pool.process_sample(&mut mic_accum, &mix_gains, &mut kit_peaks);
        assert!(mic_accum[MicChannel::Close as usize][0] > 0.3);
        assert!(kit_peaks[KitPieceId::Kick as usize] > 0.3);

        Ok(())
    }
    #[test]
    fn pcm16_stereo_pitch_interpolation() -> Result<(), Box<dyn std::error::Error>> {
        {
            let mut file = tempfile::NamedTempFile::new()?;
            let mut slices = [None; MicChannel::COUNT];
            slices[0] = Some(SampleSlice {
                offset_bytes: 2,
                length_frames: 4,
                sample_rate: 44100,
                channels: 2,
            });
            let strike = StrikeEntry::new(36, 1, 127, 1, 0, KitPieceId::Kick, slices);
            let index = rkyv::to_bytes::<_, 256>(&PackIndex {
                strikes: vec![strike.clone()],
            })?;
            file.write_all(SCD_MAGIC)?;
            file.write_all(&(index.len() as u64).to_le_bytes())?;
            file.write_all(&index)?;
            let pcm = [123i16, i16::MIN, i16::MAX, 16384, -16384, 0, 0, 1000, -1000];
            for value in pcm {
                file.write_all(&value.to_le_bytes())?;
            }
            file.flush()?;
            let mut pool = VoicePool::new();
            pool.set_pack(ScdPack::open(file.path())?);
            pool.trigger_strike(&strike, 1.0, 0.0, 0.0, 0.0, 88200.0);
            let mix_gains = [[1.0; MicChannel::COUNT]; KitPieceId::COUNT];
            let mut peaks = [0.0; KitPieceId::COUNT];
            for step in 0..6 {
                let mut accum = [[0.0; 2]; MicChannel::COUNT];
                pool.process_sample(&mut accum, &mix_gains, &mut peaks);
                let frame = step / 2;
                let frac = (step % 2) as f32 * 0.5;
                for channel in 0..2 {
                    let a = pcm[1 + frame * 2 + channel] as f32 / 32768.0;
                    let b = pcm[1 + (frame + 1) * 2 + channel] as f32 / 32768.0;
                    let expected = (a + frac * (b - a)) * std::f32::consts::FRAC_1_SQRT_2;
                    assert!(
                        (accum[0][channel] - expected).abs() < 1e-6,
                        "step={step}, channel={channel}"
                    );
                }
            }
        }
        Ok(())
    }
}
