# Electric Pianos

Electric Pianos is a stereo CLAP and VST3 instrument. Click the current instrument name in the header to choose from all 26 pianos, grouped by maker and family. The Hohner section includes Clavinet D6 and E7, Pianet/Clavinet Duo, Pianet C, L, N and T, Cembalet and Cembalet N, and Electra-Piano. The Electric Grand panel offers CP-80 and CP-70B with shared EQ and tremolo settings. The theme switch is at the top right. Master volume and extended note range sit above the playable keyboard.

Stage 73 shows **Panel Volume** and **Cable Load** when the passive jack is selected. Enable **Peterson Suitcase** to use the preamp’s **Volume**, **Bass**, **Treble**, **Speed** and **Intensity** controls. The Electric Grand tremolo speed readout shows cycles per second. On CP-80, CP-70B, Clavinet D6 and Clavinet E7, **Master Volume** also moves the modeled jack pots through their full travel. The master supplies the output gain once, with the original wiper loading preserved.

On **CP-80 and CP-70B**, moving Master Volume changes both the jack-buffer response and the load on the optical tremolo. At full tremolo speed and depth, the installed VST3's held-E4 channel swing measured about 8.25 dB at full master and 8.85 dB at half. The midband level correction uses the resistive equivalent of the two output branches. On **Clavinet D6 and E7**, the original 100 kΩ pot laws change the load on the preamp’s output capacitor. At half master the held-E4 levels differed from a straight half-gain cut by +0.06 and +0.08 dB respectively. Zero master mutes all four models. Run the comparison script with `--linked` to measure the installed master-linked controls. [VST3 comparison script](research/jack_volume.py) · [Master sweep](../../target/stage73-revision-audit/master-jacks/jack-vs-master.csv) · [Held-note comparison with the original jack pots](../../target/stage73-revision-audit/master-jacks/installed.csv)

The instrument uses the previous OpenWurli UI host IDs. Existing OpenWurli sessions open on the reed model and use its Fast circuit, including sessions saved with Heavy. Existing standalone Stage 73 and Electric Grand installations have separate host IDs and can still recall their original sessions.

The [Electric Pianos directory](../) contains the wrapper and the instrument crates. The wrapper's [instrument modules](src/instruments/) pair model panels with their host parameters where applicable. The [OpenWurli engine](vendor/openwurli-dsp/) is vendored with the wrapper. Shared instrument primitives live in the root [Pleasant DSP crate](../../pleasant-dsp/).

## Age and instrument voicing · 0.6.1

**Age** sits beside **Master** above the keyboard. It starts at 0% and follows you across all 32 piano and era choices, including every instrument in the piano menu. Each instance saves one automatable setting. Studio recall and Lock Studio leave it alone. Older sessions start at 0%.

Play across the keyboard while turning Age up. A compacted tip gives a sharper attack. A yielding contact or a Pianet pad that lets go early gives a softer one. Shifts in pickup alignment change the harmonic balance. A worn mounting loses energy faster while a tired damper can take longer to stop the note. Each key keeps its own character with small changes from strike to strike. The Duo applies wear to both actions and keeps its mono output.

Saved Age values now give a stronger effect. A good comparison is the same key at 0%, 50% and 100% with Studio bypassed. Listen separately to the attack, the held note and the release.

Through 50%, each instrument keeps its original tuning. Above 50%, new strikes also get a repeatable offset of at most two cents in either direction at 100%. Turning the control leaves held notes and pedal tails at their current pitch.

At 0%, the Wurli follows OpenWurli 0.10.0’s original decay across the keyboard. The extra register adjustment is gone. Reed Decay remains available. The CP-70B still uses neighbouring plain strings to estimate decay at B♭5 and B6. [Hardware sources, measurements and listening notes](research/age-and-decay.md)

## Studio and audition controls · 0.4.0

**Studio** stays on the right as you change instruments, Stage 73 eras or Electric Grand models. The power icon enables or bypasses the recording chain. New setups start bypassed. Choose a chain from the menu under the cabinet or console.

**Studio** follows the piano’s own electronics and calibrated output trim, before final volume. It uses one shared processor with independent left and right paths. The Peterson, StereoVibe and MK8 retain their stereo motion. **Clean combo** has a midrange dip and a brighter cabinet. **Driven combo** pushes a more pronounced midrange into saturation and rolls off the top earlier. **Console** adds a gentle high shelf and saturation at line level. These are generic recording chains. **Drive** sets the input trim and **Output Trim** matches playback level. Each has a ±12 dB range. [Signal path and filters](src/studio/processor.rs)

**Recall** is per plugin instance, with 32 setups. Each remembers bypass, chain and both trims. Switching the Peterson preamp or the MK8 FX board preserves the same setup. **Lock Studio** copies the current setup for comparison. You can switch pianos, edit the comparison and save the project while locked. **Unlock Studio** immediately replaces the selected model’s saved setup with the comparison. The other 31 stay as they were. Missing or invalid setups open bypassed. The comparison lock is an editor gesture. The individual settings support automation. [Setup identities and host parameters](src/studio.rs)

**Touch** sets Soft, Medium or Hard for the playable keyboard and cutaway auditions, equivalent to MIDI velocities 32, 80 and 120. Incoming MIDI keeps its own velocity. Hold the play icon beside the pitch in a cutaway to repeat that note. Gold shows a pressed key. A teal bar marks a released note retained by a pedal.

**Extended Notes** makes MIDI 0–127 playable on every model. Notes beyond the factory compass take their pitch from MIDI and use the closest native key for mechanical and pickup regulation. Disabling the switch limits new strikes. Held notes still accept releases.

**Sustain Mod** adds a pad latch to Pianet C, L, N, T and the Pianet side of the Duo. Each switch starts off and is saved with its own model. Turn it on, then hold MIDI CC64 or click **Sustain pedal**. Released pads stay clear of the reeds until the pedal comes up. Key-up noise follows each pad’s physical return. Switching the modification off returns the pads even while the pedal is held. On the Duo, stock CC64 changes registration A/B. Enabling the modification gives CC64 to Pianet sustain and leaves the A/B registration under its panel footswitch. The Clavinet side continues to release on key-up.

**Pickups** opens the selected instrument’s voicing controls. Distance is an offset in millimetres from each native key’s setup. OpenWurli adjusts the reed’s resting clearance from the near comb face in both registers, independently of the existing comb-height adjustment. Stage 73 uses the gap along the tine axis. The CP-70B and CP-80 use piezos bonded to the string bearings. Pianet N, C and L expose adhesive pad return from 0–100%. Pianet T and the Duo expose suction cup return on the same scale. These controls affect the returning pad while mechanical damping remains active.

## Hohner actions

**Clavinet D6** covers F1–E6. Click the tangent or keyboard to play, or click a pickup to solo it. The two rows of panel controls select the pickups and four tone tabs. All tabs off silences the jack. The mute bar damps the physical strings. Reverse DA / DB swaps the two paired positions for the alternate wiring. The three-key offline probe includes both raw pickups, output-jack recordings and a time-scrubbable view of the simulated string during the restrike. [D6 model and recordings](../clavinet-d6/README.md)

**Clavinet E7** uses its own tone and output board. The power switch mutes the electronics while held strings carry on vibrating. The panel keeps the two solo pickups, both pairs, the four tone tabs and the mechanical mute. [Hohner instrument identification](https://www.clavinet.com/ident.php)

**Electra-Piano** covers F1–E7. Click the hammer to strike the lighter arm of the fork. The copper winding senses its vibration as energy transfers between the arms. The left pedal switches an adjustable attenuation resistance, and the right pedal raises the dampers. They can also be played with MIDI CC67 and CC64. The instrument sends the auxiliary jack to both plugin channels. The seven pickup-group trims and internal basic volume use the bench calibration. [Electra-Piano 680209 circuit and fork measurements](../electra-piano/README.md)

**Cembalet and Cembalet N** span C2–C7. Click the lower plectrum to pluck a key or the separate upper damper to hear it release. The early Cembalet uses an RF pickup circuit and knee swell. The N uses a biased side electrode, transistor preamp and foot swell. Both have a vibrato switch and damp when the key rises. [Hohner service manual, action and electrical diagrams](https://civade.com/AudioPro/Hohner/Hohner_Cembalet_Service_Manual.pdf)

**Pianet C and Pianet L** use adhesive pads and electrostatic reeds. The C panel offers the external amplifier DIN, headphone DIN, a knee swell and vibrato. The L panel offers the external amplifier DIN or the voltage across its two series speakers. Its knee lever switches the power off at zero. The plugin aligns the output levels before its four-millisecond monitor crossfade. The modeling probe preserves the electrical voltages at both terminals. [C and L boards](../pianet-n/src/early.rs)

**Pianet/Clavinet Duo** drives both actions from each of its 60 keys. The pickup-bank split falls between MIDI 48 and 49. The two tabs set the footswitch registrations, and MIDI CC64 selects the foot contact with Sustain Mod off. The sliders can reveal a branch that is already sounding. Both parts feed the centred mono mixer, alone, layered or split. **Breaking change in 0.4.0** — the separate recording outputs and their automation parameter `duo_record` have been removed. Projects using that split now hear the combined mix on both channels. [Duo registrations and 20/40 pickup banks](../hohner-duo/src/lib.rs)

**Pianet N** uses adhesive pads and an electrostatic pickup. The panel has swell and optical modulation controls. **Pianet T** uses silicone suction pads and individual magnetic pickups into a passive output. Click the pad to play the displayed reed. Both use native ranges and release through pad contact. The instrument-family parameter defaults to the original Piano selector on old sessions. [Pianet reference and comparison](../pianet-n/README.md)

## Claviset family

The Weltmeister Claviset 200 and Selmer Pianotron use a rotating cam to pluck each reed. The 200 has nine interlocking timbre tabs, three modulation speeds, a power switch and a Bowden-cable sustain pedal. The Pianotron has continuous tone, vibrato depth and vibrato rate controls. MIDI CC11 operates the 200 foot swell or the Pianotron knee swell. CC64 raises the 200 damper rail. [Selmer no. 8701 catalogue](https://www.vintagehofner.co.uk/selmer/misc/pianotron2.jpg)

## Electric uprights

Choose **Electric Uprights → Storytone** in the piano menu for the 88-key electric upright. The diagram follows the hammer, strings and pickup plates. The soft pedal shortens hammer travel, the swell pedal raises the manual volume toward the optimum setting, and the damper pedal sustains the strings. MIDI CC67, CC11 and CC64 operate those pedals respectively. The mono output uses the amplifier's auxiliary tap. [Storytone mechanics, amplifier and reference limits](../storytone/README.md)

## Columbia

The Elepian EP-61C has a 61-key C-to-C reed keyboard. The magnetic pickup feeds a passive tone and volume network. The pickup’s vertical adjustment sets distance, and its lateral alignment changes harmonic balance. The damper pedal raises its rail. MIDI CC64 operates the same pedal. [Elepian action and jack circuit](../pianet-n/src/elepian/mod.rs)

## Historical grands

The Neo-Bechstein uses an escapement and a light microhammer to excite string courses under shared magnetic pickup heads. Its left pedal varies an electrical capacitance, and the right pedal lifts the dampers. MIDI CC11 and CC64 operate the swell and damper pedals. The felt rail changes the strike, the twelve-stop master selects amplifier gain, and **Pickups** adjusts head distance. The mono plugin output follows the Siemens amplifier’s 6 Ω speaker terminals. [Neo-Bechstein string and microhammer model](../neo-bechstein/src/action.rs) · [Siemens ELV413 circuit evidence](../neo-bechstein/research/amplifier.md)

## Helpinstill and Baldwin uprights

**Roadmaster 64** has a working soundboard, two strings per note and three magnetic pickup strips. The Mono jack button listens to their passive sum. Soundboard listens to area-weighted bridge-coupled surface motion. Pickups adjusts the bass, middle and treble clearances independently. The Damper pedal and MIDI CC64 raise the dampers. [Roadmaster sources, measurements and remaining gaps](../roadmaster/README.md)

**Baldwin Electro-Piano** uses two preloaded rails with pressure piezos. The Pickups panel moves their positions laterally in millimetres. The soft pedal (CC67) attenuates the electrical signal and the damper pedal (CC64) raises the dampers. [Baldwin action and rail](../baldwin-electropiano/README.md)

## Rhodes MK8

The Rhodes MK8 has a 73-key E1–E7 tine action and a stereo Vari-Pan section. The factory FX option provides compression, chorus, phaser and delay. The standard S board is the recalled default. [MK8 action and electronics](../rhodes-mk8/README.md)

## Vintage Vibe StereoVibe

The active 64 uses the serviced Rev 4.1 StereoVibe board. The input switch selects the Classic, FET or Parallel paths. Stereo tremolo and its half-speed switch operate independently of bass, treble and level. The passive Vintage Vibe 64 remains a separate selection. Both use the A1–C7 action, damper pedal and adjustable magnetic pickup clearance. [Vintage Vibe action and electronics](../vintage-vibe-64/README.md)

## Output calibration

The fixed trims target a −1 dBFS sample peak at the default 50% master volume. The offline sweep measures both output channels at 44.1, 48 and 96 kHz. It covers full-velocity solo notes across MIDI 0–127, eight-note two-hand chords transposed across each native keyboard, and two overlapping chords with sustain held. Stage 73 applies a fixed RMS adjustment per era and output, followed by the shared Stage peak trim below. Its sweep includes the Peterson output with the tone controls both centred and both fully boosted. Intensity is zero and Peterson Volume is fully up. A fixed gain on that output reserves headroom at every tone setting. [Era measurements and listening comparison](../stage73/research/eras.md#level-matched-playback)

| Piano | Highest performance peak before trim | Applied trim |
| --- | ---: | ---: |
| OpenWurli | +1.19 dBFS | −2.19 dB |
| Stage 73 | +3.66 dBFS | −4.66 dB |
| Electric Grand 80 | −2.27 dBFS | +1.24 dB |
| Electric Grand CP-70B | −1.88 dBFS | +0.88 dB |
| Clavinet D6 | +6.18 dBFS | −7.19 dB |
| Clavinet E7 | −2.16 dBFS | +1.15 dB |
| Cembalet | −1.05 dBFS | +0.05 dB |
| Cembalet N | −0.78 dBFS | −0.22 dB |
| Electra-Piano | −26.41 dBFS | +25.40 dB |
| Pianet/Clavinet Duo, mono mixer | +9.96 dBFS | −10.97 dB |
| Pianet C, external amplifier DIN | −18.76 dBFS | +17.75 dB |
| Pianet C, headphone DIN | −0.61 dBFS | −0.40 dB |
| Pianet L, external amplifier DIN | −22.10 dBFS | +21.09 dB |
| Pianet L, speaker terminals | +10.01 dBFS | −11.02 dB |
| Pianet N | +4.26 dBFS | −5.26 dB |
| Pianet T | −4.14 dBFS | +3.13 dB |
| Claviset 200, nine registers | +5.63 dBFS | −6.63 dB |
| Selmer Pianotron, three tone positions | +12.38 dBFS | −13.39 dB |
| Columbia Elepian EP-61C | −7.40 dBFS | +6.39 dB |
| Neo-Bechstein, 6 Ω speaker | +17.70 dBFS | −18.71 dB |
| Storytone auxiliary | −0.65 dBFS | −0.36 dB |

The Hohner sweep uses native solo notes and eight-note two-hand chords across the compass at two playing strengths, including all four Clavinet pickup positions with all tone tabs on. Reproduce it with `cargo test -p openwurli-ui hohner_performance_headroom -- --ignored --nocapture`.

The offline calibration also reports the full keyboard struck simultaneously as a separate stress measurement. That gesture, boosted tone settings or a higher master volume can exceed full scale. The master gain is linear and reaches another 6 dB above its default. The four instruments with master-linked jack pots also change their circuit response over that travel. The calibration applies a constant multiplier to both channels.

```sh
cargo test -p openwurli-ui --release --lib measure_peak_trims -- --ignored --nocapture
```

## Comparing the held chord

On Stage 73, hold E2–B2–E3 and press sustain with all three keys still down. The other tines become free to ring. On either Electric Grand, the same gesture opens other strings to sympathetic motion through the frame. The CP-80’s top 15 notes and the CP-70B’s top seven have no dampers. Each model sums the sympathetic motion before its electronics. [Stage model and Peterson bench](../stage73/README.md) · [CP-80 mechanics](../cp80/README.md) · [CP-70B mechanics](../cp80/research/cp70b/README.md)

The installed VST3 comparison writes the pedal-up and pedal-down takes for Stage 73, CP-80 and CP-70B, their differences, and a stereo listening clip of the same phrase through the passive panel and Peterson. It needs Pedalboard, Mido, NumPy and SciPy.

```sh
python3 electric-pianos/openwurli-ui/research/pedal_comparison.py \
  "$HOME/Library/Audio/Plug-Ins/VST3/Electric Pianos.vst3" target/electric-pianos-pedal
```

At 48 kHz and MIDI velocity 96, the pedal-down difference measured **−18.58 dB** on Stage 73, **−19.66 dB** on CP-80 and **−26.35 dB** on CP-70B relative to the held pedal-up chord. On Stage 73, energy at the unplayed F2 rose from −84.18 to −55.16 dBFS. At 60–80 ms after lifting the pedal, the difference signal had fallen by 62.7 dB on Stage 73, 35.1 dB on CP-80 and 35.2 dB on CP-70B relative to its final 100 ms under sustain. Matching dry hardware takes would set the physical coupling strengths.

For a hardware comparison, use tremolo off, fixed recording gain and the same direct output throughout. Strike the chord at 0.05 s, lower the pedal at 0.35 s on the second take, lift it at 1.15 s and release all three keys at 1.50 s. Pass the aligned takes with `--hardware up.wav down.wav` to compare pitch levels. Separate repeated strikes vary in phase and touch, so the hardware analysis reports each take’s spectrum. Isolated note-offs with known release times would further constrain the damper model.

## OpenWurli 0.10.0 in Electric Pianos 0.6.0

The [upstream engine](https://github.com/hal0zer0/openwurli/commit/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37) computes the contact between the felt and the moving reed. Seven modes carry that motion through the rest of the note. The 200A pickup model now includes the tuning solder, shield and raised bass fingers. The middle keys respond more to a change of touch in tone than in level. The top octave can be very quiet under a light touch. [Upstream release notes and limitations](https://github.com/hal0zer0/openwurli/blob/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37/CHANGELOG.md#0100-itgetswurlier---2026-12-21)

Existing sessions keep their settings and automation. The attack, velocity response, sustain and level change with the engine. Bounce a track with the previous build if exact recall of that sound matters. The [register measurements](research/age-and-decay.md) document the earlier tail comparison.

At activation, instances at the same sample rate and hammer hardness share a background calculation of 64 keys × 127 velocities. Notes play immediately. A strike uses live contact during startup, for extended notes, for velocities between MIDI steps, while hardness differs from the cached value, or if two hammer contacts overlap. Dense high chords can take more CPU in these cases.

Out-of-range events leave the end reeds alone. A zero-velocity note-on releases that pitch. Wildcard note-off and CC 123–127 respect sustain. CC 121 lifts sustain. CC 120 and CLAP choke fade voices over 5 ms. A specific choke still reaches an extended key after Extended Notes has been turned off.

[Local DSP changes](vendor/openwurli-dsp/LOCAL_CHANGES.md) document the build and integration. The [v0.9.1 optimisation results](docs/optimizations-2026-11-22/README.md) and earlier circuit reports describe older engines.

## Controls

The Reed Action cutaway shows a felt hammer striking a steel reed between the fingers of a capacitive pickup. Play a MIDI note or click the on-screen keyboard to see the strike in slow motion. Drag the hammer, reed or pickup vertically to adjust Hammer Hardness, Reed Decay or Pickup Height. Double-click a part to restore its default.

The 984 × 620 editor has a Dark, Light and Auto appearance switch at the top right. The bottom panel groups **Master**, **Age**, **Touch**, **Extended Notes** and the pickup settings above the playable keyboard. Drag a knob vertically to adjust it or double-click to reset it. **Pickup Drive** is in the Wurli’s **Tone & Response** panel.

The EQ graph shows the tone controls’ combined response relative to factory settings. Drag a point or its readout vertically to adjust a continuous control. Vibanet retains five positions per band, spaced 7.5 dB apart. The MK8 Mid point moves horizontally from 100 Hz to 2 kHz even with the override off. Mid Res adjusts the width. Its curve shows the resting shape before the envelope sweep.

On the D6, E7 and Duo, the graph compares the selected tone tabs with all four tabs engaged. Switching every tab off silences the Clavinet branch. On the Duo the Pianet remains independent. The Claviset 200 shows each register relative to Piano / Vibes. CP-80 Brilliance stays on its switch and is included in the trace.

Turn on **EQ Frequency → Override** in the bottom Master panel to move fixed bands sideways. Gold points show the available adjustments. A switched section moves horizontally only, and its original button still selects it. Double-click a point to reset its editable axes. Turn Override off to hear the original frequencies while keeping your edits. The host saves the switch and the individual frequencies, including a separate setting for each Claviset register.

Each band has a bounded frequency range. On modeled analog networks the frequency marks are nominal. Moving a point changes the circuit’s component values, and neighboring sections can shift the actual peaks and dips. The graph follows the resulting response.

Stage 73 has a Rhodes era dropdown and draggable tine and pickup adjustments. The Electric Grand cutaway follows the sounding key’s string course and its hammer can audition that pitch. The shared range switch selects the physical compass of the current piano or the full MIDI keyboard.

Pickup Height moves all pickup fingers up or down by up to 0.120 mm from their stock positions. Sounding reeds follow a height change over 10 ms, including notes held by the sustain pedal. Raising the fingers moves them farther from the resting bass reeds and closer to the treble reeds. The range is a plugin design choice. Wurlitzer describes voicing individual reeds by adjusting their pickup fingers vertically. [Series 200 service manual, figure O](https://www.jupitervintagepianos.com/wp-content/uploads/2023/10/Wurlitzer-Series-200-Service-Manual.pdf#page=16)

Reed Decay spans 0.5–20×, Hammer Hardness spans 0.5–2× and Pickup Drive spans 0.5–1.04×. All multipliers are neutral at 1×. Reed and hammer settings affect newly started notes. Pickup Drive scales the physical swing in millimetres, including the associated air-drag loss. Cell Response shows the recovery time of the tremolo photocell, from 4.4 to 280 ms. At the stock 35 ms setting its attack is 2.5 ms. The two times scale together. Existing saved multipliers keep their timing. Host automation stored as normalized knob positions spans the wider range, with the stock cell at the same one-third position. With Tremolo Depth above zero, shorter recovery sharpens the pulse and longer recovery smooths it.

With sustain down, repeating a released OpenWurli note carries its reed motion and pickup charge into the next strike. The speed of the reed at the felt changes how much of the next strike reaches the pickup. The two motions combine into one vibrating reed when the hammer leaves. The same-pitch comparison covers both strike orders at different repeat intervals. Independently held mouse and MIDI notes keep their own key ownership.

The wrapper keeps learned voicing enabled. Its retrained corrections apply to the frequencies and decay of modes 2–6. The separate fundamental decay curve still needs pitch-verified reference recordings. The retired MLP pickup-displacement correction is no longer applied. The retired `mlp` and noise IDs are ignored when loading old state. Hiss stays disabled in both native preamps.

Volume retains its existing linear output behavior and 50% default. Internally the v0.10 physical volume network stays at upstream's nominal 80% position and factory reed-bar trim. The +12 dB alignment follows the circuit/speaker chain, then Extra Sag applies optional level-dependent compression with the existing 8 ms attack, 150 ms release and strength of 12. Volume follows these stages, so changing it does not change tone or sag. Extra Sag defaults off and saved settings survive.

The shipping Wurli uses the handwritten preamp and behavioral power amplifier. The optional `heavy-reference` Cargo feature preserves access to the original dual-circuit DSP regression tests. The installed plugin exposes one circuit.

The normal MIDI ranges are 33–96 for OpenWurli, 28–100 for Stage 73 and CP-70B, and 21–108 for CP-80. Extended Notes plays pitches outside these ranges using the nearest physical key’s calibration. Every note retains its MIDI identity for note-off, sustain and choke. [CP-70 scale and pickup harness](../cp80/research/cp70/README.md) · [CP-70B scale, signal path and verification](../cp80/research/cp70b/README.md)

## Build and verify

From the workspace root:

```sh
cargo check -p openwurli-ui
cargo test -p openwurli-ui --lib wurli --quiet
cargo test -p openwurli-ui --test upstream_audio --quiet -- --include-ignored
cargo test -p openwurli-ui --features heavy-reference --test upstream_audio --quiet
./electric-pianos/openwurli-ui/scripts/install.sh
```

The installer rebuilds from the current source, verifies the bundled executables, installs both formats, and verifies the signed installed bundles. Reload the plugin in the host after replacing a loaded bundle.

Release tests cover the model switch, MIDI timing, range changes, voicing, stereo tremolo, master volume, sag and the saved parameter schema. The fixture comparisons use independent upstream renders. [Audio fixtures](tests/fixtures/upstream-0.10.0/README.md)

## License and attribution

OpenWurli DSP is by hal0zer0 and is licensed under GPL-3.0-or-later. This wrapper and its Pleasant UI dependency are also GPL-3.0-or-later; the license text is in [LICENSE](LICENSE). Preserve upstream's license and source attribution when distributing binaries; the complete corresponding source includes the pinned OpenWurli revision and this wrapper.
