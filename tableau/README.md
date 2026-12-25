# Tableau

Tableau is a 16-voice, three-oscillator instrument for CLAP and VST3. Each plugin instance has a working sound, a reference sound and four scene slots. The DAW saves them together in the project or plugin preset.

**0.32 starts a new preset and automation format.** Earlier .tableau files are unsupported. Older host state resets to the initial sound. Existing files stay on disk.

When opening an older six-slot 0.32 preset, Tableau keeps the first four scenes and the primary instrument. Keep the original file to preserve removed scenes and Layer B.

**0.33 adds EaganMatrix-inspired continuous expression, visual gesture shapers, and physical modeling.** Presets use `format: 3` and `t33_*` host parameters; existing 0.32 (21-source) `.tableau` files load automatically and pad new sources to zero.

## 0.33 expressive & physical modeling

- **27 modulation sources:** Adds per-voice **Key (X)**, **Strike (dZ)**, **Gesture 1**, and **Gesture 2** (plus external audio mod inputs **In** / **Aux**) directly on the Modulators rail and Matrix.
- **Amp mode & Touch persistence:** Switch **Amp** between `Envelope` (classic ADSR × velocity), `Touch (Z)` (continuous pressure swell from zero velocity with configurable persistence decay), and `Blend` (strike transient plus continuous touch sustain). Available in **Voice → Paths** and **Settings → Expression**, alongside a one-click undoable **Expressive setup** button.
- **Asymmetric Timing:** Per-route **Timing** in **Routes → Assignments** and **Inspector** now exposes **Rise**, **Persist** (independent fall decay up to 3200 ms, or `Match rise`), and **Levels**.
- **Visual Gesture Shapers & upgraded Formula VM:** Open **Gesture 1** or **Gesture 2** in **Motion** for a zero-math shaper with Driver, Combine, Curve, Key (X) tilt, Slide (Y), Rise, Persist, and six recipes (**Bow Swell**, **Strike vs Bow**, **Keyboard Tilt**, **Pressure × Slide**, **Touch Vibrato**, **Resonance Duck**). Switch to **Formula** for a 128-character expression engine adding `z`, `dz`, `key`, `gate`, `env`, `g1`, `g2`, `pow(a,b)`, `mix(a,b,t)`, `ease(a)`, and `clamp(a,lo,hi)` with clickable variable chips.
- **Physical modeling:** **Body** now features continuous material morphing, nonlinear stick-slip bowing, mallet hardness filtering, `dZ` re-strike in Touch/Blend modes, and **Post-filters / Pre-filters / Parallel** placement. Filter Core Pads add **String** and **Pipe** Thiran-allpass waveguides plus a 5-band **Formant** core. Oscillators add the alias-free **DSF** harmonic engine.
- **Expressive presets:** Added **Touch cello**, **Strike and bow**, **Bamboo breath**, **Pluck to glass**, **DSF brass swell**, and **Continuum choir**.

## 0.32 editor

The 1348 × 764 editor has five sections. Voice and Routes have a second row of tabs. Motion shows the selected modulator. The Scenes panel stays visible on the right, with Orbit below the four scene rows.

| Section | Editors |
| --- | --- |
| Voice | Oscillators, Sources, Unison, Filters, Paths |
| Effects | Rack with expandable stereo EQ |
| Motion | One editor for the selected source in Modulators |
| Routes | Assignments, Matrix |
| Settings | Voicing, expression, tuning, MIDI assignments and channel takeover |

Voice opens on **Oscillators**. The three columns keep waveform, tuning, engine controls, pan, level and output drive together. Click a waveform in **Paths** to highlight its column. **Filters** pairs each filter with its four cores and output drive. The amp envelope and its shaper sit below the signal diagram in **Paths**. The Amp shortcut in Modulators opens the same envelope in Motion.

Click an editor chevron in Modulators to open the matching LFO, envelope bank or macro. The source name still supports click, drag and Tab routing. In Assignments or Matrix, click a destination name to reveal its control. Use **Back** in Inspector to retrace a scene input to the previous parameter.

### Choose an engine

Use the engine menu in **Voice → Oscillators** for A, B or C. Click the name beside the menu to open **Sources**. Sources and Unison remember the same selected oscillator. The three oscillators have independent controls and WAV slots. Layer B has its own three oscillators.

| Engine | What it plays | What to try |
| --- | --- | --- |
| Table | Wavetable frames | Import a WAV as cycles, draw a frame or edit harmonics. |
| Sine, Saw, Pulse, Triangle, Noise, Organ, FM | Generated waves | Use Unison, Detune and Spread. Pulse width and FM index use the Position lane. |
| Sample | Pitched stereo WAV | Set Start and End, then choose Once or Loop. |
| Granular | Overlapping grains from the same WAV | Adjust Size, Density and Width. Raise Freeze and route an LFO to Position. |
| Additive | Up to 32 generated partials | Change the spacing with Stretch and the balance with Odd bias and Roll off. |
| Resynthesis | Up to 24 peaks per frame from the WAV | Scrub the waveform and change Scan rate. The upper plot shows the spectrum. |

Sample and Granular use the same player. Switching into Sample sets Cloud to zero and Granular sets it to full. Any intermediate value blends the two. The four new engines each play one stereo or synthesized voice per key. Ring and Fold work on every engine. Phase modulation, FM, Sync and extra unison lanes need a cyclic carrier. **Body** opens from its block in **Voice → Paths**, after the three filters.

Engine selection is fixed across all scenes. Parameters and routing depths can change continuously. Revealing a route to an inactive engine opens its controls for inspection. Select that engine in the oscillator menu to edit its settings or assets.

Try **Three engines** for a combination of granular, additive and resynthesized sound. The four individual examples are **Copper sampler**, **Granular halo**, **Sine lattice** and **Spectral copper**.

### Editor shortcuts

Hover a dimmed control to see what it needs in the bottom tooltip. Unavailable controls keep their settings. You can still prepare a bypassed effect or a stage with its mix at zero. These controls retain their hover feedback.

Click the table name beside an oscillator’s engine selector to open the wavetable editor. A thumbnail selects the frame to edit. The track below the thumbnails controls Position and accepts modulation and automation. Choose **Osc A**, **Osc B** or **Osc C** without leaving the editor. Click **‹ Oscillators** to return to all three rows.

- Click the Tableau logo to open Presets. Click again to return to the previous page. The factory bank has 48 sounds. Scroll either bank with the wheel or drag its scrollbar. **Full patch** opens a list of eight load options that apply to both banks. Use the arrow keys and Enter to select, or Escape to cancel.
- The header **Eco** setting applies to this instance. Preset loads, partial imports and Tableau undo leave the setting in place. The host saves it with the instance. Eco limits unison to four lanes, grain overlap to four and the resonator to 12 modes.
- Select **Inspector** at the top left to slide the Parameter Inspector over **Modulators**. Hover a destination to compare its manual and sounding values. Click to pin the destination, even while Modulators is visible. Click **Pin** again to resume following the pointer. A scene number opens the inputs to that morph without cueing it. The white marker on an input shows its contribution on the newest voice or the global modulation signal. A depth supplied entirely by a scene is marked **Scene**. Solo that scene to edit the depth.
- Drag a depth right or up to increase it, left or down to decrease it. Use **On** to mute, **×** to remove, **Direct** to choose a Via source and **Linear** to choose the response. **Timing** opens smoothing and quantization. Longer input lists scroll. To route from the same column, drag a modulator over the **Inspector** tab. Keep holding and drop on the parameter, a pad axis or a Via selector.
- Drag a **Drive** plot horizontally or vertically to set the amount. Use the triangle next to it to blend Soft, Clip and Fold. The bottom edge mixes Soft and Fold directly. In **Voice → Filters**, choose four cores per filter and drag the square to mix their outputs. Each corner carries its own filter state. The feedback loop belongs to the filter. Selecting a core, moving a pad or routing to an axis raises an idle Blend to 100%. A Blend with its own modulation keeps its value.
- Drop a source on either half of a pad or press Tab to edit X and Y depths separately. A new drop starts at −20% if the axis is above 80%, so it can move inward. Select **X** or **Y** in the inspector to trace each axis. The pad positions, corner choices and modulation depths are scene parameters. Both axes share one undo gesture.
- In **Effects**, click the EQ preview to expand its graph in the rack. The signal chain above the graph shows where the EQ processes the sound. Press Escape to collapse it or click another insert in the chain to reveal that row. Drag the bass and treble handles vertically. Drag the middle handle for frequency and gain, and scroll over it for Q. The graph and rack both edit the same Pleasant EQ parameters.
- Switching editors within a section leaves the tab row in place. Sliding the Inspector in or out leaves the sound controls, scenes and keyboard in place. An open menu owns pointer input and highlighting until you select a row or dismiss it.

See the [interface review and next experiments](UI-PLAN.md) for the proposed follow-up work.

## Playing Tableau

- Open **Presets** from the current sound name at the top left. **Settings** sits beside the voice meter.
- Drag either half of the paired **Pitch** and **Fine** display vertically, scroll to tune or double-click to reset. In routing mode each half becomes its own depth dial.
- The **Modulators** tab groups four LFOs, seven envelopes, performance inputs, random sources and macros. Hover a name for its assignment count. Drag it to a control or scene, or press Tab to adjust several destinations. Drag the track beside a macro to perform it.
- Click a scene name to cue it, the **●** button to arm capture or **S** to solo it for editing. Hover a name to see its full text and saved move count. The percentage and dial both adjust the morph amount. The plus on an empty row arms that scene.
- **Routes → Assignments** lists existing assignments. **Matrix** shows all 21 sources across four scene morphs and 433 sound controls. It opens at Osc A. Choose **Scene morphs** to see all four slots, then **Back to sound** to restore your position and selected cell. Scroll with the wheel or drag the thumb. The group menu jumps to the first control of a section.

## Stereo performance

Stereo modulation renders independent wavetable oscillators one unison lane at a time across a full eight-frame control interval. Each side keeps its own phase, stereo modulation, filter states and sample cursor. In **Voice → Paths**, choose 1×, 2× (default) or 4× independently for each oscillator. Each rate stays fixed across scenes. The shared filter buses run at 2×. Filter core blends can run in blocks when both delay taps refer to earlier blocks. Shorter delays, spans around events, oscillator feedback, audio-rate modulation and captured timbres retain sample-by-sample processing where needed.

Run `python3 -B tableau/scripts/check-installed.py --stress` from the workspace root to measure the installed CLAP. It plays 16 notes with stereo LFO modulation, per-note scene routing, unison, filters and effects. It automates Morph 3 in every block and changes cues during playback. The deadline is 2.667 ms at 48 kHz and 128 frames. The report separates 32 startup calls from 288 steady-state calls. Its audio fingerprint includes every frame, including startup. Compare builds on the same machine with the same preset.

Use `--stress-files` to measure a sustained granular oscillator morphing between two captured WAVs. Each distinct audible file needs processing. Repeated references to one file share its playback state.

Use `--stress-pads` to add both four-corner filters at the center, both Blend controls at 50% and all three oscillator shaper Y axes at 50%. This more demanding case can exceed a 128-frame deadline at 16 voices. Moving a pad to an edge or vertex reduces the number of active cores.

## Try 0.23

### Edit a scene in isolation

Load **Phase bloom**, play a chord, then click **S** on Tide. The scene plays from Base plus its own stored changes. Manual morphs, incoming envelopes, MIDI morph assignments and Orbit pause. The amp envelope, LFOs and other connections inside the sound keep running.

- Adjust a sound control or modulation depth. **Editing 3** means changes go immediately into Tide. Undo and Redo work one gesture at a time. Return a control to its Base value to inherit it again.
- Click another Solo button to compare scenes. Click the highlighted Solo again, press **Exit solo** or press Escape outside a drag or routing mode to return to the current host cue and morph settings. Solo is temporary and ends when the editor closes. Host automation can keep changing the underlying mix.
- Choose **●** for the existing capture workflow. Cue buttons still perform normal recalls. Solo is available on populated rows when nothing is armed.
- When Capture timbre is on, editing WAVs, tables, LFOs, envelope curves and effects order in Solo changes that scene’s snapshot. Without capture these are shared. Engine selection, performance settings and the incoming scene route matrix remain shared.

### Edit visually

- Point into **Pan** to place a source. The centre snaps to C and dots show stacked voices. Pull the left and right circles apart to increase **Spread** or **Width**. In **Voice → Filters**, **Stereo** spreads the first and last inputs in the selected order while leaving the middle input centered.
- Click a number under **Voices** in **Voice → Unison** to set the base voice count. The sample playback icons select Once or Loop. Shift-drag vertically for fine adjustment. Drag-to-route and Tab still work on these controls.
- Drag the peak in the amp, Env 2 or Env 3 graph to set attack. Drag the middle point across for decay and up or down for sustain. Pull the final point left to lengthen release. The rest of the graph remains a draggable modulation source.

## Try 0.22

Load **Phase bloom** and hold a chord. Env 6 loops across the chord, moving toward Tide. Env 7 moves individual notes toward Brass. They also vary the phase modulation between oscillators. Drag either envelope directly onto a scene or hover over its tile, press Tab and adjust multiple morph depths. The **Voice** page keeps the same controls.

### Shape an envelope

Open **Motion** and click a source name in **Modulators**. The editor shows just that source. Click the arrow beside a modulator from any page to open it directly. Drag the coloured title or the source tile to assign it.

- **Hold** selects the point where playback waits for key release. Points are numbered from 1 on the left. Add a point after Hold for a two-stage release.
- **Loop** adds a **From** selector for the first point of the repeating section. Key release leaves the loop at its current level.
- **Once** plays straight through. Duration, tempo sync and key tracking are independent for each envelope.

### Adjust a connection

In **Routes → Assignments**, turn on **Timing** to replace Depth and Via with Smooth and Levels. Choose a named value from either menu or right-click to reset. Switch Timing off to return to the depth controls. The settings keep working. Try five levels and 50 ms on one envelope-to-scene connection. Other destinations of that envelope stay continuous.

Up to 32 routes can use these options at once. Levels divides the source range into 2–32 discrete values. Smoothing follows the steps, with time constants from 1 ms to 1.6 seconds. Both apply before the response curve and Via. Per-note routes keep separate histories.

### Connect oscillators

Open **Voice → Paths**. The oscillator paths stay visible above a three-by-three matrix. Select **Phase**, **FM** or **Ring** to edit its connections. Read from the column into the row. For example, raise **From B** in **To Osc A** to make B modulate A. Drag a cell horizontally or drop a source on it. Switch views without changing the other amounts.

- **Phase** shifts the waveform read position. Try 10–20% on a sine carrier.
- **FM** varies playback speed and can reverse it. **Ring** multiplies the carrier by each selected source.
- Diagonal cells feed an oscillator back into itself. The network uses one oversampled sample of delay and takes its signal before ring modulation. **Matrix mix** scales all 27 connections together. The FM and Ring knobs in the oscillator rows work independently of the matrix.

## Try 0.21

Open **Presets → Glass gears** and play a sustained chord. Macro 3 moves the whole chord toward Tide while Macro 4 moves each note toward Brass according to velocity, pressure and the amp envelope. Try raising pressure while a chord rings. The Macro 3 and 4 sliders change their clock divisions.

### Write a scene modulator

1. Select Macro 3 or 4 in **Modulators** and click **Edit formula** or the current expression in the header.
2. Type `tri(4*t+d)*(.3+.7*d)`. The dotted curve is your drawing. The second curve previews the formula with the current source values. Enter applies the expression and selects Formula mode. Escape cancels. Backspace removes the last character. Applying an empty field restores the original phase modulation formula.
3. Draw on the graph to change the pulse timing and level. Switch between Hz and Sync for free or tempo-based playback.
4. Drag the macro source to a Morph knob, or hover over the source, press Tab and drag one or more destinations. On a morph row in **Routes → Matrix**, choose **Per note** for independent velocity and pressure response. Try `max(p,v*tri(3*t)*e1)`.

| Input | Meaning |
| --- | --- |
| `t`, `d` | Cycle phase from 0 to 1 and the drawn value at that phase |
| `x`, `y` | Outputs of Macro 1 and 2, including the macro processors |
| `v`, `p`, `s`, `w` | Velocity, pressure, slide and mod wheel |
| `l1`–`l4`, `e1`–`e7` | Four LFOs and seven envelopes, with the amp envelope first |
| `r`, `smooth` | Sample and hold, smoothed random |

Use decimal numbers, parentheses, `+ - * / >`, `min(a,b)`, `max(a,b)`, `abs(a)`, `floor(a)`, `wrap(a)`, `tri(a)`, `sin(a)` and `cos(a)`. Trigonometric functions use cycles. For example, `.5+.5*sin(t)` makes a full unipolar sine wave. Division by zero returns zero and the final result is limited to 0–1. Expressions accept up to 64 ASCII characters. The editor compiles them on commit and preset load. **Motion** imports include the generators and macro settings.

## Try 0.20

Load **Orbit glass**, hold a chord and look at **Orbit** in the Scenes panel. The moving point follows a figure eight. Turn Pad mix down to hear the patch without the gesture. Switch to Manual and drag across the surface to hear how the four scenes overlap.

### Perform a scene

- Open **…** beside Record and Play/Pause for Playback, Speed, Influence, Jitter, Note offset, scene radii and Reset. Play/Pause holds and resumes the path at its current position. Pad mix controls how strongly Orbit moves the scenes. Cue fade sets the transition time when switching cues.
- **Orbit** uses Influence and each scene’s radius to determine how close the point needs to get. Shift-drag a scene to reposition it or a path point to reshape the gesture. Right-click a scene to exclude it. Note offset and jitter vary the path across voices.
- Press **Record** and draw one stroke. Release to start Loop playback and centre X and Y. A Pad mix of zero rises to 100%. Undo restores the previous path and settings together. Tableau stores up to 32 points. Playback speed replaces the timing of the original stroke. Try Reverse, Bounce or Random, or select Free to adjust Speed continuously in Hz. Reset clears the pad setup.
- Drag a source to reveal X and Y inside the Orbit graph. Drop it on either axis or on a scene Morph knob. Alternatively hover over the source, press Tab and drag the destination to set depth. You can also edit either kind of connection in **Routes → Matrix**.
- **Capture timbre** adds the current WAVs, wavetables, spectral transforms, LFO and envelope curves, voice offsets and rack order to scene recording. Enabling capture takes a reference snapshot. Set Base updates it. Recall another scene while armed to copy its settings before editing. Each voice crossfades table output. The strongest scene on the latest voice selects the shared curves, voice offsets and rack order in steps. WAVs crossfade according to each voice’s scene weights, including held notes. With capture off each oscillator shares one WAV across all scenes.

### Build the signal path

- **Voice → Filters** brings each response, its input sends and four selectable cores together. **Blend** sets how much of the core mix replaces the original response. Try Ladder, Diode, K35, Vintage, positive or negative comb, Damped, Vowel, Bank, Harmonic or the warp models. Use **Filter FM** to extend fast LFO 1 and 2 routing to the filter controls. **LFO rates** takes you to the shared audio-rate settings in Paths.
- **Paths** changes the modulator for each oscillator. Select a source at the left of each row. Adjust FM, Ring, Sync and Fold beside its waveform. Post fold sits where the filters meet. Click a waveform to edit the oscillator or a filter to open Filters.
- Draw a nine-point transfer curve at the bottom of **Voice → Oscillators**. A stroke across multiple points is one undo step. Raise **Shape mix** to hear it on the voice or choose **Drawn** for a filter shaper. Modulate individual points or change gain, bias, crush and mix.

### Make a modulation source

- The individual Macro 1 and 2 editors process their inputs when switched away from Manual. For velocity-sensitive movement, choose Multiply, set X to LFO 1 and Y to Velocity, then route Macro 1 to a scene. Other operations include min, max, slew, steps, hold, compare, lag, curve, invert and bipolar conversion.
- Macro 3 and 4 can play drawn 16-segment curves as loops, one-shots, gated curves or steps. By default Formula uses a sine function controlled by the drawing and Macros 1 and 2. The macro sliders set playback speed. Select Manual to recover the original macro controls.
- Open the response menu on a connection in **Routes** or **Inspector** and choose **Draw curve…**. Each stroke is one undo step. Up to 32 connections can have custom 17-point responses. Use the response selector in Routes to return to linear.

### Add texture

- Open **Voice → Unison** or click the unison display on an oscillator row. Choose **Osc A**, **Osc B** or **Osc C** to edit that oscillator. Drag or scroll **Voices** to set the stack size from 1 to 16. Double-click to return to a single voice. Eco lets you adjust the first four voices and keeps the additional lanes saved. **Sub** and **Upper** each add a separate voice. Raise its level, sweep its waveform from sine through triangle and saw to pulse, and set **Shift** from zero to 24 semitones. Both start muted at an octave from the oscillator.
- **Drift** moves pitch over time. **Scatter** varies it at note start. **Poly / Stack** blends differences between played notes with differences between the lanes of each note. A single lane uses only the polyphonic pattern. With a stack, a 50 / 50 balance gives both patterns equal weight. Detune and stereo Spread still apply.
- Adjust Pitch, Pan and Level at the left of the graph. Drag or scroll an individual bar to set its share of that range. Double-click to restore the original offset. The cap marks the programmed share and the solid bar follows the spread. Bright dots on active lanes show the combined static offsets for sounding notes. Routing to a row controls its spread. Amp timing, Filter cutoff, Age and Warmth are shared by the three oscillators. Age adds pitch, timing and cutoff variation even at zero spread.
- **Body** excites 4–32 resonances with strikes, bowing or the voice signal. Change the material and adjust tension, damping and pickup.
- **Presets** can load individual components. Open Full patch to choose oscillators, filters, motion, effects, scenes or voice shape. Tags and favourites live in `~/Music/Tableau/Presets/.tableau-index.json`.
- For MIDI control, open **Settings**, select Macro 1–4 or Morph 1–4, press **MIDI learn** and send a CC. **Clear CC** removes the assignment. For heavy patches, Eco limits unison to four voices, grain overlap to four and the body to 12 modes.

## Try 0.10

Open **Voice → Oscillators**, click the table name in row A, choose frame 1 and move Position fully left. Select **Levels** and draw several bars to the right of the fundamental. Switch to **Phase** to change their phase. The right graph previews the edited frame while drawing. Release to rebuild the table or press Escape to cancel. Each stroke is one undo step.

- The range menu selects one of eight groups of 32 harmonics. Levels use a square-root display scale. Phase runs from −180° at the bottom to +180° at the top. Silent harmonics need a level before phase edits are audible. Hover to read the harmonic number, level and phase. Peaks above unity are scaled down together.
- **Copy** and **Paste** transfer a single frame between positions or oscillators. **Tween** replaces all interior frames using the magnitudes and shortest phase paths between the first and last frames.
- Use the transform menu below Output to choose **Stretch** (spread upper harmonics), **Shift** (raise upper harmonics by seven bins while keeping the fundamental), **Smear** (blend with two neighbors on either side), **Skew** (compress toward lower bins), **Odd** (only odd harmonics) and **Comb** (harmonics 1, 5, 9 and so on).
- Turn **Spectral** to blend the transformed spectrum into playback. Drag an LFO onto Spectral or use Tab to edit the depth. Try recording a bright setting in one scene and a dry one in another. With Capture timbre off, the transform choice and edited frames are shared across scenes. The amount and modulation depths can vary by scene. Older tables default to Stretch.
- **Bake** writes the fully transformed sound into only the selected frame. Turn Spectral down to hear the baked result alone. Leaving it up applies the transform again.

## Try 0.9

Open **Voice → Paths**. Turn up A’s **FM**, then change B’s tuning. B can stay silent in the mix. Try **Ring** for metallic sidebands or **Sync** for a hard reset at each B cycle. Sweep A’s pitch with Sync fully up to hear the harmonics change.

- By default B drives A, C drives B and A drives C. Each uses the first lane after shaping, before ring multiplication and level, delayed by one oversampled sample. Deep FM can reverse phase. Sync blends between free and reset phases.
- **Voices** combines the original Unison and Extra parameters in one knob. In modulation mode the **Base** and **Added** depth controls address the original 1–4 voices and the 0–12 additional lanes separately. Large stacks increase CPU use, especially with sustained chords.
- Route **LFO 1** or **LFO 2** to FM, Ring, Sync, spectral warp, phase warp or oscillator drive. Turn up its rate under **Audio rate** to replay the same shape at 20–5120 Hz on those destinations at twice the host sample rate. The fast clock starts per note and runs independently of tempo and normal LFO playback modes. Zero restores normal timing. Scene morphs, Via and other destinations keep their normal eight-sample update interval.

## Try 0.8

Start with **Initial sound**. Drag **LFO 3** onto **Morph 3**. Open **Routes → Assignments** and drop **Env 4** onto **Via** in that row. Hold a chord and listen to the sweep rise and settle. In **Motion**, select Env 4 and switch it from **Sustain** to **Loop**. Now the envelope repeatedly changes how far LFO 3 can take the chord toward Tide. Set the scene connection to **Per note** in **Routes → Matrix** to give every key its own timing.

### Motion curves

LFO 3 and 4 and Env 4 through 7 each have up to 16 points. Drag the panel title or the source tile to route it. Click to insert, drag filled points to move them and hollow points to bend segments. Hold Shift to snap. Right-click to remove an interior point or straighten a bend. The envelopes keep at least two interior points and end at zero.

- **Retrig**, **Free** and **Once** set how each LFO starts and repeats. LFOs are bipolar. The new envelopes are unipolar.
- **Sustain** waits at Hold, initially the penultimate point. **Loop** repeats between the selected points. Vertical lines mark these boundaries. Releasing either mode starts the release at the current level. **Once** plays through without waiting for release. The amp envelope still determines voice lifetime.
- In **Hz** mode drag Rate or Duration horizontally. Duration covers the entire drawing. Click Hz to select a tempo division. Key tracking doubles the playback speed per octave above middle C. These four curves and their timing settings are preset-wide. Select **LFO 1–2 · Env 2–3** to return to the first pair of LFOs and ADSRs.

### Assignments

The list shows nonzero sound and scene assignments. **Muted** means you switched the assignment off. **Paused** means the current configuration prevents editing. You can remove an unavailable sound assignment. Exit Solo to edit incoming scene assignments. Click **All sources** to filter by the last selected source. Click another source to change the filter. Drag vertically on Depth. **On** toggles mute without losing the amount. **Remove** zeros a sound depth in Live or clears a Morph assignment.

**Via** applies one secondary source to a route. A macro at 25% gives a +60% route an effective depth of +15%. Bipolar LFOs map to 0–100% for this multiplier. A scene route uses the same Global or Per note setting for both sources. Sound routes use the voice's sources. Via scales the stored amount without changing it. It does not create recursive routes.

Drag a source onto Via or select one from its menu. Right-click for **Direct**. Via and mute settings belong to the preset. Sound route settings persist when a scene takes its depth to zero. To change the sound of only one scene, edit its depth while armed and save the slot.

## Play an expressive preset

Open **Presets** and choose **Pressure bloom**. Hold a chord and press harder on one key with a polyphonic aftertouch controller. That note moves toward Brass. Slide opens Filter 1 and scans oscillator A. For an example of a slide-controlled scene, load **Orbit lead**, overlap two keys and send CC74.

- **Settings → Poly** gives you 16 voices. **Mono** retriggers the voice on each note. **Legato** keeps the envelopes running across overlapping notes. Both single-voice modes return to the most recent key still held. Switching modes stops the current voices.
- **Glide** takes up to two seconds to travel from the previous gated note. Its time and modulation depths can differ between scenes. Voicing, MPE settings and tuning apply across the preset.
- **MPE** starts off. Select **MPE lower** for master channel 1 or **MPE upper** for master channel 16. The other 15 channels are members. Match the member bend range to the controller, choosing ±2, 12, 24, 48 or 96 semitones. Members default to ±48. Master bend and sustain apply across the zone.
- **Channel takeover** is separate from zone and bend range. **Follow channel** keeps older voices listening to the member channel through release. **Hold on reuse** captures the older voices’ current member expression when another note starts on the same channel. **Hold on release** also captures it at key-up, even with sustain down. Use this if the controller resets bend, pressure or slide before its next note-on. The next note always receives current expression. Master controls and pedals remain live. The channel display tracks following and held voices.
- **Pressure** accepts channel and polyphonic aftertouch. **Slide** accepts CC74 and per-note brightness. Drag either to a sound control or a scene knob. On **Routes → Matrix**, choose **Per note** for independent expression. **Global** uses the newest sounding voice for pressure and slide.
- **Load .scl** imports a Scala scale with 1–256 increasing positive intervals. Use a decimal point for cents or a ratio such as 3/2. The last degree is the repeating interval. A4 stays at 440 Hz. **12-TET** restores standard tuning.
- The 88 keys span A0 through C8. The stereo output spectrum appears behind the keys, with each pitch aligned to its key. The two faint traces in Orbit show the left and right output waveforms even when Pad mix is zero. Analysis runs in the editor. The instrument still accepts all 128 MIDI notes.

## Save and recover a sound

The **Presets** page has 48 factory sounds. Click **Save as**, type a new name and press Enter. Escape cancels. Each `.tableau` file contains Live, Base, scenes, modulation, macro and morph positions, the current cue and fade, effects order, performance settings, tuning, custom wavetables and embedded WAVs. Existing files are never overwritten.

User sounds live in `~/Music/Tableau/Presets`. Copy a shared preset there and press **Refresh**. Scroll the User list to browse. Each instance also saves the active sound with the DAW project, so playback does not depend on the preset file.

**Undo** and **Redo** cover the last 32 editor changes, including loading a preset, drawing a waveform and editing a scene. A drag counts as one edit. This history lasts while the editor is open. It does not track host automation or remove files saved to disk.

## Build a sound with oscillators and a sample

1. Open **Voice → Oscillators** and raise **Level** in column C. Oscillator C starts muted so existing sounds play as before. The three oscillators each start with five frames, tuning, pan, gain and a dedicated shaper.
2. Click the table name in column C. Click, drag or scroll across the frame thumbnails, then draw on the large waveform. Release to hear the edit or press Escape to discard the stroke. The small output graph shows the blend at the current Position after spectral warp, phase warp and shaping. Drag across it to change Position. The selected thumbnail determines which frame you edit. Drag the marker below the thumbnails to change the sounding Position independently.
3. Open **Voice → Unison**, select **Osc C** and set **Voices** to two, three or four. **Detune** sets the pitch spread on either side of the center, up to 50 cents. **Spread** sets the stereo width. Back on **Oscillators**, **Spectral** blends toward the selected transform, initially Stretch. **Phase warp** bends the playback phase within each cycle.
4. To import a table, select the WAV's cycle width before pressing **Load WAV**. Choose 256, 512, 1024 or 2048 samples per cycle. Tableau selects 5–60 frames in groups of five across the complete cycles, sums stereo to mono, and resamples each frame to 1024 points. Use **Duplicate** to insert a copy after the selected frame or **Delete** to remove it. Edited tables hold 2–60 frames. All frames remain visible in one strip. **One cycle** uses the full file as one waveform. **Factory** restores the selected oscillator’s original table.
5. For pitched playback, select **Sample** in any oscillator column. Click the name beside it, choose **Load WAV**, and drag the trim markers. Select **Granular** to keep the same file and start with the grain signal. Adjust Cloud to taste.
6. For two WAVs on one oscillator, turn on **Capture timbre** in Scenes. Set Base with the first file loaded. Arm a scene, load the second file, then save the scene. Return to Base, hold a note and turn its Morph knob. To replace a single saved file later, Solo that scene before loading the replacement.

The WAV reader accepts mono or stereo integer PCM or 32-bit float, 8–192 kHz, from two to 1,200,000 frames. Samples are embedded as stereo 16-bit PCM at the original rate. Wavetables store the drawn cycles and rebuild their band-limited versions when loaded. Replacing a recording or drawing changes the shared asset for every scene in that preset. The 28 additional source controls and their modulation depths can be captured and morphed independently in each scene.

## Split or chain the filters

Open **Voice → Filters** or click a filter in **Paths**. The left column controls the input and response. Its matching four-core mix sits on the right. In **Initial sound**, A feeds Filter 1, B feeds Filter 2 and C feeds Filter 3. Shared noise feeds Filter 1 through Aux. Sub and Upper follow the sends of their parent oscillator.

- Drag the **A**, **B**, **C** and **Aux** sends horizontally. Send one oscillator to multiple filters to split it. Turning all three sends down silences that source.
- Drag a response handle horizontally for cutoff and vertically for resonance. Drop a modulator on the plot to route it to cutoff. Drag a numeric field vertically to change its value, or drag a horizontal track along its length.
- Choose one of six orders below Filter 3. The two sliders follow the selected order. At zero the three filters run in parallel. At 100% a link sends the whole output into the next filter. At 50% half goes forward and half stays in the output mix. Each filter keeps its own direct sends.
- Drag the triangle toward **F1**, **F2** or **F3** to mix the remaining outputs. Double-click for equal levels. The upper and lower halves accept separate X and Y modulation. With both links at 100%, only the last filter has a direct output.
- **Crossfeed** blends each feedback tap with the preceding filter’s delay. The last feeds back into the first. **Loop drive**, **Loop curve** and **Loop HP** shape all three returns. **Paths** shows the current order, links and output levels.
- **Model** blends between a 12 dB/octave state-variable filter, a 24 dB/octave cascade, a notch and a bell. **Type** sweeps low-pass, band-pass and high-pass on the first two. On the notch it moves toward all-pass, and on the bell it adjusts gain. The plot shows the linear response including Mix, before nonlinear drive.
- **Tracking** at 100% shifts cutoff by one octave for every octave played relative to middle C, including pitch bend. **Mix** blends the input with the filtered and shaped output. Drag the Drive graph at the right of each row to adjust that filter’s output shaper.
- Arm a scene, change the sends and routing, then save it. Drag an LFO onto its Morph knob to move between those signal paths. The sends, filter controls and their modulation depths are stored as scene moves.

## Build a stereo effects chain

Open **Effects** and click the power icon on a row. Bypassed rows turn grey and remain editable. Rate, Depth, Feedback and Mix each have a consistent track shape across the rack. The rack processes the stereo mix from top to bottom, after the voices. Drag the name or grip to move an effect. Release outside the rack or press Escape to cancel the drag. The preset stores the order. With **Capture timbre** enabled, scenes can also store their own insert order. A short fade through the dry signal protects live reordering, and the buffers move with each effect.

- **Chorus** uses two moving taps per side. Rate, Depth, Tap delay and Stereo set the speed, excursion, center time and stereo phase offset.
- **Phaser** sweeps six all-pass stages around Center. Turn up Resonance for sharper peaks.
- **Flanger** uses shorter delay times. Regen ranges from negative to positive for different comb responses.
- **Delay** spans 10 ms to two seconds. Time changes bend the pitch of the repeats. Low cut and High cut filter the echoes. Full Ping-pong sends the summed input to the left first and alternates subsequent repeats.
- **Reverb** uses eight damped, interconnected delays. Size changes their lengths. Decay is the nominal time for a 60 dB drop. Pre-delay separates the first reflections from the dry sound.
- **EQ** has shelves at 140 Hz and 5.7 kHz and a peak with adjustable frequency, gain and Q. The graph shows the response at the current Mix setting. Select the EQ insert in the Effects chain to expand it.
- **Compressor** uses the louder channel to control both sides. The red line shows gain reduction. Makeup adds gain after compression.

Drag a slider horizontally to change its value. While you drag a row, its neighbors slide into place and the signal path above the rack previews the new order. Drag a source over a slider or power icon and scroll to set the modulation depth before dropping it. After the drop, drag vertically to edit the depth. Power scales Mix continuously during morphs, leaving the chosen Mix setting intact. At zero power or zero mix the effect clears its history. The rack starts bypassed on Initial sound.

Try arming the fourth scene, enabling Delay and Reverb, then saving the scene. Recall Base and drag Env 3 onto Morph 4. The rack is shared by the whole chord. The newest sounding voice drives it, including per-note scene moves. After the last voice ends the shared sources take over. Keep the effects enabled in the underlying sound if you want their tails to continue after a per-note morph releases.

## Try the Motion tab

Hold a chord on **Base**, drag **LFO 1** from the left column onto **Morph 3** and release. Click the selected source again to leave routing mode. In **Motion**, switch **Classic** to **Custom** and pull the high point toward the start of the graph. Open **Hz** and choose **1 bar**. You should hear a quick sweep into Tide and a slower return.

For independent movement on each note, drag **Env 2** onto **Morph 2**, open **Routes → Matrix**, select the Env 2 cell on the Brass row and switch **Global** to **Per note**. Deselect the source before editing the envelope. Try a long attack on Env 2 and a short one on the amp envelope. Each note starts promptly, then slowly takes on the sound of Brass.

### Edit the two LFOs

- **Classic** uses the Shape slider to blend between sine, triangle, saw and pulse. **Custom** uses your drawing. Toggle between them without losing the drawing.
- Click the graph to add a point, up to 16 including endpoints. Drag a solid point to move it. Shift snaps to sixteenths of a cycle and eighths of the bipolar range. The endpoints stay at the start and end of the cycle. Right-click an interior point to remove it.
- Drag a hollow handle to bend a segment. Right-click it to straighten the segment. **Reset** restores the drawing and playback options for that LFO.
- **Hz** uses the Rate slider. Choose a host tempo division from 1/32 to four bars, with a 120 BPM fallback. A bar here is four quarter notes. Dimmed Rate and Shape settings become active again in Hz and Classic modes respectively.
- **Retrig** restarts on a note or chord. **Free** starts new voices from the running phase. **Once** holds the end value after one pass. **Key** scales the rate by pitch relative to middle C. The **R** menu selects the right channel’s phase offset from 0° to 180° in 45° steps, including modulation routed to scenes.

### Additional sources

**Env 2** and **Env 3** have independent ADSR controls and follow sustain. They run for the lifetime of the sounding voice. Drag the envelope graph, title or source name in the left column to route it. The amp envelope still determines when the voice stops.

**Hold** jumps between random values. **Smooth** glides between them. Drag either label to assign it and the slider below it to set the rate. **Macro 1–4** are host-automatable unipolar controls. Drag a macro label to connect it, then drag the slider beside it to perform it. A macro has the same value for every voice.

The extra envelope settings, random rates and all sound routing depths are captured in scenes. Custom drawings, LFO playback options, macro positions, route response curves and connections driving scene knobs belong to the preset and survive cue changes.

## Make a variation

1. Play MIDI or hold a key on the on-screen keyboard. Start with **Live** and dial in a sound.
2. Press **Set base** to make that sound the reference. **Base** recalls the reference. **Live** returns to your last working sound.
3. Arm the third scene with **●**, turn up Mix drive, lower Cutoff and press **Save**. This replaces that scene’s saved moves. Use **+** to arm an empty row.
4. Click **Base**, arm the fourth scene and click the third scene’s name. Change Release and save the fourth scene. The third scene stays intact.
5. Click the third scene’s name and turn the fourth scene’s **Morph** knob. At full depth you hear the fourth scene. Adjust **Cue fade** to set the time for a direct recall, from immediate to four seconds.

A scene stores absolute targets only for controls and sound route depths that differ from Base when saved. Returning a control to its Base value removes the move when you save. Set a new Base at any time, and every unstored control follows it. Saving a morph captures the manual blend. The changing contributions from modulation are excluded. Cue fade, Morph positions and the routes driving them stay outside the scene.

While armed, clicking a scene applies just its stored moves and preserves other edits. For an exact copy, start on Base. **Cancel** disarms and leaves the working sound in place. To erase a scene, arm it, click **Clear**, then **Confirm**. Right-click a saved name to rename it and press Enter.

## Modulate a scene

1. Start on **Base**. Hold a chord and drag **LFO 1** over the **Morph 3** knob beside Tide. Listen while hovering. Release to connect, or move away and release to cancel. Escape also cancels.
2. At a manual setting of zero, the new connection sweeps the whole sound from Base to Tide and back. The knob retains its manual position. The colored arc shows the range, and the white marker tracks the latest note.
3. While the source is selected, drag the Morph knob vertically to edit signed depth. Click the source again to edit the manual position. Right-click the destination with the source selected to remove the connection.
4. Open **Routes → Matrix** and jump to **Scene morphs** if the morph rows are above the visible area. Select a cell to change its scope, polarity or bypass. Try **Amp env** on **Morph 2**, then select **Per note** and play a broken chord. Each note moves toward Brass as it attacks and falls back as it releases.

All 21 sources can drive any of the four saved slots. The four morph rows contain 84 possible connections. Each connection has a signed depth and three switches saved with the plugin preset. Cue changes and armed copies leave them in place. Clearing a slot removes its connections.

- **Global** starts retriggered LFOs and envelopes with the first note of a chord. The envelopes release after the last note, including notes held by sustain. Global velocity follows the latest strike. Global wheel follows the latest CC1.
- **Per note** follows each voice's own phase, envelope and velocity. The wheel follows that note's MIDI channel.
- **Unipolar** starts at the manual or automated knob position. Dropping a new source targets 100% from the lower half of the knob or 0% from above halfway. **Bipolar** moves to both sides of the starting position. For a full symmetric sweep, use a 50% knob position and 50% bipolar depth.
- **Bypass** keeps the depth and options. Dropping the same source again reactivates the connection. **Remove** clears its settings.

The engine adds the modulation offsets to each Morph position, limits each result to 0–100%, then applies the same proportional blend as manual morphing. Every eight host samples it blends all 433 sound controls and 9,093 sound routing depths before applying voice modulation. A scene that changes its own LFO speed or envelope timing affects the next update. Voice smoothing keeps changes continuous.

## Route a source

- **Drag to audition.** Drag a source onto a sound control or a saved scene. Scroll while hovering to audition a signed depth. Hold Shift for finer steps. Release to connect. Move away or press Escape to cancel. A new sound route starts at +20%. After a drop the source stays selected for fine adjustment.
- **Tab to edit several depths.** Hover over a source and press Tab, or click its label outside Motion. Drag destination knobs vertically to set positive or negative depths. Try Env 2 on Cutoff, Position and Morph 2 in one pass. Click a different source to switch. The center of each dial is zero depth. Its outer arc shows the modulation range around the manual setting.
- **Return to the sound.** Press Tab again, click the active source or use its header button. With the pointer over a regular knob, Tab resumes the last source, initially LFO 1. Tab works when the host passes it to the editor. It ignores active drags and text entry.

Hold Shift for smaller moves. Right-click a destination in depth mode to remove its route. Depth edits on sound controls are stored in scenes. Routes to Morph knobs stay with the preset.

**Routes → Matrix** contains 9,093 sound connections and 84 morph connections. The source columns stay aligned as you scroll between them. Drag a cell vertically to edit it. LFOs are bipolar on sound routes. The other sources are unipolar. The graphs and white markers follow the newest voice or the shared source for global modulation.

The footer follows the selected connection. Open **Linear** to select Ease in, Ease out, S curve, Steps or **Draw curve…**. On bipolar connections the response preserves the sign and the center point.

**Voice** starts with all three oscillators side by side with their shapers. Open a row’s detail editor to edit the selected engine. Drag the frame strip to scan a wavetable. **Voice → Paths** connects the oscillators, filters and amp. In **Voice → Filters**, drag a response plot horizontally for frequency and vertically for resonance. Double-click a control to reset it.

The eight independent shaping stages sit in the oscillator rows, the pre-filter mix, the three filter rows and the amp panel. The mix shaper processes each direct send bus before the filters. Zero drive bypasses that stage. The triangle blends soft saturation, hard clipping and folding. The voice path runs at twice the host rate and reports 12 samples of latency.

## Perform and automate

- Clicking a scene name cues that sound and resets all four morph knobs. Editing a recalled or blended sound copies it to Live before the first change.
- Automate **Cue** to select Live (0), Base (1), or scenes 1 through 4 (2–5). Host Cue automation leaves the independent Morph lanes in place. Empty slots have no morph weight.
- The current cue contributes the unused weight. When the total exceeds 100%, the active scene weights scale proportionally. Two full knobs give an equal blend.
- Automate individual sound controls and route depths on Live. With MPE off, pitch bend spans two semitones each way. CC1 drives the wheel source and CC64 controls sustain.

## Design limits

Tableau stores repeated WAV references once. Portable presets have a 128 MiB limit including scene snapshots.

The routing diagram offers defined paths. Filter models are original approximations. Macro processing reuses the four macro outlets. Formulas support arithmetic and functions with no loops or user scripts. WAV analysis tracks peak magnitudes and frequencies across up to 256 windows, without phase-locked reconstruction.

## Build and verify

Run from the workspace root on macOS.

```sh
cargo check -p tableau
cargo test -p tableau oscillator_engine_ --quiet
tableau/scripts/install.sh
python3 -B tableau/scripts/check-installed.py --engines
python3 -B tableau/scripts/check-installed.py --demo target/tableau/Tableau.wav
cargo test -p tableau render_editor --quiet -- --ignored --test-threads=1
```

Orbit glass combines a figure-eight scene gesture with ladder and vowel filtering, granular playback, a glass resonator and velocity-scaled LFO modulation of the body mix. It uses four lanes on A, fast LFO 2 modulation of A’s FM depth and a scene-dependent sync blend on B. The demo layers the 32-harmonic Opal wavetable and scene-controlled Smear on oscillator C with a short synthesized strike loaded into the sample player. The first eight seconds use a custom, tempo-synced global LFO to morph Live toward Tide, moving from a parallel split to a serial chain. The second pass uses Env 2 on each note to morph Ember toward Brass. Looping Env 4 scales the first sweep. LFO 4 scales Env 2 on the second pass. Pressure morphs toward Aurora via Env 5 and Slide changes resonance via LFO 3. Both passes use a reordered effects chain with 375 ms echoes, chorus, phaser, flanger, EQ, reverb and compression. The last four seconds let the sound decay.

To render just a few views without exporting presets or a video, run the following on macOS.

```sh
TABLEAU_PREVIEW_PAGES=Effects,EQ,Routes,SceneRoutes cargo test -p tableau --quiet ui::tests::render_editor -- --ignored --exact
```

The full render command needs macOS OpenGL and ffmpeg. It renders the editor pages and a 30 fps video in `target/tableau`. The editor test exports and reloads the opening sound as `target/tableau/Orbit glass.tableau` and exports `Glass gears.tableau` and `Phase bloom.tableau` to the same folder. The video test compares the stereo engine output to the installed CLAP recording before encoding.
