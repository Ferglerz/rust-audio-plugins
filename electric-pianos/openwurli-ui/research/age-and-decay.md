# Electric Pianos · Dry calibration and Age

The reference at zero Age is a well-maintained example of each instrument. The measurements below are electrical outputs. A pickup, two strings beating, hammer contact and a damper can each change what reaches the jack. Only the held part of a note informs the free-decay adjustments.

## Wurlitzer 200A

As of 0.6.1 the maintained instrument uses OpenWurli 0.10.0’s decay throughout the keyboard. The extra register correction had little audible benefit. The limited reference data also leaves too much uncertainty to justify altering the stock instrument. Reed Decay still works. Age only adds loss when turned up.

The [wrapper regression](../src/tests/calibration.rs) compares the neutral engine against an independently constructed stock engine sample for sample across eight pitches. The [upstream audio fixtures](../tests/fixtures/upstream-0.10.0/README.md) provide the separate check against the pinned original source.

### Historical evidence

The published pitch correction puts D3 at 146.90 Hz in the file labelled `d4.wav` and D4 at 293.85 Hz in `d5.wav`. The original analysis tracked the second harmonic. The correction changes which key is compared. It leaves the MIDI keyboard, original per-key tuning and hammer registers intact. [Corrected pitch map](https://github.com/hal0zer0/openwurli/blob/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37/ml/extract_notes.py#L21-L48) · [200A recording and signal path](https://freesound.org/people/OldBassMan/sounds/87995/)

Of 13 published fundamentals, four fall steadily enough to serve as quantitative checks. Seven have changing slopes and two rise. Treat these as output measurements with uncertain strike strength and pedal history. The study combines evidence from different instruments. It cannot uniquely identify the mechanical loss of an individual reed. [Published slopes](https://github.com/hal0zer0/openwurli/blob/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37/docs/research/hammer-contact-revision.md#L5879-L5931) · [Selection criteria](https://github.com/hal0zer0/openwurli/blob/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37/docs/research/hammer-contact-revision.md#L6000-L6033) · [Upstream register assessment](https://github.com/hal0zer0/openwurli/blob/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37/crates/openwurli-dsp/src/tables.rs#L89-L120)

### Held fundamental in dB/s through 0.5.0

Positive values mean the note fades. Both plugin columns use MIDI velocity 80, with Studio bypassed, tremolo and speaker character off, no extra sag and no pedal. The last column shows the other two strikes on the revised instrument.

| Sounding note | MIDI | Published steady slope | 0.4.0 | 0.5.0 | 0.5.0 at 43 / 112 |
|---|---:|---:|---:|---:|---:|
| E3 | 52 | — | 2.6 | 2.6 | 3.2 / 1.4 |
| F3 | 53 | — | 2.7 | 2.7 | 3.0 / 1.7 |
| C4 | 60 | — | 4.5 | 6.0 | 6.1 / 5.2 |
| D4 | 62 | — | 5.3 | 7.2 | 7.3 / 6.6 |
| F♯4 | 66 | — | 7.2 | 9.7 | 9.6 / 9.4 |
| B♭4 | 70 | 23.64 | 9.6 | 12.6 | 12.4 / 12.5 |
| D5 | 74 | 16.52 | 12.4 | 15.3 | 15.1 / 15.4 |
| F♯5 | 78 | — | 16.3 | 17.5 | 17.2 / 17.6 |
| B♭5 | 82 | 36.05 | 21.4 | 21.4 | 21.2 / 21.6 |
| D6 | 86 | 22.28 | 28.2 | 23.4 | 23.2 / 23.6 |

For the VST3 sweep, render 48 kHz with note-on at 50 ms, note-off at 1.85 s and a 310 ms release window. Locate the strongest fundamental near the intended pitch. Fit a straight line in dB to 100 ms Hann windows starting 0.1, 0.3, 0.5, 0.8, 1.0 and 1.5 s after attack. Also compare the first and last three windows. Exclude any window that falls below the usable signal floor. In particular, the late C7 tail is unsuitable for this fit.

The pickup changes sides at E3/F3. At D3, the first three windows at velocity 80 gave −0.8 dB/s and the last three gave +1.2. That changing pickup response and the uneven B♭ readings illustrate why a single decay rate has limited value.

### 0.6.0 with OpenWurli 0.10.0

The [new upstream model](https://github.com/hal0zer0/openwurli/blob/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37/CHANGELOG.md#0100-itgetswurlier---2026-12-21) changes both the hammer excitation and the electrical pickup. Reusing the 0.5.0 adjustments initially gave 5.7 dB/s at D4 and 14.8 at D5 for velocity 80. For the historical comparison, 0.6.0 interpolated between these fundamental loss offsets in dB/s. They no longer apply.

| MIDI | 54 and below | 62 | 70 | 74 | 78 | 82 | 86 and above |
|---|---:|---:|---:|---:|---:|---:|---:|
| Offset | 0 | +3.5 | +4 | +4 | +1.8 | 0 | −5 |

The installed VST3 produced the following slopes with the same 48 kHz procedure. The broad middle adjustment keeps D5 near the published value without matching the unusually fast B♭ decays. A hard strike around C4 still rings longer than a soft one. At the bass break, the fundamental can rise while the harmonics fade.

| Sounding note | MIDI | Velocity 43 | 80 | 112 |
|---|---:|---:|---:|---:|
| E3 | 52 | 4.6 | 3.9 | −1.7 |
| F3 | 53 | 2.6 | 1.2 | −0.2 |
| C4 | 60 | 6.7 | 5.2 | 1.4 |
| D4 | 62 | 8.3 | 7.1 | 3.3 |
| F♯4 | 66 | 10.4 | 9.9 | 8.0 |
| B♭4 | 70 | 12.9 | 12.7 | 12.1 |
| D5 | 74 | 15.9 | 15.8 | 15.6 |
| F♯5 | 78 | 17.6 | 17.6 | 17.6 |
| B♭5 | 82 | 21.0 | 21.0 | 21.0 |
| D6 | 86 | 22.9 | 22.9 | 22.8 |

The top octave remains quiet at low velocity. At 43, RMS over 6.25–325 ms after MIDI note-on was −33.4 dBFS at C4 and −73.4 at C7. At 112 the same keys measured −27.2 and −40.1 dBFS. The relative level depends heavily on contact and felt recovery. Leave that response audible until matched hardware recordings constrain it. No per-key makeup gain is applied.

## Yamaha CP-70B

Yamaha lists 15 singles followed by pairs. There are 59 wound strings, which cover those 15 singles and the next 22 pairs. The final damper is on A6. Preserve Yamaha's stretch and the original separation within each pair. [Operating manual, p. 13](https://synthfool.com/docs/Yamaha/Yamaha%20CP-70B%20Operating%20Manual.pdf#page=13) · [Comparative parts list, PDF p. 24](https://manuals.fdiskc.com/tree/Yamaha/Yamaha%20Electric%20Grand%20Parts%20List%20for%20CP-70%20CP-70B%20CP-80.pdf#page=24) · [Service manual 006386](https://anaphonic.com/wp-content/uploads/yamaha_cp70b_sch.pdf)

| CP-70B keys | Construction | Choice of estimated loss |
|---|---|---|
| E1–F♯2 | Single wound | Retain the single-string anchors through MIDI 42. |
| G2–E4 | Wound pair | Retain the paired wound anchors. D♯4 and E4 stay at the last wound estimate, D4. The CP-80 changes construction earlier. |
| F4–E7 | Plain pair | Interpolate the plain-string anchors. Exclude two adjustments tied to the recorded CP-80's particular unisons at B♭5 and B6. |
| B♭6–E7 | Undamped plain pairs | Leave the strings open after release, including with Age turned up. |

The [CP-80 scale](../../cp80/src/scale.rs) has a B♭5 fit for an uneven pair separated by 1.5 cents and a B6 fit with 0.35-cent separation. The [CP-70B](../../cp80/src/seventy.rs) uses a balanced 0.8-cent pair. Inheriting only those loss overrides would combine incompatible assumptions. The change at B6 affects the second partial. The CP-80 and original CP-70 retain both overrides.

At velocity 80 the measured early fundamental loss on A5, B♭5 and B5 was 25.2, 19.0 and 35.2 dB/s. It is now 25.2, 30.0 and 35.2. This is a smoother transition in the **plugin**, including the beating of each pair. B6 remained 30.7 dB/s at the fundamental. These measurements use 100 ms Hann windows every 100 ms from 0.15 through 0.75 s after note-on, projected at the centre frequency including Yamaha's stretch. The B6 difference is much quieter than the B♭5 change.

No verified per-string CP-70B decay series was available. The [GSi restored instrument](https://www.genuinesoundware.com/?a=page&p=ElectricGrand70BXL) and [Keyboard Waves capture description](https://www.keyboardwaves.com/cp-70-yamaha/) describe useful material, but do not establish the necessary note-by-note conditions. Direct line recordings with documented EQ, strike strength, pedal state, hold duration and separate releases would allow a stronger fit.

The comparison used 13 pitches at three velocities on both grands. Only B♭5 and B6 changed in the CP-70B sweep. The 39 CP-80 renders matched sample for sample. The regression checks cover all 73 courses of both CP-70 revisions, including the construction and damper transitions. Run `cargo test -p cp80 --lib seventy:: --quiet`.

## How Age works in 0.6.1

[KeyboardWear](../../../pleasant-dsp/src/wear.rs) gives each model or era and key a fixed contact bias, alignment and tuning tendency. Small variations in energy transfer and seating use that key’s strike count. Other keys and host block sizes cannot change the sequence. Reset restarts it. Studio recall and Lock leave the global Age value alone.

These are physical modelling choices for musical use. The amounts are voicing estimates. No reference instrument was measured as it aged.

| Part | What changes | What to listen for |
|---|---|---|
| Hammer and tip | Compaction stiffens the face. Grooves or fraying can soften it. Stage 73 varies contact time with stiffness to the power −0.4. Struck strings and forks vary contact force. | Shorter contact can give a brittle attack. A yielding face takes the edge off. |
| Tine, fork and pickup | Seating shifts the vibrating part relative to the pole. Pickup position changes the balance between the fundamental and its harmonics. | Some keys develop more bite, even as neighbouring keys mellow. |
| Wurli | Reed alignment changes the resting point in the comb. Strike transfer, clamp loss and the damper vary. MIDI velocity and hammer hardness stay available to the shared hammer cache. | The amount of bark changes and high modes die away sooner. |
| Pianet, Cembalet and Claviset | Worn pads grip less or peel earlier. Rounded plectra catch less reed. | A gentler lift or shorter pluck changes both attack and clarity. |
| Clavinet and Vibanet | Tangent stiffness, travel and return change. Extra friction acts along the string independently of the mute. The Duo drives both actions from one lever and sums to mono. | The attack and the way a note stops change together. |
| Strings and supports | Struck strings keep their original pair spacing. The Baldwin rail follows its string. Roadmaster adds passive velocity damping to its coupled string model. | Less ring while held. A tired damper can still take longer to stop the note after release. Undamped courses stay open. |

For Age fraction `a`, mechanical severity is `a × (1.25 − 0.25a)`. At halfway this is about 56% of the full effect. Where the engine resolves individual modes, higher modes lose energy faster. Loss shortens the oscillator radius independently of its angle. This makes age audible in the held tone with the attack levels matched.

Pitch stays at the instrument’s nominal tuning through 50%. Above halfway let `d = 2a − 1`. The offset is the fixed signed bias of 0.7–2 cents multiplied by `d² × (3 − 2d)`. It enters smoothly, reaching at most one cent at 75% and two cents at 100%. Rebuilding from nominal coefficients on each accepted strike prevents cumulative drift. Held notes and pedal tails keep their previous settings.

### Installed VST3 check

At 48 kHz, strike middle C at velocity 96 and hold it for 780 ms. Leave Studio bypassed and each instrument’s onboard controls at their defaults. Compare RMS over 565–710 ms with RMS over 54–200 ms, then subtract the corresponding fresh value. This removes changes in gain. The median across the 32 models and eras was −3.7 dB at halfway and −8.2 dB at full Age. The previous build’s median at full Age rounded to 0.0 dB.

The last column measures the change in attack colour at full Age. It compares energy above 400 Hz with energy below that point in a 150 ms Hann window starting 17 ms after note-on. Positive readings indicate more upper content relative to the fundamental. These readings describe this key and velocity only.

| Model | Held level change at 50% | Held level change at 100% | Upper content change at 100% |
|---|---:|---:|---:|
| OpenWurli | −1.6 dB | −4.7 dB | −2.9 dB |
| Stage 73 Mark V | −4.6 dB | −11.5 dB | −8.3 dB |
| Vintage Vibe 64 | −2.9 dB | −6.0 dB | +3.4 dB |
| CP-70B | −4.4 dB | −9.4 dB | −2.9 dB |
| Pianet N | −4.6 dB | −10.3 dB | −2.9 dB |
| Clavinet D6 | −2.4 dB | −5.1 dB | −0.9 dB |

The [keyboard tests](../src/tests/age.rs) exercise every model and era via MIDI and the editor, check response across block sizes and verify return to the fresh sound. They compare held levels relative to the attack at 0%, 50% and 100%, and check for both brighter and darker attacks. The tuning tests cover 128 keys for all 32 identities.

```sh
cargo test -p pleasant-dsp --lib wear --quiet
cargo test -p openwurli-ui --lib tests::age:: --quiet
cargo test -p openwurli-ui --lib studio --quiet
```
