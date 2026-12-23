# Tableau interface plan after 0.32

Keep the performance controls in place while the sound changes. A musician should be able to see what can be selected, which inputs are active and what will be saved before making an edit.

## Compact editor review

The 1348 × 764 editor has five main tabs. Both navigation rows stay fixed. Inspector and Modulators share a 176 px column. The oscillator pan fields in Voice retain at least 69 px each.

### What changed after reviewing the 0.28 layout

The review used native editor captures and a walkthrough of the pointer actions in the source. The two matrices repeated all 21 sources, but their column positions and row heights changed when switching destinations. A continuous list now keeps the columns aligned. The selected cell determines which controls appear in the footer. Assignments lists saved connections, including those currently muted or unavailable.

Opening the old EQ page hid the rack order and replaced familiar horizontal controls with knobs. The graph now expands inside Effects. The chain stays in view, and the same power and parameter controls serve both sizes. The rack owns the insert order.

For a session with musicians, try two tasks without coaching. Ask them to set a morph to Per note, then return to a partly edited cutoff assignment. Next, have them put EQ before a delay, adjust the bell and check which effect comes next. Watch for lost selections, unintended parameter edits and difficulty returning to the rack.

### Other areas to review

| Area | What belongs together | What to try next |
| --- | --- | --- |
| Voice | Oscillators opens with A, B and C visible together. Each row opens the shared wavetable editor from its table name. The amp envelope sits below the signal diagram in Paths. | Check that players can follow the three default oscillator sends and find the amp using its shortcut. |
| Voice · Oscillator details | Sample and Granular share a stereo WAV, trim markers and Cloud blend. Additive shows partials. Resynthesis separates the frequency plot and waveform. | Preview the grain window and scatter range over the sample. |
| Voice · Shaping | Each row has a draggable Drive graph and a triangle. Mix drive and the transfer curve sit under the oscillators. Amp drive sits beside the envelope. | Highlight which stages use the drawn curve when editing it. |
| Effects | The rack shows insert order during EQ editing. | Check whether players can find the expansion and place the bell accurately at laptop scale. |
| Motion | Show the selected modulator. The left rail switches sources without pagination. | Check whether players find the editor chevrons while routing. |
| Routes | Assignments lists saved routes. Matrix covers every possible connection. Inspector focuses on one destination. | Check whether people can return to their previous row after a jump to the four morphs. |
| Voice · Filters | Each of the three rows pairs a response and input sends with its own four-corner pad. The order menu sets two links across all three filters. A triangle blends the remaining outputs. | Highlight the active feedback loop when editing return or delay. |
| Voice · Unison | Three oscillator tabs combine stacks, lower and upper voices, pitch motion and editable polyphonic and unison offsets. Timing and cutoff follow the mixed note. | Check that players understand why Age can leave a nonzero range when a row is at zero. |
| Voice · Paths | Source selection, cross modulation, extra voices and Fold share a row for each oscillator. Post fold sits after the filters. The three matrix modes stay below the diagram. | Make the wires editable sends if they can be selected independently where they cross. |
| Scenes · Orbit | Record and Play/Pause sit above the graph. The menu holds playback settings, influence, radius, jitter, note offset and reset. Pad mix and Cue fade stay visible. | Check whether players can locate X and Y when dragging a source and adjust the depth of either axis independently. |
| Voice · Body | Open the resonator from its post-filter block in Paths and return directly to the diagram. | Check whether the active material and mix fit in the Body block. |
| Keyboard and Orbit | The stereo spectrum aligns with the 88 keys. Faint output waveforms sit behind the Orbit path. | Check that peaks match natural and black keys, and that the path stays readable during sustained chords. |
| Settings | Voicing, tuning, expression, MIDI assignment and channel takeover share one page. | Show the last note and retained expression in the tooltip for each MPE channel. |
| Presets | Keep the two banks alongside one set of import controls. Both use the same browser toggle. | Add search and preserve both scroll positions. |
| Inspector, Modulators and Scenes | The left tabs share space and preserve the pinned target. Drag across Inspector to continue a route. Keep all four morph destinations on the right. | Review the Back action after tracing several inputs. |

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

## 3. Make larger banks easier to audition

Add a search field spanning both banks, category filters for factory sounds and keyboard audition. Keep the selected sound and both scroll positions when closing the browser. Highlight partial-load mode beside the sound name until Full patch is restored. Add a reversible A/B comparison that preserves unsaved work and instance quality.

**Check** with at least 100 user sounds, repeated names across banks, long names and an empty filter result. Verify selection, favourite and tag changes after scrolling.

## 4. Make compact windows and motion predictable

Test the shared left column in both themes at laptop size and at the full 1348 × 764 size. Check pinned targets, axis selection and scroll position after a round trip between tabs. Add a reduced-motion preference and let a second tab click redirect the ongoing slide. Keep the header, scene controls, left modulation column and keyboard stationary.

**Check** the smallest supported window for readable values and reachable controls. Rapidly switch pages during a held note and a long reverb tail. Verify that the editor settles without idle animation.

## 5. Share proven controls across Pleasant UI

Audit the remaining plugins for buttons that cycle through more than three options. Prioritize frequent sound-design actions. Consolidate menu placement, checked rows, keyboard selection and scroll-thumb handling in Pleasant UI once a second plugin uses the same behavior. Keep automation and preset ownership in each plugin.

## Performance check for future pads

Measure the installed CLAP at 48 kHz and 128 frames with the `--stress`, `--stress-files` and `--stress-pads` options. The original 16-voice stereo patch has met the 2.67 ms deadline on this Mac and missed it under high system load. With both filter pads centered, eight active corners can miss the deadline even under lighter load. Compare median, p99 and missed blocks under the same load. Profile the four-pole Ladder recurrence and short feedback delays first. Keep 2× oversampling and verify the rendered samples against the current build. Repeat these tests before adding blends that require more parallel processing.
