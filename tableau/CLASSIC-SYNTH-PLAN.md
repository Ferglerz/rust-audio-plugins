# Tableau classic synth plan

## Implemented

- Basic mixes four waveforms on an XY pad. A, B and C each have Tracking, Symmetry and amplitude envelope Retrigger. Drive and the shaping triangle appear with the selected oscillator.
- Feed adds white, pink and brown noise and has an independent envelope Retrigger setting.
- Filter input drive adds Overload and Slew. The four corners on every filter can use SEM, Transistor, IR3109, CEM3320, SSM2040 and OTA. The models are voiced approximations. Hardware comparisons remain open.
- Mono and Legato support last, lowest and highest note priority. Glide supports constant time and constant rate.
- J Chorus is an independent effect. Sub, Upper and the existing filter Tracking controls remain available.

See the [current controls](README.md#choose-an-engine), [performance settings](README.md#play-an-expressive-preset) and [filters](README.md#split-or-chain-the-filters). The design notes below describe the original audit and implementation order.

## What is already there?

| Question | Finding at the original audit | Decision |
| --- | --- | --- |
| Do we need a sub oscillator? | [Unison](src/unison.rs) already gives A, B and C separate Sub and Upper voices. Each has level, wave and a 0–24 semitone shift. They follow their parent’s level, pan and sends. | Use the existing Sub at −12 semitones and the square endpoint where appropriate. Keep a separate oscillator when the patch needs independent routing or an envelope. |
| Did filter key tracking disappear? | [Voice → Filters](src/ui/layout.rs) has **Tracking** between Type and Mix on F1, F2 and F3. The [filter engine](src/filters.rs) uses it for the standard response and the four selectable cores. | Keep 0–100%. At 0% the cutoff stays fixed. At 100% it doubles for each octave above MIDI 60, within the cutoff limits. Bend and glide are included. |
| Should the oscillators also get Tracking? | [A, B and C](src/voice.rs) already follow the played pitch at one octave per octave. Filter tracking moves the cutoff. It cannot hold a modulation oscillator at one frequency. | Use a continuous Tracking knob, default 100%. Set modulation-only oscillators to 0%. See the listening test below. |
| Is a fourth noise source missing? | [Feed](src/input.rs) already selects Noise, Main In, Aux In or both inputs. [Its renderer](src/voice.rs) generates random white noise and uses the fourth amplitude path and three sends. The Noise option on A/B/C uses oscillator phase and sounds different. | Extend Feed with noise colours. Preserve the three external input choices and the existing A/B/C Noise engine. |
| Can one oscillator already mix waves? | [Sub and Upper](src/waves.rs) interpolate neighbouring shapes along a line. The [main oscillators](src/assets.rs) select Sine, Triangle, Saw or Pulse as separate engines. A wavetable can approximate a mixture. | Merge the four basic shapes into one engine with a square XY pad, live pulse width and menu shortcuts. |
| Are saturation and feedback missing? | [Filters](src/filters.rs) already have mixer drive, input shaping, output drive and delayed returns with crossfeed. [Input Shape](src/studio.rs) already offers Soft, Hard, Asym, Fold, Rectify, Diode, Sine, Bits and Drawn. | Add new input drive responses only where they produce a distinct sound. Keep the existing output blend and feedback system. |
| Is J Chorus already in the rack? | The [JUNO-60 bank](src/program/classics/juno.rs) changes settings on the [general Chorus](src/effects.rs). Its Chorus II scene is a preset variation. | Add **J Chorus** as a separate, independently switchable and reorderable effect. Both effects can run together. |

### When would oscillator tracking help?

Hold a low C and play the C an octave above. At full filter tracking, the cutoff doubles. At zero filter tracking, the higher note meets the same cutoff and sounds darker. The pitched oscillators still double in frequency in both cases.

Use C as a modulation source for A. At 0% Tracking, C stays fixed as A follows the keys. For a constant frequency ratio instead, set C to 100% Tracking.

## Implementation order

### 1. One basic oscillator with an XY waveform mix

Use one **Basic** engine per oscillator slot. Keep **Sine**, **Triangle**, **Saw** and **Pulse** in the existing menu. Each command selects Basic and places the pad at that waveform’s 100% corner in one undo step. Show the selected waveform at a corner and **Basic** for a mixture. Preserve tuning, level, routing and pulse width when changing corners.

| Pad position | Left | Right |
| --- | --- | --- |
| Top | Sine | Triangle |
| Bottom | Saw | Pulse |

- Put Saw and Pulse on the same edge so authors can mix just those two for JUNO and Oberheim sounds. At the bottom midpoint, each contributes 50%. The centre mixes all four equally.
- Start with bilinear weights from a single phase per unison lane. XY gives two independent controls, so it cannot express every possible set of four mixer levels. Keep independent oscillators available for those cases.
- Keep pulse width separate from XY. Preserve PWM assignments as the pulse contribution reaches zero. Make X and Y independently modulatable, automatable and recallable per scene. Use the same oscillator calculation for preview and playback.
- Check phase and polarity before converting banks. In the current renderer a rising saw and a square that starts positive can cancel much of the fundamental. Compare the midpoint with the original two-oscillator blend at matched loudness. Check aliasing at high notes, extreme PWM and hard sync.
- **Done when** each shortcut matches its pure waveform, dragging across the pad is continuous, and scene morphing changes the mixture without resetting pitch or phase. Verify undo, reload, unison, stereo modulation, sync and the modulation matrix.

### 2. Noise colours on the fourth source

Extend the existing **Feed** source selector wherever it appears. Start with **White**, **Pink** and **Brown** noise. Keep **Main In**, **Aux In** and **Main + Aux**. Use the existing Feed level, envelope and F1/F2/F3 sends. The fourth lane remains available without sacrificing A, B or C.

- Keep the random stream independent of note pitch. Implement the colour filters per voice with bounded state, DC protection and sample-rate compensation. Match perceived levels across colours.
- Check source availability, input-bus activation and the signal-flow display for every selection. An internal noise colour must work with no audio input connected.
- **Done when** white, pink and brown have approximately flat, −3 and −6 dB/octave power spectra over the useful midband. Check mute, reset, note release, split routing, stereo and external inputs.

### 3. More filter input drive types

Start with two candidate responses in the existing **Input / Shape** controls on each filter. Keep the existing Mix drive, output shaper and Loop controls independently adjustable.

| Candidate | Sound to test | Compare against |
| --- | --- | --- |
| **Overload** | Two saturating stages with interstage bass shaping for a dense mixer sound | Soft and Asym on Three Saw Bass |
| **Slew** | A level-dependent limit on rapid transitions that softens bright attacks | Soft and Diode on June Brass and Xa Brass Ensemble |

Level-match the comparisons. Retain a candidate only if the difference survives matching and adds a useful playing response. Check the shared shape selector used by Loop drive and the normalized choice mappings in factory patches before expanding the list. Keep zero drive transparent and isolate any state by voice, filter and channel. Test high resonance, self-feedback, automation and bypass at multiple sample rates.

### 4. J Chorus

Add **J Chorus** as its own stereo insert alongside Chorus. Start with **Mode** (I, II, I+II), **Rate**, **Depth**, **Width**, **Noise** and **Mix**, plus the rack’s power switch. Each mode should recall its characteristic modulation, with Rate and Depth acting as trims. Default Noise to zero.

- Model the opposing stereo delay movement and bandwidth limits of a bucket-brigade chorus. Give I+II its own measured behaviour. Use [Roland’s mode descriptions](https://www.roland.com/global/products/rc_juno-60_chorus/) as a reference and document approximations where measurements are unavailable.
- Allocate delay storage at initialization. Smooth mode changes and bypass. Cover rack ordering, scene recall, modulation, automation, reset and independent use with Chorus.
- **Done when** Dry nulls against bypass at zero Mix, the modes remain distinct in a level-matched comparison, sustained chords survive a mono fold-down, and switching modes produces no clicks. Compare Six Voice Strings, Pulse Blanket and Chorus Piano with the old rack settings.

## Revoice the banks

| Bank | First pass | Keep an ear on |
| --- | --- | --- |
| JUNO-60 | Move saw and pulse onto one Basic oscillator. Use its Unison Sub where levels permit. Move Macro 2 to Sub and Macro 3 to J Chorus Mix. Retarget Dry and Chorus II. | Independent sub level, PWM depth, transient shape and stereo width. A muted parent also mutes its Sub. |
| Oberheim Classics | Use simultaneous saw and pulse on each of the two independently detuned oscillators. Try Feed for noise where the original routing allows it. | Hard sync, voice panning, detuning and the difference between the two- and four-pole responses. |
| Minimoog Model D | Compare the new drive types with the current ladder patches. Use Feed where freeing oscillator C helps. | Bass weight, glide, resonance and whether a fixed oscillator genuinely improves a sound. |
| DX7 | Keep the three-sine arrangements and fix the pitch of modulation-only operators. | Verify the Sine shortcut, ratios, envelopes, feedback and velocity response after moving to Basic. |
| Prophet-5 | Use SSM2040 and CEM3320 cores, oscillator sync and envelope-controlled cross modulation. | Compare sustained brass, the attack of Poly Mod Bell and overlapping notes on Sync Flare. |
| Jupiter-8 | Route two oscillators through a high-pass and a swept two- or four-pole low-pass. | Try the cross modulation macro and the low-note glide on Octave Relay. |
| CS-80 | Give two layers separate amplitude envelopes and OTA filtering. Use C for reinforcement or ring modulation. | Listen for independent pressure across a chord and the pitch sweep of the ring modulator. |

## Follow-up decisions

| Earlier proposal | What to try before adding it |
| --- | --- |
| Vintage oscillator profiles | Use the existing free phase, drift, scatter, waveform mixing and drive. Compare harmonic content and tuning over a sustained note before adding another profile. |
| Reference comparisons | Compare sweeps, resonance, bass loss and drive on the six classic cores against references at matched levels. |
| Model D external feedback | Audition existing delayed returns and Loop drive first. Check whether a shorter post-output return to the mixer adds something the local filter loops cannot reproduce. |
| Polyphonic voice allocation | The engine has 16 voices with first-free allocation. Try repeated staccato chords with the existing pan offsets before deciding whether to offer selectable limits or rotating allocation. |
| Voice calibration | Per-voice pitch, pan, level, cutoff and shared envelope timing already exist. Test additional resonance and separate contour offsets only after using the current controls. The [OB-X8 guide](https://oberheim.com/wp-content/uploads/2022/08/OB-X8-Users-Guide-1.0.pdf#page=46) describes the target variation. |

Vintage envelope models are out of scope. Six-operator FM is deferred. The DX7 bank keeps its three-oscillator arrangements.

## Release checks

1. Capture reference renders and the existing parameter layout before editing. Check the impact on preset files, saved host states and automation. If incompatible, update the schema, tests and documentation together, reject incompatible data clearly and list what breaks. Remove obsolete engine variants and storage.
2. Keep functional labels and values on the controls. Put explanations in the bottom tooltip. Verify keyboard and pointer editing, modulation drops, scene recall, partial loads and undo.
3. Check all 379 factory presets for validity and audition the 140 classic patches across their five scenes. Compare levels, pressure and slide, CPU use and peak behaviour. Test each new DSP path at 44.1, 48 and 96 kHz.
4. Run focused Tableau checks and tests. After implementation, use `tableau/scripts/install.sh` and verify both installed bundles and CLAP state reload.
