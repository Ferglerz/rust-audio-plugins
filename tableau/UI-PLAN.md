# Tableau interface plan

Keep the performance controls in place while the sound changes. A musician should be able to see what can be selected, which inputs are active and what will be saved before making an edit.

## Orbit workspace

The live page uses borderless performance controls. The names cue, the arcs blend and the planets solo. Solo lowers the camera, brings the selected scene forward and shows a single **Biosphere** choice. The sound generates the rest. The [planet mapping](PLANET-PATCHES.md) covers the factory inventory, assignment rules and saved data.

The [Orbit review guide](ORBIT-PREVIEW.md) covers both the live editor checks and the earlier interactive experiments. Use the live renders to assess the controls and the separate study to compare alternatives.

## Audio workflow in 0.33

Keep Inputs beside Output on every page. Each bus shows its own signal, feature and destinations. Keep voice triggering independent from the direct Main send. Flow shows a live trace in each oscillator, then the three filters in signal order with source sends, wet mix, serial links and output gains. Each value links to its editor. Back retraces the route. Instructions stay in the bottom tooltip.

For a walkthrough, start on Initial sound and use Delay on Main without playing a note. Then open Stereo Vocoder and find a missing Aux modulator. Finally use Live Granular Halo to trace a grain window to its input, capture two different buses and undo the second take.

## Compact editor review

The 1436 × 764 editor has one row of tabs for Oscillators, Filters, Flow and Effects. Osc A, B and C stack on the left. The accordion on the right switches between the selected engine and its Unison controls. The two views share a single background. Noise, Osc Modulation and Resonance sit below the three previews. The active tab and detail panel share a rounded outline. Osc Modulation uses neutral text and a grey outline. Inspector and Modulators share a 264 px column. Modulators stacks full-width groups with four macro knobs across the top, 2×2 grids for LFO 1–4, Amp Env 1–4 and Env 5–8, side-by-side Random rates, Expression/Note grids and Inputs, each with one header edit chevron opening a unified group editor. The oscillator pan fields retain 82 px each.

### What changed after reviewing the 0.28 layout

The review used native editor captures and a walkthrough of the pointer actions in the source. The two matrices repeated all 21 sources, but their column positions and row heights changed when switching destinations. A continuous list now keeps the columns aligned. The selected cell determines which controls appear in the footer. Assignments lists saved connections, including those currently muted or unavailable.

Opening the old EQ page hid the rack order and replaced familiar horizontal controls with knobs. The graph now expands inside Effects. The same power and parameter controls serve both sizes. The rack owns the insert order.

For a session with musicians, try two tasks without coaching. Ask them to set a morph to Per note, then return to a partly edited cutoff assignment. Next, have them put EQ before a delay, adjust the bell and check which effect comes next. Watch for lost selections, unintended parameter edits and difficulty returning to the rack.

### Other areas to review

| Area | What belongs together | What to try next |
| --- | --- | --- |
| Oscillators | Oscillators opens with A, B and C visible together. Select a title, waveform or card background to open the engine on the right. The oscillator colour outlines the card and its editor. Keep modulation targets fixed during a drag. Modulators shows four amp envelopes. The chain blends their independent shapes with a shared ADSR. Unused macros, LFOs and envelopes dim until hovered or selected. | Check that players can follow the three default oscillator sends and find the four source envelopes. |
| Oscillator details | Sampler unifies stereo WAV playback, trim markers, Cloud blend and progressive granular reveal. Noise offers White/Pink/Brown/Crackle plus tilt, width and density. Additive shows partials. Resynthesis separates the frequency plot and waveform. | Preview the grain window and scatter range over the sample. |
| Shaping | Per-oscillator Drive and its equilateral Soft/Clip/Fold triangle sit at the top of Osc Modulation alongside Sync. Each oscillator header holds Voices (1–16), Detune, Spread, Rate (1×/2×/4×), Retrigger, Symmetry and Tracking. Each Filter has unified Drive + Shape with a Pre/Post toggle. | Highlight which stages use the drawn curve when editing it. |
| Effects | The rack keeps insert order visible while editing EQ, Vocoder and Waveshaper. The Waveshaper graph exposes nine modulation targets. | Check whether players can find the expansion and place the bell accurately at laptop scale. |
| Motion | Group headers open unified collapsible-row editors for Macros 1–4, LFO 1–4, Env 5–8, Random (Hold & Smooth) and Expression (Velocity, Pressure, Slide), plus the 4-row Source envelopes and shared Inputs editors. Collapsed rows show mini curves/status and expand on click like Filters. | Check whether players switch rows smoothly inside each group and drag sources from the rail while editing. |
| Routes | Assignments lists saved routes. Matrix covers every possible connection. Inspector focuses on one destination. | Check whether people can return to their previous row after a jump to the five morphs. |
| Filters | Collapsible filter rows keep the active filter expanded with a gridless response graph (Cutoff/Res mod overlays appear on drag), equilateral LP/BP/HP triangle, source-colored In sends, titled Core morph / Drive / Feedback right column, Pre/Post drive, per-filter Cutoff spread, and visual downward F1 → F2 → F3 serial arrows between modules. The bottom bus separates Chain (Parallel / Serial switch + F1 → F2 and F2 → F3 sliders), Output mix, Bus image (Stereo) and Feedback loop along the right-column spine. | Highlight the active feedback loop when editing return or delay. |
| Oscillators · Sub & Drift | Sub and Upper layers sit above per-oscillator Pitch/Pan/Level spread (Note + Stack) and Analog drift (Drift, Rate, Scatter, Free phase). Amp timing spread lives in Source envelopes and Cutoff spread lives on Filters. | Verify that Note and Stack offset lanes stay crisp across oscillators. |
| Oscillators · Noise | Source, gridless preview or input meters, circular Level knob, filter sends and a jump button to Osc Modulation. | Keep all noise modulation amounts in Osc Modulation. |
| Oscillators · Osc Modulation | Each receiving row has twelve matrix amounts across Phase, FM and Ring visible together. The rows above hold per-oscillator Drive + Curve triangle, Sync source and Sync. The Noise row links to its editor. Audio rate sits with each LFO’s speed controls and on each input bus. | Make the wires editable sends if they can be selected independently where they cross. |
| Scenes · Orbit | The Orbit tab opens Solar or Galaxy. The header preset name toggles the browser. The floating transport records paths. The sound editor owns scene capture. Latch and playback have locks. Jump Speed always stays with the project. | Check solo switching, cueing, arc dragging, clearing the sky and keyboard audition in both themes. |
| Oscillators · Resonance | The rightmost vertical tab opens the resonator. The Flow node opens it and highlights Mix. | Check whether the active material and mix fit in the Resonance tab. |
| Keyboard and Orbit | The stereo spectrum aligns with the 88 keys. An envelope-driven bracket under the keys shows the chord span and distinct pitch count. Faint output waveforms sit behind the Orbit path. | Check that peaks match natural and black keys, and that the path stays readable during sustained chords. |
| Settings | The panel beside the preset list combines saved voicing and playback overrides with Glide, tuning, expression, MIDI assignment and channel takeover. | Show the last note and retained expression in the tooltip for each MPE channel. |
| Presets | The Orbit browser provides search, favourites, load options and saving. | Preserve the scroll position per galaxy. |
| Inspector, Modulators and Scenes | The left tabs share space and preserve the pinned target. Drag across Inspector to continue a route. Keep all five morph destinations on the right. | Review the Back action after tracing several inputs. |

## 1. Make the inspector useful for tracing a sound

Start with a cutoff moved by both a scene and an envelope scaled by a macro. Clicking the scene chip already shows its incoming routes. The Back button returns to the original parameter and scroll position. Clicking the Via source should show its current multiplier and offer a jump to its editor. Keep a pinned target through page changes. Show the source, raw amount and effective contribution in the bottom tooltip. Let a click on a wire in the signal diagram select its send in the inspector. Highlight the path through the three filters and the active inserts.

**Check** that the whole path can be followed and retraced while a chord is held, without changing a value, cue or undo history.

## 2. Try three more blend controls

| Candidate | Interaction | Implementation check |
| --- | --- | --- |
| Filter response | Arrange low-pass, band-pass and high-pass at the corners of a triangle for the two state-variable models. Keep the current Type control on Bell and Notch. | Use outputs from the same filter state. Preserve the existing low-to-band-to-high path and test the new low/high edge for phase cancellation. |
| LFO shape | Give the standard LFO a square with sine, triangle, saw and pulse corners. Keep the custom curve editor available from the same graph. | Evaluate all four signals at the same phase. Verify that a routed scene follows the displayed curve. |
| Oscillator mix | Give A, B and C a level triangle and one total-level control. Keep Aux levels separate. | Start with a linked view of the existing levels. Check zero-level recovery, headroom, independent automation, and an exact undo of all three values. |

Prototype these on the relevant pages first. Keep each axis available for drag routing, Tab, the inspector and scene recording. A corner should reproduce its existing sound. Use menus for choices such as generator algorithms, input sources and tempo divisions where intermediate values have no musical meaning.

## 3. Make larger galaxies easier to audition

Add a search field spanning all galaxies, category filters for factory sounds and keyboard audition. Keep the selected sound and both scroll positions when closing the browser. Highlight partial-load mode beside the sound name until Full patch is restored. Add a reversible A/B comparison that preserves unsaved work and instance quality.

**Check** with at least 100 user sounds, repeated names across galaxies, long names and an empty filter result. Verify selection, favourite and tag changes after scrolling.

## 4. Make compact windows and motion predictable

Test the shared left column in both themes at laptop size and at the full 1436 × 764 size. Check pinned targets, axis selection and scroll position after a round trip between tabs. Add a reduced-motion preference and let a second tab click redirect the ongoing slide. Keep the header, scene controls, left modulation column and keyboard stationary.

**Check** the smallest supported window for readable values and reachable controls. Rapidly switch pages during a held note and a long reverb tail. Verify that the editor settles without idle animation.

## 5. Share proven controls across Pleasant UI

Audit the remaining plugins for buttons that cycle through more than three options. Prioritize frequent sound-design actions. Consolidate menu placement, checked rows, keyboard selection and scroll-thumb handling in Pleasant UI once a second plugin uses the same behavior. Keep automation and preset ownership in each plugin.

## Performance check for future pads

Measure the installed CLAP at 48 kHz and 128 frames with the `--stress`, `--stress-files` and `--stress-pads` options. The original 16-voice stereo patch has met the 2.67 ms deadline on this Mac and missed it under high system load. With both filter pads centered, eight active corners can miss the deadline even under lighter load. Compare median, p99 and missed blocks under the same load. Profile the four-pole Ladder recurrence and short feedback delays first. Keep 2× oversampling and verify the rendered samples against the current build. Repeat these tests before adding blends that require more parallel processing.
