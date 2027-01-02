# Tableau

Tableau is a 16-voice, three-oscillator instrument for CLAP and VST3. Each instance has a working sound called Live and five independent scene slots. The DAW saves them together.

**Tableau 0.48 changes the preset and project format.** Earlier presets cannot load. Earlier DAW states open at the initial sound. Existing parameter IDs are unchanged. The new amp envelope blend and its four shared stages have their own automation IDs.

**Orbit preset format.** Every saved scene includes its biosphere. Jump Speed belongs to the plug-in instance. The host saves it with the project under the existing automation ID `t47_fade`. Loading a preset, including a partial load, leaves it alone. The preset reader rejects older `.tableau` files containing the removed top-level `fade` field.

## Blending amp envelopes

Start at **100% Link** and shape the shared ADSR on any of the four rows. Click the chain icon to switch to **0%** and edit each layer independently. Once the shapes differ, changing one version leaves the other intact. The settings travel with Live and each scene. Each row keeps its own targets, combination and retrigger settings.

Click the chain to switch between the endpoints, or drag it for a continuous blend. Both sets of envelopes run throughout each note, so the blend works during attack, sustain and release. At intermediate settings the rows edit the independent version.

For a wheel sweep, drag the **Mod** label above the modulation wheel onto the chain. At 0% the default route goes to 100% as the wheel rises. At 100% the route goes in the opposite direction. Adjust depth in the usual way. The chain follows the sounding blend while the edit target follows the manual setting.

## Expression and physical modelling

- **Velocity**, **Pressure**, **Slide** and **Glide** sit at the bottom of the macro column, below the audio sources. Open the chevron beside Velocity, Pressure or Slide. The mode dropdown controls every modulation route from that source.
- **Direct** passes the performance input through unchanged and is the default. **Shaped** applies the selected driver, curve and combination. **Formula** evaluates an expression. Shaped and Formula share Rise and Persist. Each expression reads the incoming velocity (`v`), pressure (`z`) and slide (`s`) before processing.
- **Amp mode & Touch persistence:** Use the selector on **Source envelopes** to choose between `Envelope` (classic ADSR × velocity), `Touch (Z)` (continuous pressure swell from zero velocity with configurable persistence decay), and `Blend` (strike transient plus continuous touch sustain). Available in **Source envelopes** and **Settings → Expression**, alongside a one-click undoable **Expressive setup** button.
- **Asymmetric Timing:** Per-route **Timing** in **Modulators → Mod routes** and **Inspector** now exposes **Rise**, **Persist** (independent fall decay up to 3200 ms, or `Match rise`), and **Levels**.
- **Shaped** offers eight presets including Velocity Curve, Bow Swell and Slide Sweep. In **Formula**, click the expression to edit it. Enter applies it and Escape cancels.
- **Physical modeling:** **Resonance** now features continuous material morphing, nonlinear stick-slip bowing, mallet hardness filtering, `dZ` re-strike in Touch/Blend modes, and **Post-filters / Pre-filters / Parallel** placement. Filter Core Pads add **String** and **Pipe** Thiran-allpass waveguides plus a 5-band **Formant** core. Oscillators add the alias-free **Discrete Summation Formula (DSF)** harmonic engine.
- **Expressive presets:** Added **Touch cello**, **Strike and bow**, **Bamboo breath**, **Pluck to glass**, **DSF brass swell**, and **Continuum choir**.

## Editor

Use the button beside the appearance selector for full screen on macOS. Click it again or press Escape to restore the window. Windowed resizing fits the whole editor to the available width and height.

The 1436 × 764 editor has one row of tabs for **Orbit**, **Oscillators**, **Filters**, **Flow** and **Effects**. Click **Oscillators** to return to the last detail view. Click it again to show the selected engine. The Scenes panel stays visible on the right on editor pages, with Orbit below the five scene rows.

Open **Orbit** for the 3D performance view. Click the **preset name** to toggle the browser. **Solar** shows the five scenes in the current sound. **Galaxy** shows the preset collections, including **Recents** and **Favourites**. Click a galaxy to enter it or drag its icon onto the piano to audition a preset. Low keys select darker sounds and high keys select brighter sounds.

When the galaxy you enter doesn’t contain your current patch, its name, home galaxy, scenes and Orbit controls move to the right. You can keep playing and editing it while browsing. Click **Solar** to return without reloading, or click a star or its name to load a preset. A partial load keeps the current patch in its original galaxy.

Click a planet to solo it. The camera turns down toward the orbital plane and brings that scene forward. Click another planet to switch, or click the foreground planet or **Exit solo** to return to the blend. Click **Biosphere** in solo to choose Dune, Glacier, Lagoon, Canopy, Caldera or Aurora. The scene’s sound determines the terrain, rings and weather. [How scenes become planets](PLANET-PATCHES.md) describes the sound mapping and factory choices.

In Solar, click the **name** to cue a scene or drag its **arc** to blend. The red dot beside Play records a path. Use the Scenes panel on the sound editing pages to record, replace or clear scenes. The corners at the upper right toggle **Clear sky**. The locks beside **Latch** and Orbit playback preserve those settings across preset loads. The playback lock also preserves the recorded path and planet positions.

| Section | Editors |
| --- | --- |
| Oscillators | A, B and C with engine details or Unison, plus Noise, Osc Modulation and Resonance |
| Filters | Three shared filters, their input sends, cores, drive, order and feedback |
| Flow | Live oscillator waveforms, pre-filter drive, filter sends and output gains |
| Effects | Rack with expandable EQ, Vocoder and Waveshaper |
| Modulators arrows | Motion editor for the selected source |
| Bottom of Modulators | Mod routes opens assignments. Matrix opens the full routing grid. |
| Orbit | Solar and Galaxy views, solo and biospheres, path playback and motion sources |
| Preset name | Preset browser, favourites, load options and saving |
| Settings cog | Performance settings, tuning and MIDI Learn |

Tableau opens on **Oscillators**. Osc A, B and C stack down the left of the editor. Each tab shows the engine and waveform above Level, Pan and Pitch. Drag across the pan arc to position a layer. Its smaller dots show the spread of unison voices. Select A, B or C to see its Retrigger, Symmetry, Tracking, Drive and shaping triangle in the editor on the right. Click the vertical **Unison** button at its right edge to expand the stack editor. The engine folds into a vertical button. While Unison is open, click an oscillator title, waveform or empty area of its card to switch stacks. Click the vertical **Osc A**, **Osc B** or **Osc C** button to return to the engine. The **Noise**, **Osc Modulation** and **Resonance** tabs sit below Osc C. **Osc Modulation** opens the shared matrix. The coloured outline follows the selected oscillator. Click an oscillator in **Flow** to highlight its tab.

**Filters** pairs each filter with its four cores and output drive. **Flow** puts feed level on the Feed node and Pre-filter Drive between sources and filters. Each oscillator shows its live waveform summed to mono across playing voices before the filter sends. The traces scale independently so quiet oscillators stay readable. Filter routing follows the current chain order and shows cutoff, sends from A, B, C and Feed, and the wet mix. **To next** shows how much is sent on to the next filter. **To mix** shows the output gain after that send and the filter blend. Click a value to open its control. The synth and direct input meet at Effects before Out. Click **Effects** in the diagram to open the stereo rack. Use the chevron beside Env 1–4 in Modulators to open all four source envelopes.

Click an editor chevron in Modulators to open the matching LFO, envelope bank or macro. The source name still supports click, drag and Tab routing. In Assignments or Matrix, click a destination name to reveal its control. Use **Back** in Inspector to retrace a scene input to the previous parameter.

### Connect audio

Open **Inputs** beside Output to compare Main In and Aux In side by side. A bus can have signal even when nothing is playing. **No bus** means the current host layout omits that input. **Silent** means the bus exists and has no measurable signal after gain and channel processing.

- **Use Tableau as an effect.** With **Initial sound**, raise **Send level** under **Direct** to send Main In straight to Effects without a note. Turn on Delay and raise its mix. Lower the direct send to zero to stop feeding the rack. Previously saved Rack thru settings recall as MIDI with the send at 100%.
- **Play a live oscillator.** Choose Live In or Live Cloud and select its input. Play a MIDI note, choose **Hold** for a continuous voice, or select **Audio gate** and adjust its source and threshold. Trigger settings apply to the voice. You can select a different bus for each oscillator.
- **Trace a route.** Click the destination count on either bus. Solid lines identify audio paths and dashed lines identify control signals. Click a destination to find its control. Click the count again to restore that bus’s modulation controls, or press Escape to close both lists. Open **Flow** to follow the three oscillators and the fourth filter feed through Resonance, the amplifier and Effects. **Back** returns to the previous editor.
- **Modulate a parameter.** Select Envelope, Transient, Brightness, Pitch or Width. Drag the dotted handle beside the selector to a parameter, scene row or planet in the small Orbit. In Inputs, the Main and Aux **Audio rate** levels switch supported routes to the incoming waveform independently of the two LFO rates.
- **Capture a take.** Click **Capture** on a bus or use the capture button on a live oscillator to freeze up to two seconds of that input. Check the waveform and duration, then choose a destination oscillator and Sample or Table. Confirm to replace that source and switch engines together. Escape cancels. Undo restores the previous source. Saving a scene includes the captured source.
- **Check the rack.** The Vocoder shows separate carrier and modulator levels. For **Stereo Vocoder**, play the synth and supply the modulator on Aux In. Hold the SC Comp listen control to check its detector. Spectral has an independent source selector.

### Choose an engine

Use the engine menu in **Oscillators** for A, B or C. Each header places the menu between the oscillator name and the waveform. Live In and Live Cloud show the input bus and Capture on the row below. The top-left power button bypasses the oscillator across all scenes, including its modulation and sync outputs. The preset saves this switch. Turn Level down instead to keep the oscillator as a modulator. The engine menus work independently. Dragging controls or assigning modulation keeps the editor on your selection. Oscillators and Unison remember the same selected oscillator. The three oscillators have independent controls and WAV slots.

| Engine | What it plays | What to try |
| --- | --- | --- |
| Table | Wavetable frames | Import a WAV as cycles, draw a frame or edit harmonics. |
| Basic | Sine, Triangle, Saw and Pulse from one phase | Drag the XY pad, then modulate Pulse width. The four waveform menu entries select the corners. |
| Noise | Stereo colour noise generator | Pick White, Pink, Brown or Crackle and sculpt Color tilt, Stereo width and Density. |
| Discrete Summation Formula (DSF) | Harmonic oscillator | Adjust Brightness, Ratio and Tilt below the waveform. |
| Live In | Conditioned Main or Aux input | Hold a voice open and set level, pan and drive. |
| Live Cloud | Grains from the last two seconds of input | Try **Live Granular Halo** and move Lookback while watching the grain window. |
| Sampler | Pitched stereo WAV and granular cloud | Set Start and End, choose Once or Loop, and raise Cloud to reveal granular controls. |
| Additive | Up to 32 generated partials | Change the spacing with Stretch and the balance with Odd bias and Roll off. |
| Resynthesis | Up to 24 peaks per frame from the WAV | Scrub the waveform and change Scan rate. The upper plot shows the spectrum. |

Sampler combines pitched sample playback and granular clouds in one engine: when Cloud is at zero the tall waveform shows trim handles and playback mode, and raising Cloud reveals the 12 granular controls. Ring works on every engine; Phase modulation, FM, Sync and unison stacks need a cyclic carrier. Open **Oscillators → Resonance** or click the Resonance node in **Flow** to reach its mix control.

Choose Sine, Triangle, Saw or Pulse to open **Wave mix**. Basic identifies an intermediate blend on the selector. The top edge blends sine and triangle. The bottom edge blends saw and pulse. The centre mixes all four at 25% each. The menu shortcuts put the pad at a 100% corner without changing tuning, level or pulse width. Drag a modulation source to the upper half for X or the lower half for Y. Changing scenes can move the blend. Saw and pulse have opposite polarity at the start of a cycle, so some blends suppress the fundamental.

**Symmetry** stretches one half of the waveform and compresses the other while keeping the cycle length fixed. At 50% the waveform is unchanged. Try moving it on a triangle to change the relative lengths of the rise and fall. Each oscillator has its own slider, modulation routes and scene settings. It works on Table, Basic and DSF. Pulse width remains separate.

**Tracking** controls how much oscillator pitch follows the keyboard. Hover over or drag **Tracking** or **Pitch** to preview the range on the bottom piano. The dot marks C3 transposed by the oscillator’s Pitch setting. It stays put as you play. At 100% (the default), the highlight extends one octave either side of the dot. At 50%, playing an octave raises the oscillator by six semitones.

At zero tracking the oscillator holds A4 for generated tones or native playback speed (C4) for Sampler, Live Cloud and Resynthesis. Pitch still tunes the result. Live In passes external audio through unchanged. The separate Tracking controls in the shared Filters panel continue to move cutoff.

Engine selection is fixed across all scenes. Parameters and routing depths can change continuously. Revealing a route to an inactive engine opens its controls for inspection. Select that engine in the oscillator menu to edit its settings or assets.

Try **Three engines** for a combination of granular, additive and resynthesized sound. The four individual examples are **Copper sampler**, **Granular halo**, **Sine lattice** and **Spectral copper**.

A bracket under the keyboard spans the lowest and highest sounding notes of a chord. The number in the middle counts distinct pitches, including sustained notes. The bracket follows the amp envelopes as the chord sounds and fades.

Expanded Orbit uses the full width for the 88 keys. Leave Orbit to access **Pitch**, **Mod**, **Chord size** and **Chord span** to the left of the keyboard. Drag vertically to play them. Pitch springs back to centre when released and spans two semitones in either direction. Mod holds its CC1 value until you move it or double-click to reset. Drag the **Pitch** or **Mod** label onto a parameter or scene to route it. Pitch is bipolar by default. Centre adds zero, bending down sends a negative value and bending up sends a positive value. The wheel still bends the note. Its modulation follows wheel travel independently of the bend range, tuning and glide.

### Editor shortcuts

Click an oscillator’s power icon to bypass it. Its controls turn grey and remain editable. The dots, rings and live markers still show modulation. Hover a dimmed control to see what it needs in the bottom tooltip. Unavailable controls keep their settings. You can still prepare a bypassed effect or a stage with its mix at zero. These controls retain their hover feedback.

The power icons beside **Noise**, **Osc Modulation** and **Resonance** toggle each section without changing tabs. Click the name to open its editor. Each preset stores the switches across all scenes, and Undo restores the previous state.

- **Noise** mutes the fourth filter feed and its modulation connections, including when it uses an audio input. The separate Noise oscillator engine and live input oscillators stay available.
- **Osc Modulation** bypasses Phase, FM, Ring, Sync and Fold. The oscillator sample rates stay active.
- **Resonance** passes the dry signal through in all three placements.

For a Table oscillator, click its miniature waveform to show the wavetable editor. Source, Frame editor and Transform sit below the waveform and frame strip. The frame count is beside Frame editor. Click a thumbnail to edit that frame. Hover over a thumbnail to copy, paste, duplicate or delete that frame. The track below the thumbnails controls Position and accepts modulation and automation. Choose **Osc A**, **Osc B** or **Osc C** without leaving the editor. Links from Matrix and Mod routes keep the current editor when the target is already visible.

- Click the Tableau logo to open Presets. Click again to return to the previous page. Choose **Deep** for all 95 evolving pads or **Cosmic** for the 17 space-themed ones. Press Up or Down to load the previous or next result. Under **Load parts**, choose which sections to take from a sound. The panel to the right of the list holds voicing, Glide, expression, channel takeover, tuning and MIDI assignment. The preset browser in expanded Orbit keeps the full-width keyboard.
- Click the leaf beside the **Settings** cog at the bottom right to toggle **Eco**. A filled green leaf means Eco is on. Preset loads, partial imports and Tableau undo leave the setting in place. The host saves it with the instance. Eco limits unison to four lanes, grain overlap to four and the resonator to 12 modes.
- Hold **Cmd** or **Option** on macOS, or **Ctrl** or **Alt** on Windows and Linux, and click a parameter to reset it. In depth mode this resets the selected depth to zero. Hold **Shift** while dragging or scrolling for smaller changes where available.
- Double-click a parameter to open **Inspector** on it. Select **Inspector** at the top left to show the last parameter. Hover a destination to compare its manual and sounding values. Click to pin the destination, even while Modulators is visible. Click **Pin** again to resume following the pointer. A scene number opens the inputs to that morph without cueing it. The white marker on an input shows its contribution on the newest voice or the global modulation signal. A depth supplied entirely by a scene is marked **Scene**. Solo that scene to edit the depth.
- Drag the full-width depth slider right or up to increase it, left or down to decrease it. The signed percentage replaces the source name while you drag. Use the power icon to bypass a route, **×** to remove it, **Direct** to choose a Via source and the curve icon to choose a response. **Timing** opens smoothing and quantization. Longer input lists scroll. To route from the same column, drag a modulator over the **Inspector** tab. Keep holding and drop on the parameter, a pad axis or a Via selector.
- Drag a **Drive** plot horizontally or vertically to set the amount. Use the triangle next to it to blend Soft, Clip and Fold. The bottom edge mixes Soft and Fold directly. In **Filters**, choose four cores per filter and drag the square to mix their outputs. Each corner carries its own filter state. The feedback loop belongs to the filter. Selecting a core, moving a pad or routing to an axis raises an idle Blend to 100%. A Blend with its own modulation keeps its value.
- Drop a source on either half of a pad or press Tab to edit X and Y depths separately. A new drop starts at −20% if the axis is above 80%, so it can move inward. Select **X** or **Y** in the inspector to trace each axis. The pad positions, corner choices and modulation depths are scene parameters. Both axes share one undo gesture.
- In **Effects**, click the EQ preview to expand its graph in the rack. Press Escape to return to the rack. Drag the bass and treble handles vertically. Drag the middle handle for frequency and gain, and scroll over it for Q. The graph and rack both edit the same Pleasant EQ parameters.
- Switching editors within a section leaves the tab row in place. Sliding the Inspector in or out leaves the sound controls, scenes and keyboard in place. An open menu owns pointer input and highlighting until you select a row or dismiss it.

See the [interface review and next experiments](UI-PLAN.md) for the proposed follow-up work.

## Playing Tableau

- Click the sound name or the cog to open **Presets** and **Settings** together. Click either again to return to the previous editor.
- Drag or scroll the **Pitch** knob from −24 to +24 semitones. Hold Shift to adjust cents. **Pan** sits between Level and Pitch.
- The **Modulators** tab groups four LFOs, eight envelopes, performance inputs, random sources and macros. Hover a name for its assignment count. Drag it to a control or scene, or press Tab to adjust several destinations. Drag a macro dial to perform it.
- Below the four macros, **Random** groups **Hold** and **Smooth**. Drag a name to route the generator or adjust its rate below the name. **Main**, **Aux** and **Gain red** (compressor gain reduction) follow. The arrows beside Main and Aux open their input editors.
- Click a scene name to cue it, the record dot to arm capture or **S** to solo it for editing. Hover a name to see its full text. Drag or scroll the row to adjust the blend. The percentage appears beside the name as you edit. The plus on an empty row arms that scene.
- **Modulators → Mod routes** lists existing assignments. **Matrix** shows all 31 sources across five scene morphs and 467 sound controls. It opens at Osc A. Choose **Scene morphs** to see all five slots, then **Back to sound** to restore your position and selected cell. Scroll with the wheel or drag the thumb. The group menu jumps to the first control of a section.

## Stereo performance

Stereo modulation renders independent wavetable oscillators one unison lane at a time across a full eight-frame control interval. Each side keeps its own phase, stereo modulation, filter states and sample cursor. In **Oscillators → Osc Modulation**, choose 1×, 2× (default) or 4× independently for each oscillator. Each rate stays fixed across scenes. The shared filter buses run at 2×. Filter core blends can run in blocks when both delay taps refer to earlier blocks. Shorter delays, spans around events, oscillator feedback, audio-rate modulation and captured timbres retain sample-by-sample processing where needed.

Run `python3 -B tableau/scripts/check-installed.py --stress` from the workspace root to measure the installed CLAP. It plays 16 notes with stereo LFO modulation, per-note scene routing, unison, filters and effects. It automates Morph 4 in every block and changes cues during playback. The deadline is 2.667 ms at 48 kHz and 128 frames. The report separates 32 startup calls from 288 steady-state calls. Its audio fingerprint includes every frame, including startup. Compare builds on the same machine with the same preset.

Use `--stress-files` to measure a sustained granular oscillator morphing between two captured WAVs. Each distinct audible file needs processing. Repeated references to one file share its playback state.

Use `--stress-pads` to add both four-corner filters at the center, both Blend controls at 50% and all three oscillator shaper Y axes at 50%. This more demanding case can exceed a 128-frame deadline at 16 voices. Moving a pad to an edge or vertex reduces the number of active cores.

## Try 0.23

### Edit a scene in isolation

Load **Initial sound**, play a chord and click **S** on Ripple. Solo plays the stored scene directly. Manual morphs, incoming scene routes, MIDI morph assignments and Orbit pause. The amp envelope, LFOs and other connections inside the sound keep running.

- Adjust a control or depth. **Editing 4** means changes go directly into Ripple. Undo and Redo operate one gesture at a time.
- Click another Solo button to compare scenes. Click the highlighted Solo again, press **Exit solo** or press Escape outside a drag or routing mode to return to the current host cue and morph settings. Solo is temporary and ends when the editor closes. Host automation can keep changing the underlying mix.
- Click the record dot on a destination row and then **Save** to copy the sound you are editing. Use **+** for an empty row.
- In Solo, editing WAVs, tables, LFOs, envelope curves, voice offsets or effects order changes only that scene. Engine selection, performance settings and incoming scene routes remain shared.

### Edit visually

- Point into **Pan** to place a source. The centre snaps to C and dots show stacked voices. Pull the left and right circles apart to increase **Spread** or **Width**. In **Filters**, **Stereo** spreads the first and last inputs in the selected order while leaving the middle input centered.
- Drag **Voices** in the **Oscillators** header to set the 1–16 voice stack. The sample playback icons select Once or Loop. Shift-drag vertically for fine adjustment. Drag-to-route and Tab still work on these controls.
- Drag the peak in any Env 1–4 graph to set attack. Drag the middle point across for decay and up or down for sustain. Pull the final point left to lengthen release. The rest of the graph remains a draggable modulation source.

## Try 0.22

Load **Phase bloom** and hold a chord. Env 7 loops across the chord, moving toward Ripple. Env 8 moves individual notes toward Tine. They also vary the phase modulation between oscillators. Drag either envelope directly onto a scene or hover over its tile, press Tab and adjust multiple morph depths. The oscillator overview stays in place.

### Shape an envelope

Click the arrow beside a source in **Modulators** to open its Motion editor. While it is open, click any other source name to switch editors. Drag the coloured title or the source tile to assign it.

- **Hold** selects the point where playback waits for key release. Points are numbered from 1 on the left. Add a point after Hold for a two-stage release.
- **Loop** adds a **From** selector for the first point of the repeating section. Key release leaves the loop at its current level.
- **Once** plays straight through. Duration, tempo sync and key tracking are independent for each envelope.

### Adjust a connection

In **Modulators → Mod routes**, turn on **Timing** to replace Depth and Via with Smooth and Levels. Choose a named value from either menu or right-click to reset. Switch Timing off to return to the depth controls. The settings keep working. Try five levels and 50 ms on one envelope-to-scene connection. Other destinations of that envelope stay continuous.

Up to 32 routes can use these options at once. Levels divides the source range into 2–32 discrete values. Smoothing follows the steps, with time constants from 1 ms to 1.6 seconds. Both apply before the response curve and Via. Per-note routes keep separate histories.

### Noise

Open **Oscillators → Noise** to select White, Pink or Brown noise, Main In, Aux In or Main + Aux. The input selection is shared with **Inputs**. Level and the three filter sends set the audible contribution. The modulation signal is taken before Level, so you can use Noise as a modulator with Level at zero.

The lower controls mirror the Noise connections in **Osc Modulation**. **To A** sends Noise to oscillator A. **From A** sends oscillator A to Noise. **Self** feeds Noise back into itself. When Noise receives **Phase**, it shifts the read position in a short stereo buffer. **FM** changes the read speed and **Ring** multiplies the signal. These controls also process the selected external input.

### Connect oscillators

Open **Oscillators → Osc Modulation**. Each row is a destination. Under **Phase**, **FM** and **Ring**, the four source columns are A, B, C and Noise. For example, raise **B** under **FM** in the **Osc A** row to make B modulate A’s frequency. Drag a cell horizontally or drop a modulation source on it. All 48 amounts are visible together.

- **Phase** shifts the waveform read position. Try 10–20% on a sine carrier.
- **FM** varies playback speed and can reverse it. **Ring** multiplies the carrier by each selected source.
- Drag or scroll an Osc modulation knob to see its value at the bottom right of the table. Diagonal cells feed an oscillator back into itself. The network uses one oversampled sample of delay and takes its signal before ring modulation. **Matrix mix** scales all 48 connections together. **Sync source**, **Sync** and **Fold** work independently of Matrix mix.

## Try 0.21

Open **Presets → Glass gears** and play a sustained chord. Macro 3 moves the whole chord toward Ripple while Macro 4 moves each note toward Tine according to velocity, pressure and the amp envelope. Try raising pressure while a chord rings. The Macro 3 and 4 knobs change their clock divisions.

### Write a scene modulator

1. Select Macro 3 or 4 in **Modulators** and click **Edit formula** or the current expression in the header.
2. Type `tri(4*t+d)*(.3+.7*d)`. The dotted curve is your drawing. The second curve previews the formula with the current source values. Enter applies the expression and selects Formula mode. Escape cancels. Backspace removes the last character. Applying an empty field restores the original phase modulation formula.
3. Draw on the graph to change the pulse timing and level. Switch between Hz and Sync for free or tempo-based playback.
4. Drag the macro source to a scene row or its planet in the small Orbit, or hover over the source, press Tab and drag one or more destinations. On a morph row in **Modulators → Matrix**, choose **Per note** for independent velocity and pressure response. Try `max(p,v*tri(3*t)*e1)`.

| Input | Meaning |
| --- | --- |
| `t`, `d` | Cycle phase from 0 to 1 and the drawn value at that phase |
| `x`, `y` | Outputs of Macro 1 and 2, including the macro processors |
| `v`, `p`, `s`, `w` | Velocity, pressure, slide and mod wheel |
| `bend` | Signed pitch wheel travel from −1 to +1. Use `abs(bend)` for either direction. |
| `glide` | Signed glide velocity. Use `abs(glide)` for speed in either direction or `max(0,-glide)` for downward glides only. |
| `size`, `span` | Chord size and chord span, each normalized to 0–1 |
| `gr` | Main compressor gain reduction, from 0 to 1 |
| `l1`–`l4`, `e1`–`e8` | Four LFOs and eight envelopes, with the four source ADSRs first |
| `r`, `smooth` | Sample and hold, smoothed random |

Use decimal numbers, parentheses, `+ - * / >`, `min(a,b)`, `max(a,b)`, `abs(a)`, `floor(a)`, `wrap(a)`, `tri(a)`, `sin(a)` and `cos(a)`. Trigonometric functions use cycles. For example, `.5+.5*sin(t)` makes a full unipolar sine wave. Division by zero returns zero and the final result is limited to 0–1. Expressions accept up to 64 ASCII characters. The editor compiles them on commit and preset load. **Motion** imports include the generators and macro settings.

## Try 0.20

Load a **Deep** preset, hold a chord and watch the scene indicators follow the point in Orbit. Click **Live** to return to the working sound. Drag the point towards a named planet to bring in that scene.

### Perform a scene

- The centre plays the current cue. Halfway from the centre to a planet gives that scene 50%. At the planet the scene reaches 100%. Between two neighbouring planets the point blends those scenes with the cue. Beyond the outer edge the two scenes share 100%.
- Drag a scene row to adjust its blend from the current amount. Drag the point to resume Orbit control. Shift-drag a planet or a path point to move it. Right-click a planet to exclude it from Orbit.
- Click the hand to make Orbit follow the pointer without dragging. Leaving the graph holds the blend. Open **Orbit** for the 3D view. Nearby preset names stay on one side of each star, shift vertically to avoid overlaps and fade behind Orbit. Stars brighten as the pointer approaches and light up fully when clickable. Click a nearby star to load its preset. Undo returns to the previous sound. Drag empty space or right-drag to orbit the camera, scroll to zoom and double-click empty space to reset the camera. Escape closes open controls and returns to the editor.
- Click the Orbit record dot and draw one stroke. Release to start Loop playback with X and Y centred. Up to 32 points are stored. Play/Pause holds and resumes the position. In the compact panel, open **…** for Playback, Speed, Jitter, Note offset and Reset. In Orbit, Playback and Speed sit beside the record dot. Open **…** for the remaining controls and six motion sources. Try Reverse, Bounce or Random, or choose Free for continuous speed in Hz. Reset restores planet positions and clears the path.
- Drag a source to reveal X and Y inside the Orbit graph. Drop it on either axis, a scene row or a planet in the small Orbit. In expanded Orbit, click the name to cue or drag it to blend. The planet itself handles solo and placement. Alternatively hover over the source, press Tab and drag the destination to set depth. You can also edit either kind of connection in **Modulators → Matrix**.
- Saving a scene automatically records its WAVs, wavetables, spectral transforms, LFO and envelope curves, voice offsets and rack order. Scenes without their own recording use the shared assets. Each voice crossfades sample and wavetable audio. The strongest contribution on the latest voice determines shared curves, voice offsets and rack order.

### Build the signal path

- **Filters** expands one filter at a time while keeping the other two visible as compact summary strips with inline sends and live mini curves. Drag the response graph directly to sweep Cutoff and Resonance, or drag a modulation source over the graph to reveal translucent Cutoff and Resonance depth overlays. Blend across four selectable cores in the quadrant pad (including SVF 12, Cascade 24, Notch, Bell, classic hardware models, combs, resonators and spectral warps), sweep the equilateral LP/BP/HP triangle, and switch unified Drive between **Pre** and **Post** filter. Each expanded filter header also includes its own **Cutoff spread** control and 16-voice offset bars. Fast LFO 1/2 audio-rate modulation activates automatically whenever routed to a filter control.
- **Flow** shows each oscillator’s routing. In **Oscillators → Osc Modulation**, use **Sync source** to choose which oscillator resets its phase. For shared distortion, use Waveshaper in Effects. Click an oscillator to edit it or a filter to open Filters.
- In **Effects**, select **Shaper** to draw the shared nine-point curve. A stroke counts as one undo step. Each point is a modulation target. Filters set to **Drawn** and macros set to **Curve** use these points even when the stereo insert is bypassed.

### Make a modulation source

- The individual Macro 1 and 2 editors process their inputs when switched away from Manual. For velocity-sensitive movement, choose Multiply, set X to LFO 1 and Y to Velocity, then route Macro 1 to a scene. Other operations include min, max, slew, steps, hold, compare, lag, curve, invert and bipolar conversion.
- Macro 3 and 4 can play drawn 16-segment curves as loops, one-shots, gated curves or steps. By default Formula uses a sine function controlled by the drawing and Macros 1 and 2. The macro knobs set playback speed. Select Manual to recover the original macro controls.
- Open the response menu on a connection in **Mod routes** or **Inspector** and choose **Draw curve…**. Each stroke is one undo step. Up to 32 connections can have custom 17-point responses. Use the response selector in Mod routes to return to linear.

### Add texture

- Set **Voices** (1–16), **Detune** and **Spread** directly in the **Oscillators** header (Eco caps active playback at four voices while preserving higher counts). Open **Sub & Drift** for **Sub** and **Upper** harmonic layers (Level knob, waveform morph and 0–24 semitone Shift), per-oscillator Pitch/Pan/Level spread across notes and stacked voices, and bottom **Analog drift** (**Drift**, **Rate**, **Scatter**, **Free phase**). **Amp timing** spread lives in the **Source envelopes** header and per-filter **Cutoff spread** lives in each expanded **Filters** header.
- **Resonance** excites 4–32 resonances with strikes, bowing or the voice signal across three bands (**Exciter**, **Body**, **Decay & Output**). Change the material and adjust Mallet, Stiffness, damping and pickup.
- **Presets** can load individual components. Choose oscillators, filters, motion, effects, scenes or voice shape under **Load parts**. Click the star on a preset to toggle its favourite status. Click **Edit Tags** to change tags for the selected preset, then **Done** to save. Right-click a row to select it for tagging without loading it. Tags and favourites live in `~/Music/Tableau/Presets/.tableau-index.json`.
- For MIDI control, open **Settings**, select Macro 1–4 or Morph 1–5, press **MIDI learn** and send a CC. **Clear CC** removes the assignment. For heavy patches, Eco limits unison to four voices, grain overlap to four and the body to 12 modes.

## Try 0.10

Open **Oscillators**, click the Osc A header, choose frame 1 and move Position fully left. Select **Levels** and draw several bars to the right of the fundamental. Switch to **Phase** to change their phase. The right graph previews the edited frame while drawing. Release to rebuild the table or press Escape to cancel. Each stroke is one undo step.

- The range menu selects one of eight groups of 32 harmonics. Levels use a square-root display scale. Phase runs from −180° at the bottom to +180° at the top. Silent harmonics need a level before phase edits are audible. Hover to read the harmonic number, level and phase. Peaks above unity are scaled down together.
- **Copy** and **Paste** transfer a single frame between positions or oscillators. **Tween** replaces all interior frames using the magnitudes and shortest phase paths between the first and last frames.
- Use the transform menu below Output to choose **Stretch** (spread upper harmonics), **Shift** (raise upper harmonics by seven bins while keeping the fundamental), **Smear** (blend with two neighbors on either side), **Skew** (compress toward lower bins), **Odd** (only odd harmonics) and **Comb** (harmonics 1, 5, 9 and so on).
- Turn **Spectral** to blend the transformed spectrum into playback. Drag an LFO onto Spectral or use Tab to edit the depth. Try recording a bright setting in one scene and a dry one in another. Saving a scene stores its transform, edited frames, amount and modulation depths.
- **Bake** writes the fully transformed sound into only the selected frame. Turn Spectral down to hear the baked result alone. Leaving it up applies the transform again.

## Try 0.9

Open **Oscillators → Osc Modulation**. Raise **FM → B** in the Osc A row, then change B’s tuning. B can stay silent in the mix. Try **Ring** for metallic sidebands or **Sync** for a hard reset at each B cycle. Sweep A’s pitch with Sync fully up to hear the harmonics change.

- The default Sync sources are B for A, C for B and A for C. Each uses the first lane after shaping, before ring multiplication and level, delayed by one oversampled sample. Deep FM can reverse phase. Sync blends between free and reset phases.
- **Voices** is a single 1–16 parameter per oscillator in the Oscillator header. Large stacks increase CPU use, especially with sustained chords.
- Route **LFO 1** or **LFO 2** to FM, Ring, Sync, spectral warp, phase warp or oscillator drive. Raise **Audio rate** next to **Rate** in its LFO editor to replay the same shape at 20–5120 Hz on those destinations at twice the host sample rate. The fast clock starts per note and runs independently of tempo and normal LFO playback modes. Zero restores normal timing. Scene morphs, Via and other destinations keep their normal eight-sample update interval.

## Try 0.8

Start with **Initial sound**. Drag **LFO 3** onto **Morph 4**. Open **Modulators → Mod routes** and drop **Env 5** onto **Via** in that row. Hold a chord and listen to the sweep rise and settle. In **Motion**, select Env 4 and switch it from **Sustain** to **Loop**. Now the envelope repeatedly changes how far LFO 3 can take the chord toward Ripple. Set the scene connection to **Per note** in **Modulators → Matrix** to give every key its own timing.

### Motion curves

LFO 3 and 4 and Env 5 through 8 each have up to 16 points. Drag the panel title or the source tile to route it. Click to insert, drag filled points to move them and hollow points to bend segments. Hold Shift to snap. Right-click to remove an interior point or straighten a bend. The envelopes keep at least two interior points and end at zero.

- **Retrig**, **Free** and **Once** set how each LFO starts and repeats. LFOs are bipolar. The new envelopes are unipolar.
- **Sustain** waits at Hold, initially the penultimate point. **Loop** repeats between the selected points. Vertical lines mark these boundaries. Releasing either mode starts the release at the current level. **Once** plays through without waiting for release. The amp envelope still determines voice lifetime.
- In **Hz** mode drag Rate or Duration horizontally. Duration covers the entire drawing. Click Hz to select a tempo division. Key tracking doubles the playback speed per octave above middle C. These four curves and their timing settings are preset-wide. Select **LFO 1–2 · Env 2–3** to return to the first pair of LFOs and ADSRs.

### Assignments

The list shows nonzero sound and scene assignments. **Muted** means you switched the assignment off. **Paused** means the current configuration prevents editing. You can remove an unavailable sound assignment. Exit Solo to edit incoming scene assignments. Click **All sources** to filter by the last selected source. Click another source to change the filter. Drag vertically on Depth. **On** toggles mute without losing the amount. **Remove** zeros a sound depth in Live or clears a Morph assignment.

**Via** applies one secondary source to a route. A macro at 25% gives a +60% route an effective depth of +15%. Bipolar LFOs map to 0–100% for this multiplier. A scene route uses the same Global or Per note setting for both sources. Sound routes use the voice's sources. Via scales the stored amount without changing it. It does not create recursive routes.

Drag a source onto Via or select one from its menu. Right-click for **Direct**. Via and mute settings belong to the preset. Sound route settings persist when a scene takes its depth to zero. To change the sound of only one scene, edit its depth while armed and save the slot.

## Play an expressive preset

Open **Presets** and choose **Pressure bloom**. Hold a chord and press harder on one key with a polyphonic aftertouch controller. That note moves toward Petal. Slide opens Filter 1 and scans oscillator A. For an example of a slide-controlled scene, load **Orbit lead**, overlap two keys and send CC74.

- **Voicing** defaults to **As saved**. The button shows the mode stored in the current patch. Choose **Poly** for 16 voices, **Mono** to restart the voice on each new note, or **Legato** to continue the voice across overlapping notes. A mode change stops the current voices.
- A manual selection applies immediately and stays in effect as you browse. Click **As saved** to return to the current patch’s mode without reloading it. Partial loads keep the original patch’s mode. The DAW remembers the override separately for each instance. **Save** and **Save as** write the mode you hear into the saved preset.
- **Priority** selects which held key plays in Mono and Legato. Choose Last note (default), Lowest note or Highest note. Releasing the winning key returns to the next eligible key. Pressing a lower-priority key leaves the sounding note alone.
- **Retrigger** controls each source’s amplitude envelope on overlapping notes, including a return to a held key. Follow restarts in Mono and continues in Legato. Always restarts the attack. Hold continues the current envelope. A fresh phrase starts every envelope. Choose it below the selected oscillator or on **Source envelopes**, where Feed also has a selector. Linking ADSR values leaves these choices independent. Retrigger does not reset the oscillator phase in Legato.
- **Glide** starts from the previous gated pitch. **Constant time** takes the same duration for every interval. **Constant rate** sets the time per octave, so a fifth takes 7/12 as long. The slider ranges from Off to two seconds or two seconds per octave. Its value and modulation depths can differ between scenes. Glide mode and curve, note priority, retrigger, saved voicing, MPE settings and tuning apply across the preset. **Keep patch tails** is on by default in the preset browser. Held notes, releases and effects continue with the previous patch while new notes use the new patch. Turn it off for an immediate switch.
- Choose **Linear** for even pitch travel, **Ease in** to accelerate, **Ease out** to slow down, **S curve** for a gentle start and finish, or **Steps** for four equal jumps. To modulate Glide, drag a source over the cog, then drop it on the Glide slider.
- **Glide velocity** follows the pitch movement between overlapping notes. With **Steps** it pulses at each jump. Turn up **Glide** in Settings, return to Filters, drag the **Glide** source below Macro 4 to a filter cutoff and play overlapping notes. With positive depth, the filter opens on the way up and closes on the way down. The source reads zero at rest or with Glide off. Pitch bend and tuning have no effect on it.
- Faster glides give a stronger signal. A linear octave in 250 ms gives ±50%. In **Constant time**, wider intervals give larger values. In **Constant rate**, the same speed gives the same magnitude across intervals. In the Matrix, **Gld** starts bipolar for scene morphs. **Global** follows the newest sounding voice and **Per note** follows each voice independently.
- **MPE** starts in the lower zone (master channel 1) for every factory sound. Select **MPE upper** for master channel 16 or **MPE off** for conventional MIDI. The other 15 channels are members. Match the member bend range to the controller, choosing ±2, 12, 24, 48 or 96 semitones. Members default to ±48. Master bend and sustain apply across the zone.
- **Channel takeover** is separate from zone and bend range. **Follow channel** keeps older voices listening to the member channel through release. **Hold on reuse** captures the older voices’ current member expression when another note starts on the same channel. **Hold on release** also captures it at key-up, even with sustain down. Use this if the controller resets bend, pressure or slide before its next note-on. The next note always receives current expression. Master controls and pedals remain live. The channel display tracks following and held voices.
- **Pressure** accepts channel and polyphonic aftertouch. **Slide** accepts CC74 and per-note brightness. Drag either to a sound control or a scene row. On **Modulators → Matrix**, choose **Per note** for independent expression. **Global** uses the newest sounding voice for pressure and slide.
- **Load .scl** imports a Scala scale with 1–256 increasing positive intervals. Use a decimal point for cents or a ratio such as 3/2. The last degree is the repeating interval. A4 stays at 440 Hz. **12-TET** restores standard tuning.
- The header shows the stereo output waveform beside **Output**. Drag or scroll the knob to set the gain in dB. When you select a modulation source, its button replaces the waveform and the knob sets signed output depth.
- The 88 keys span A0 through C8. The stereo output spectrum appears behind the keys, with each pitch aligned to its key. The two faint traces in Orbit show the left and right output waveforms even when the point is centred. Analysis runs in the editor. The instrument still accepts all 128 MIDI notes.

## Chord and compressor modulation

**Chord size** and **Chord span** are stacked between the wheels and the first piano key. The numbers show the distinct pitch count and the span in semitones. Drag either source to a destination or select it to edit depths. The meters show the weighted modulation signals.

**Chord size** (Sz) sums the envelope weights of distinct MIDI pitches. Eight full notes reach 100%. **Chord span** (Sp) measures the weighted distance between pitches. Four octaves reach 100%. Each gap in semitones is scaled by the smaller peak weight on the two sides of the gap.

Both sources follow held and pedal-sustained notes through attack, decay, sustain and release. Each note uses the highest routed amplitude envelope before velocity and Touch. Bypassed oscillators are excluded. Feed contributes when active. Stereo copies and repeated pitches share the strongest weight. The chord values rise with the mean of the four amp attack times and fall with the mean of their release times. The times are averaged in seconds.

**Gain reduction** (GR) follows the main compressor’s stereo gain reduction before makeup and Mix. It reaches 100% at 24 dB, matching the meter. It can feed the compressor itself. Tableau reads the previous control interval, bounds the source and destinations, and smooths rack controls over about 4 ms. Direct feedback into Power or Mix is limited to 95% of the available level so it cannot hold the compressor on or shut its own detector off. Feedback can still produce pumping. Bypassing the compressor clears the reading.

All three sources are shared across voices. They are available in sound routes, scene morphs, macro processors and formulas. The Tableau bank uses them in Glass current, Copper keys, Tidal air, Velvet choir, Felt upright and Wurli bark.

## Preset galaxies

Click the preset name for the Orbit browser. Open Settings for the full preset library. The **All galaxies** menu beside Search lists the **Tableau**, **Oberheim Classics**, **Minimoog Model D**, **JUNO-60**, **DX7**, **Prophet-5**, **Jupiter-8**, **CS-80**, **TB-303 & MS-20**, **SH-101, Arp & Buchla**, **PPG, Fairlight & CZ**, **Drawbar, String & Tape**, **Cinema & Score**, **Club & Record Icons**, **Micro & Transients**, **Tectonic & Longform**, **Modulator Lab**, **Alchemy & Strange**, and **Earth, Concrete & Foley** factory galaxies, **User presets** for loose files and one entry per user galaxy. Pick a galaxy to narrow the list without changing the sound. Search matches names, tags and galaxy names. Tag filters, favourites, partial loads and the up/down arrows work within the results.

Each of the seven classic synth galaxies contains 20 original Tableau sounds, ten expansion galaxies contain 30 sounds each, and Earth, Concrete & Foley contains 50 sounds (350 expansion presets total). Each sound has a starting scene and four variations. All factory galaxies use internal synthesis or built-in clips and work without external samples.

### Create and share a galaxy

1. Click **New galaxy**, enter a folder name such as `Night Shift` and press Enter. Tableau selects the empty galaxy.
2. Choose **Save as**, name the sound and press Enter. To copy an existing sound, load it first, select the destination galaxy and use **Save as**. **Import** also writes to the selected user galaxy. When a factory galaxy or **All galaxies** is selected, these actions use **User presets**.
3. Share the folder `~/Music/Tableau/Presets/Night Shift/` with its `.tableau` files. To install a galaxy, copy its folder directly into `~/Music/Tableau/Presets/` and click **Refresh**. Tableau scans one folder level and skips hidden folders and directory links.

Use **Save** to update a sound loaded from a user galaxy during this session. Saving a factory sound writes a user copy. A matching filename in the destination can be overwritten. Two different galaxy folders can contain the same filename. Favourites and edited tags are local to the listener and keyed by the relative name, so renaming a folder or file resets those associations.

### Oberheim Classics

These 20 Tableau interpretations use two oscillators, occasional noise, independent amp and filter contours, and small pitch and pan differences between voice cards. The main voices are dry. The sound design references were the factory lists and hard-sync example in [Oberheim’s OB-X8 guide](https://oberheim.com/wp-content/uploads/2023/09/OB-X8-Manual-V2_2.pdf) and the oscillator, filter and envelope choices in the [FMR OB-Xa Patch Book for OB-Xd](https://github.com/zamaudio/OB-Xd/blob/master/Documents/discoDSP/OB-Xd/Banks/000%20-%20FMR%20OB-Xa%20Patch%20Book.fxb). Tableau supplies the oscillators and filters. No external galaxy file is required.

| Family | Sounds |
| --- | --- |
| Brass | Xa Brass Ensemble, Concert Horns, Pulse Section, Trumpet Line |
| Strings and choir | Cello Division, High Violins, Four Pole Strings, Tape Choir |
| Bass | Slap Octave, Round Filter Bass |
| Lead | Rock Unison, Cross Sync, Silk PWM, Breath Flute |
| Keys, bells and plucks | Narrow Clav, Resonant Piano, Click Organ, Crown Celeste, Sync Harp |
| Sample and hold | Held Fifths |

Compare the CEM3320 core in **Xa Brass Ensemble** with the SEM core and envelope-controlled symmetry in **Concert Horns**. Try short chords on **Xa Brass Ensemble** and hold the next one to hear the filter settle. On **Cross Sync**, slide sweeps oscillator B while oscillator A resets it. On **Held Fifths**, the wheel speeds up the random filter changes. Macros 1–4 control brightness, stereo spread, drift and release. Scene 1 is the base sound. Scenes 2–5 soften, brighten, widen or shorten it.

### Minimoog Model D

Try the Transistor core on **Walnut Bass** and **Rubber Ladder**. On **Velvet Portamento**, overlap notes a fifth apart and then an octave apart to hear constant-rate glide. **Foot Pedals** favours the lowest held note and **Octave Flare** the highest. **Bamboo Solo** restarts Feed’s envelope on legato notes. This galaxy uses mono or legato playing, three oscillator slots, a ladder filter and separate loudness and filter contours. On **Shortwave Sweep**, Feed supplies brown noise. **Three Saw Bass** and **Fuzz Ribbon** use the Overload input shape. The reference for the signal path and playing controls was the [Minimoog Model D manual](https://api.moogmusic.com/sites/default/files/2022-11/Minimoog_Model_D_Manual.pdf).

| Family | Sounds |
| --- | --- |
| Bass | Walnut Bass, Three Saw Bass, Rubber Ladder, Foot Pedals, Fretless D, Square Pocket, Picked Octaves, Low Fifth Drive |
| Leads and horns | Velvet Portamento, Festival Solo, Ladder Whistle, Bent Horn, Double Reed, Fuzz Ribbon, Octave Flare, Bamboo Solo |
| Plucks and effects | Wire Plectrum, Ratchet Fifth, Shortwave Sweep, Voltage Steps |

The wheel adds vibrato. Pressure opens the filter and drives the mixer, while slide changes resonance and oscillator B level. Macros 1–4 control cutoff, mixer drive, resonance and glide. Follow the base scene with Mellow, Overload, Glide or Snap.

### JUNO-60

**Six Voice Strings**, **June Brass** and **Bouncing Filter** use the IR3109 core. Hold a chord on **Six Voice Strings** and switch between Dry and Chorus II. The saw and pulse share oscillator A’s waveform pad. Macro 2 raises its Unison Sub, except on **Metro Sub**, where B provides a louder independent square. Macro 3 controls J Chorus mix. On **Pulse Bell**, the envelope changes pulse width with each strike. On **Inverted Tide**, the filter closes as the contour rises. Sound design references include [Roland’s JUNO-60 specifications](https://support.roland.com/hc/en-us/articles/201955179-JUNO-60-Technical-Specifications) and [Roland’s synthesis examples](https://articles.roland.com/start-your-synthesis-journey-with-six-legendary-roland-cloud-instruments/).

| Family | Sounds |
| --- | --- |
| Pads | Six Voice Strings, Pulse Blanket, Sea Glass Choir, Slow Polaroid |
| Brass and keys | June Brass, Neon Comp, Saw Chords, Square Pavilion, Sub Octave Organ, Chorus Piano |
| Bell and plucks | Pulse Bell, Clockwork Harp, Plastic Pick, Bouncing Filter |
| Bass | Metro Sub, PWM Bass, Resin Bass |
| Leads and effects | Bright Arcade, Satin Square, Inverted Tide |

Pressure raises cutoff. Slide changes resonance and pulse width. Macros 1–4 control cutoff, sub level, chorus mix and release. The four variations are Dry, Chorus II, Bloom and Chop.

### DX7

Play **Studio Tines** at different velocities to hear the bright attack give way to the body. Try **Temple Bronze** for inharmonic ringing or **Slap Circuit** for a short metallic bass attack. Tableau uses three Basic oscillators at the sine corner for parallel, stacked and shared phase modulation. In the factory sounds an oscillator used solely for modulation has Tracking at 0%. Its tuning sets a fixed frequency relative to A4. Raise Tracking to 100% for a constant ratio to the note. The original DX7 has six operators, so these are new three-operator arrangements. The references were [Yamaha’s FM guide](https://data.yamaha.com/files/download/other_assets/1/320951/PLG100DXE.pdf#page=14) and the frequency ratios in the SynprezFM cartridges [bundled with Dexed](https://github.com/asb2m10/dexed/blob/master/assets/builtin_pgm.zip).

| Family | Sounds |
| --- | --- |
| Keys and organs | Studio Tines, Dyno Chime, Mellow Suitcase, Digital Clav, Drawbar Stack, Pipe Gallery |
| Plucks and mallets | Wire Harp, Nylon Ratios, Rosewood Mallet, Silver Vibes |
| Bells | Temple Bronze, Crystal Carillon |
| Bass | Slap Circuit, Round Operator, Wire Thumb |
| Brass and leads | Section FM, Breath Controller |
| Pads and effects | Glass Partials, Formant Voices, Alloy Swell |

Pressure and slide change different modulation paths. Slide also increases feedback. Macros 1–4 control the two modulation depths, feedback and release. Try the Soft, Hard, Shimmer and Damped variations.

### Prophet-5

Play **Five Voice Brass** with a soft attack, then try the Stab scene. For a lead, overlap notes on **Sync Flare**. Oscillator B resets A, and A’s envelope attacks again while B continues through the glide. On **Poly Mod Bell**, B is a fixed-frequency modulator. Play different octaves to hear the sidebands change against the note.

| Family | Sounds |
| --- | --- |
| Brass and pads | Five Voice Brass, Half Valve, Sawtooth Choir, Spun Silk, Distant Fifth |
| Keys and rhythm | Sunroom Comp, Varnish Clav, Hollow Reed, Clocked Fifth |
| Bass | Ten Saw Bass, Rubber Pick, Subway Pulse |
| Leads | Sync Flare, Bent Alloy, Singing Wire |
| Bells, plucks and effects | Poly Mod Bell, Hammered Brass, Chrome Harp, Sync Marimba, Fixed Beacon |

The galaxy uses SSM2040 and CEM3320 filter colours. Pressure brightens the filter and drives A. Slide changes resonance and either symmetry, sync pitch or FM depth. Macros 1–4 control cutoff, timbre, drift and release. The oscillator routing takes inspiration from the sync and Poly Mod sections of [Sequential’s Prophet-5 User’s Guide](https://sequential.com/wp-content/uploads/2021/02/Prophet-5-Users-Guide-1.3.pdf#page=45).

### Jupiter-8

Start with **Opening Fanfare** and switch to Octaves to hear the second oscillator rise. Hold a chord on **Heliotrope** and move Slide to shift oscillator symmetry. On **Sync Ribbon**, A resets B and B’s envelope restarts on overlapping notes. **Carrier Drift** uses a silent 110 Hz sine to cross-modulate A.

| Family | Sounds |
| --- | --- |
| Brass | Opening Fanfare, Rising Horns, Square Section |
| Pads and strings | Parade Strings, Paper Lanterns, Heliotrope, Fifth Avenue |
| Keys and mallets | Amber Clavi, Reed Cabinet, Struck Prism, Alloy Mallet |
| Bass | Octave Relay, Low Current, Rubber Steps |
| Leads | Sync Ribbon, Golden Solo, Square Glider, Twin Jets |
| Effects | Reverse Sundial, Carrier Drift |

Both oscillators feed a high-pass filter followed by an IR3109 or a lighter two-pole low-pass. Macros 1–4 control low-pass cutoff, high-pass cutoff, cross modulation and release. The signal path and modulation directions follow [Roland’s JUPITER-8 software synthesizer manual](https://static.roland.com/assets/media/pdf/JUPITER-8-Manual-E.pdf#page=4).

### CS-80

Hold a chord on **Brass Horizon** and press into one note to bring it forward. On **Pressure Viola**, compare the sustained bow with Pizz. Play **Ribbon Cantor** legato and use Slide to raise the second layer by up to an octave. For metallic movement, compare the falling sweep on **Falling Plates** with its Rise scene.

| Family | Sounds |
| --- | --- |
| Brass | Brass Horizon, Cup and Bell, Harbour Horns, Copper Parade |
| Strings and pads | Pressure Viola, Silver Bows, Contrabass Desk, String Lanterns, Midnight Estuary |
| Winds and leads | Alto Breath, Glass Clarion, Flute Balcony, Ribbon Cantor |
| Keys | Cathedral Reeds, Wool Piano, Quill and Wire |
| Bells and textures | Chapel Alloy, Bowed Mercury, Falling Plates, Radio Aurora |

The two layers have independent amplitude envelopes. A passes through an OTA high-pass and low-pass pair. B has its own low-pass. C adds a sine to the lower register or sweeps the ring modulation of both layers independently of key pitch. Pressure opens both low-pass filters. Macros 1–4 control brightness, layer balance, pulse width or ring frequency, and release. See [Yamaha’s CS-80 overview](https://www.yamaha.com/en/about/experience/innovation-road/collection/detail/2039/) and [ring modulator notes](https://uk.yamaha.com/en/musical-instruments/keyboards/explore/montage-portal/essentials/cs.html) for the design references.

## Tableau galaxy highlights

Click the Tableau logo and enter a name in the preset search box. The table groups each sound by its main role. Some sounds appear under more than one filter.

| Family | Presets |
| --- | --- |
| Percussion | Basement Kick, Wire Snare, Tin Hat, Railway Clave, Clay Udu, Pewter Cowbell, Circuit Tom, Seed Shaker, Steel Petals, Bottle Caps |
| Bass | Basement Dub, Palm Mute, Dockyard Twins, Lime Zest, Chain Drive, Parlour Pedals, Hard Reset, Valve Stack, Locomotive, Throat Mic, Torn Cone, Wax Cylinder |
| Lead | Lemon Twist, Pocket Rocket, Marsh Pipe, Beacon Hill, Diamond Wire, Arcade Hero, Cinder Bow, Tin Roof, Island Relay, Choir of One, Hot Ribbon, Aurora Fifth |
| Keys | Felt Circuit, Reed Basket, Parlour Pipes, Rubber Hammers, Violet Combo, Sugar Piano, School Harmonium |
| Brass | Busker Mute, Town Criers, French Velvet, Valve Punch |
| Bell | Tea Service, Cast Iron Steps, Two Glasses, Porcelain Wire |
| Seq | Hocket Box, Skip Stitch, Three Against Four, Turnstile |
| Textures and pads | Dust Loom, Salt Cathedral, Distant Freight, Linen Strings |
| FX | Tin Elevator, Weather Balloon, Relay Fault |
| Cosmic · Deep | Redshift, Binary Suns, Kuiper Dust, Eclipse Choir, Lagrange Point, Ion Tail, Vela Pulsar, Dark Matter, Rings of Saturn, Last Transmission |
| Pluck | Thumbed Cedar, Twin Courses, Porcelain Pick, Elastic Pizz, Pocket Zither, Pixel Banjo, Reef Harp, Fifth String, Marble Run, Velvet Plectrum |

- Choose **Percussion** and play middle C on **Basement Kick** for a low kick around 65 Hz. Each hit is a separate playable instrument. For the percussion in this table, scenes 2–5 soften the attack, accent it, add space or shorten the decay.
- Try overlapping notes on **Basement Dub** for legato bass. On **Hard Reset**, slide changes the pitch of the synced oscillator.
- Hold a chord on **Three Against Four**. One layer plays four pulses while the other two play three. Scene 4 swaps their rhythms and lifts the lower voice an octave.

## Brass

Choose the **Tableau** galaxy and filter by **Brass** for 34 sounds, including the 20 below. **All galaxies** has 67. Start with **Session Horn** for the flexible solo sound. The Horn series and Swiss Army Horn in Eric Bowman’s *Sounds You Know* inspired these voices. Tableau generates the wavetable from a sine wave and stores it with the preset. No Vital installation or external samples are required.

| Part | New sounds |
| --- | --- |
| Solo voices | Session Horn, Round French Horn, Solo Trumpet, Tenor Trombone, Satin Euphonium, Concert Tuba |
| Sections | Seven French Horns, Balcony Trumpets, Six Trombones, Euphonium Choir |
| Solo colours and mutes | Evening Flugelhorn, Silver Cornet, Piccolo Trumpet, Bass Trombone, Hunting Horn, Velvet Cup Trumpet, Plunger Trombone |
| One-key harmonies | Chapel Brass Trio, Tower Fanfare, Low Brass Choir |

Start on middle C. The tuba sounds two octaves lower and the trumpet one octave higher. On **Evening Flugelhorn**, **Silver Cornet**, **Bass Trombone**, **Velvet Cup Trumpet** and **Plunger Trombone**, overlap notes for a legato line. The three harmony patches play a complete voicing on each key.

- Strike harder for a quicker attack and a brighter bell. Add pressure to open the tone while holding a note. Slide (CC74) changes the bell colour. The mod wheel adds pitch movement and blends into scene 4. Return it to zero for the selected scene alone.
- Macros 1–4 control **Timbre**, **Attack**, **Low-pass** and **Pluck**. The first tightens the waveform and raises resonance. The fourth shortens the sound and adds a brief filter accent.
- On **Solo Trumpet**, compare Cup and Tongue, then hold Fall until the pitch drops away. Try the upward Doit on **Balcony Trumpets**. On **Seven French Horns**, switch to Pairs for two players, or hold Unfurl for a slow entrance.

## Plucks

Filter **All galaxies** by **Pluck** for 161 sounds. Tableau has 108, including the 80 below. The classic synth and expansion galaxies add 53 more. Scene 1 matches the starting sound. Pick any scene, then raise the mod wheel (CC1) to blend into **scene 4**. Lower the wheel to return to the selected scene.

- Hold a single note on **Parlour Strum**. Scenes 2–4 spread the strings into major, minor and suspended second chords. Scene 5 cuts the chord down to a short, damped stroke.
- Try **Orchard Mandolin** with the wheel down for a single stroke and up for tremolo. **Nylon Rosette** moves from a finger pluck to an octave harmonic. **Palm Spring Clav** brings in a wah sweep.
- On the older patches, try **Bend** on **Koto string**, **Roll** on **Marimba wood** or **Shimmer** on the DX7 galaxy’s **Wire Harp**. The classic galaxies keep their own macro assignments and wheel modulation.

On Tableau plucks, macros 1–4 open the filter, add pre-filter drive, extend decay and release, and move the layers across the stereo field. On the new sounds, velocity brings out the pick, pressure opens the filter and slide (CC74) changes the second layer’s tuning and position.

| Family | New Tableau sounds |
| --- | --- |
| Guitars and paired strings | Nylon Rosette, Spruce Top, Twelve Pegs, Porch Resonator, Baritone Maple, Hollow Archtop, Parlour Strum, Palm Ukulele, Capo Three, Lap Steel Blue |
| Lutes, mandolins and banjos | Orchard Mandolin, Walnut Lute, Oud in Dusk, Long Neck Saz, Bouzouki Steps, Skin Head Banjo, Paper Shamisen, Charango Sun, Three String Domra, Gourd and Hide |
| Harps, zithers and pizzicato | Willow Lever Harp, Concert Harp Low, Brass Wire Lyre, Cedar Kantele, Courtyard Qanun, Silk Bridges, Calabash Harp, Bass Section Pizz, Viola Pizzicato, Violin Pinch |
| Tines and mechanical plucks | Oak Thumb Piano, Chrome Tines, Rattle Mbira, Music Box Comb, Clockmaker's Toy, Bamboo Mouth Harp, Plucked Ruler, Lacquered Teeth, Porch Wind Harp, Frosted Lamella |
| Electric strings, clavs and basses | Flatwound Pocket, Plectrum Bass, Popping Strings, Fretless Pearl, Palm Spring Clav, Split Rail Clav, Baroque Circuit, Electric Dulcimer, Surf Twang, Tape Fingerstyle |
| Filter sweeps, pulse width and sync | Elastic Cascade, Short Circuit Acid, Parallel Sixths, Envelope Relay, Sync Cricket, Reset Harp, Rounded Squares, Soft Knee Keys, Octave Ratchet, Divided Pulse |
| FM and digital plucks | Cleanroom Pluck, Prism Wire, Quartz Harpsichord, Arcade String, Sideband Harp, Vector Pick, Chromatic Springs, Acrylic Lattice, Bitstream Bass, Folded Fifth |
| Rhythmic and spacious plucks | Alternating Hands, Pendulum Harp, Dotted Nylon, Ricochet Glass, Counting Stars, Estuary Strings, Lantern Echoes, Mirror Pool, Radio Pizz, Last Ferry |

## Percussion

Choose **Tableau** and filter by **Percussion** for 91 instruments. Each patch puts one instrument across the keyboard. Start at middle C, then move up or down to change the tuning. The ten percussion sounds in the highlights table keep their original scenes.

The 81 sounds below open with the main stroke in scene 1. Click the other scene names to change articulation, or move the mod wheel (CC1) to blend the current sound into **scene 4**. Return the wheel to zero to hear the selected scene on its own. Macros 1–4 soften the attack, lengthen the decay and release, add drive and spread layers B and C in stereo. Velocity, pressure and slide (CC74) also shape the hit.

- On **Copper Darbuka**, alternate Doum with Tek and Ka. Scene 5 plays a double hit. Hold **Copper Timpani** and raise the wheel for a seven-stroke roll.
- Try **Pedal Hat** with the wheel down for Closed and up for Open. Slide lengthens the decay. On **Pocket Clap**, compare Single against the wider timing of Loose and Flam.
- Hold **Motor Vibes** and compare Still, Fast and Bowed. On **Water Gong**, Dip and Lift bend in opposite directions.
- Play **Pencil Tap** at middle C. Compare the dry Desk tap with Paper and Eraser, then raise the wheel for the sharper Point. Barrel brings out the wood. The previous Pencil Tap is now **Circuit Clave**, with the same five sounds renamed Clave, Muted, High, Alloy and Roll.
- **Notched Guiro** has short, long and reverse scrapes plus a knock. Slide slows the scrape. On **Coin Drop**, hold Bounce to hear the impacts get closer together.

| Family | Presets |
| --- | --- |
| Kicks and toms | Quilt Kick, Long Throw Kick, Switch Kick, Cinder Kick, Maple Floor Tom, Concert Tom, Rotary Tom, Bubble Tom |
| Hand and frame drums | Sunset Conga, Low Tumba, Fireside Bongo, Talking Drum, Copper Darbuka, Teak Dayan, Brass Bayan, Oak Frame Drum |
| Large drums | Street Surdo, Marching Bass, Orchard Taiko, Copper Timpani |
| Snares and rims | Lacquer Snare, Piccolo Snare, Brush Snare, Parade Snare, Hex Snare, Maple Cross Stick, Chrome Rimshot, Dub Rim |
| Claps and snaps | Pocket Clap, Balcony Claps, Circuit Clap, Finger Snap |
| Hats and cymbals | Pedal Hat, Soda Hat, Acid Hat, Satin Hat, Dry Ride, Rivet Crash, Splash Cymbal, China Swell |
| Bars and discs | Concert Marimba, Boxwood Xylophone, Gourd Balafon, Bamboo Calung, Stone Chimes, Motor Vibes, Frost Glockenspiel, Suede Celesta, Paired Saron, Moon Crotales |
| Bells and tubes | Handbell Choir, Minster Bells, Harbour Buoy, Choir Tubes, Carnival Agogo |
| Gongs and resonators | Kettle Gong, Water Gong, Cloud Bowl, Concert Tam Tam, Steel Tongues |
| Wood and footwork | Maple Block, Split Bamboo, Walnut Castanets, Boot Heel, Pencil Tap |
| Shakers and scrapers | Gourd Maracas, Steel Cabasa, Brass Tambourine, Notched Guiro, Rainstick |
| Found sounds | Typewriter, Coin Drop, Pipe Wrench, Leaking Tap, Spring Latch |
| Electronic hits | Circuit Clave, Laser Zap, Pixel Pop, Static Burst, Ring Mod Knock, Radar Blip |

## Deep pads

Click the logo, clear any active filters and select **Deep**. Hold one low note for a minute with the sustain pedal. The pads have independent amp envelopes, so the upper layers can arrive several seconds after the fundamental. No host clock or live audio input is required.

- **Redshift** sweeps through four octaves of harmonics and back in a minute. **Binary Suns** moves two detuned voices across the stereo field in opposite directions.
- **Ground Loop** starts with two slightly detuned low oscillators. Listen for the organ above them as the filter opens.
- **Old negatives** blends a sustained tone with a moving spectrum from an embedded loop.
- **Weather Station** sweeps through five hand-shaped harmonic frames. Its upper sine voice picks up phase modulation as Env 5 rises.

The four LFOs run over roughly 6–20 seconds. LFO 3 takes about 15–19 seconds per cycle, and LFO 4 takes about 6–10 seconds. Orbit moves through the four variations in slots 2–5, changing the balance of the three oscillators, filter brightness and distance. Solo a scene to hear that balance by itself.

Macro 1 adds brightness and Macro 2 increases reverb. Pressure and the mod wheel open the filter. Slide spreads or moves the two lower voices. Macros 3 and 4 generate the longest sweep. Macro 3 provides a 20-second ramp. Macro 4 compares its own phase with that ramp using `0.5-0.5*cos(t-m3)`. With a 15-second cycle against 20 seconds the difference is one cycle per minute. The slowest pads reach their brightest point around 30 seconds and return around 60 seconds. Change the speed of either macro to alter the time between swells.

Factory sounds open with Link on when the active amp envelopes share a shape and common stage modulation across Live and all scenes. Different layer contours or row-specific stage modulation keep Link off. Each preset assigns the four envelopes to its sources, and each scene saves its own attack, decay, sustain and release values. In the original galaxy, Env 5 often shapes filter cutoff, FM or sync pitch.

## Expansion galaxies (300 presets)

Ten additional 30-preset factory galaxies expand Tableau across hardware models, landmark sounds, extreme short and long time domains, underutilized modulators, and experimental synthesis:

| Galaxy | Focus |
| --- | --- |
| TB-303 & MS-20 | 15 Diode-ladder acid voices with legato glide-velocity squelch and 15 dual-K35 series HPF+LPF patchbay screamers |
| SH-101, Arp & Buchla | 10 IR3109 sub-oscillator voices, 10 sync/ring/S&H voices, and 10 West Coast wavefolder + vactrol LPG voices |
| PPG, Fairlight & CZ | 12 stepped digital wavetable voices, 9 transient-attack hybrids, and 9 Casio CZ phase-distortion multi-envelope voices |
| Drawbar, String & Tape | 10 tonewheel & combo organs with rotary wheel control, 10 string machines & tape choirs, and 10 electromechanical keys |
| Cinema & Score | 30 film, sci-fi, noir, and trailer archetypes from weeping OTA brass and pipe organs to Geiger-crackle strings |
| Club & Record Icons | 30 landmark electronic, Detroit, UKG, DnB Reece, Dub Techno, synthwave, Lo-Fi, chiptune, and rave timbres |
| Micro & Transients | 30 short time-domain designs (1–250 ms): audio-rate bursts, crackle waveguides, multi-bounce envelopes, micro-grains |
| Tectonic & Longform | 30 long time-domain ecosystems (15–120 s+): prime-ratio formula clocks, asynchronous looping Env 6–8, Orbit tours, Body morphs |
| Modulator Lab | 30 dedicated showcases for Glide Velocity, Pitch Wheel, Chord Size, Chord Span, Gain Reduction, Env 6–8, MATH ops, Timing steps, Audio-Rate Filter FM, Strike, and Custom Responses |
| Alchemy & Strange | 30 experimental patches exploring Noise PM/FM/Ring, 3-filter Crossfeed webs, PreFilters/Parallel Body placements, 16-voice Filter Spread, and Cut/Res Warp cores |
| Earth, Concrete & Foley | 50 organic, full-range earthy and architectural textures inspired by close-mic foley proximity: poured concrete, cinderblocks, crushed gravel, wet slate, terracotta, kiln clay, cedar timber, twigs, felt, rope, and resonant chambers |

## Save and recover a sound

The **Presets** page has 910 factory sounds across 19 galaxies. Each starts at −6 dB Output with oscillator levels balanced per sound. Try pressure and slide (CC74) separately or together. On **Pressure bloom**, pressure brings in the Petal scene. On **Koto string**, slide moves the pickup and pressure brightens the strings. Click **Save as**, type a new name and press Enter. Escape cancels. Each `.tableau` file contains Live, five scenes, modulation, macro and morph positions, the current cue, scene biospheres, effects order, performance settings, tuning, custom wavetables and embedded WAVs.

User sounds live in `~/Music/Tableau/Presets`. Copy a shared preset there and press **Refresh**. User and factory sounds appear in the same list. Each instance also saves the active sound with the DAW project, so playback does not depend on the preset file.

**Undo** and **Redo** cover the last 32 editor changes, including loading a preset, drawing a waveform and editing a scene. A drag counts as one edit. This history lasts while the editor is open. It does not track host automation or remove files saved to disk.

## Build a sound with oscillators and a sample

1. Open **Oscillators** and raise **Level** in column C. Oscillator C starts muted so existing sounds play as before. The three oscillators each start with five frames, tuning, pan, gain and a dedicated shaper.
2. Click the Osc C header. Click, drag or scroll across the frame thumbnails, then draw on the large waveform. Release to hear the edit or press Escape to discard the stroke. The small output graph shows the blend at the current Position after spectral warp, phase warp and shaping. Drag across it to change Position. The selected thumbnail determines which frame you edit. Drag the slider below the thumbnails to change the sounding Position independently.
3. With Osc C selected, set **Voices** to two, three or four right in the oscillator header. **Detune** sets the pitch spread on either side of the center, up to 50 cents. **Spread** sets the stereo width. **Spectral** blends toward the selected transform, initially Stretch. **Phase warp** bends the playback phase within each cycle.
4. To import a table, select the WAV's cycle width before pressing **Load WAV**. Choose 256, 512, 1024 or 2048 samples per cycle. Tableau selects 5–60 frames in groups of five across the complete cycles, sums stereo to mono, and resamples each frame to 1024 points. Use **Duplicate** to insert a copy after the selected frame or **Delete** to remove it. Edited tables hold 2–60 frames. All frames remain visible in one strip. **One cycle** uses the full file as one waveform. **Factory** restores the selected oscillator’s original table.
5. For pitched playback, select **Sampler** in any oscillator column. Click its header, choose **Load WAV**, and drag the trim markers. Raise **Cloud** to reveal the granular cloud controls and blend grains to taste.
6. To use two WAVs on one oscillator, load the first WAV in Live. Click the record dot and **Save** on scene 1. Return to **Live**, load the second WAV and save it in scene 2. Recall scene 1 and turn Morph 2 to crossfade between the files.

The WAV reader accepts mono or stereo integer PCM or 32-bit float, 8–192 kHz, from two to 1,200,000 frames. Samples are embedded as stereo 16-bit PCM at the original rate. Wavetables store the drawn cycles and rebuild their band-limited versions when loaded. Replacing a recording or drawing changes the shared asset for every scene in that preset. The 28 additional source controls and their modulation depths can be captured and morphed independently in each scene.

## Split or chain the filters

Open **Filters** or click a filter in **Flow**. The left column controls the input and response. Its matching four-core mix sits on the right. In **Initial sound**, A feeds Filter 1, B feeds Filter 2 and C feeds Filter 3. The fourth lane, Feed, defaults to White noise with its level at zero and the Filter 1 send at full. In **Oscillators → Noise**, choose White, Pink or Brown for successively darker noise, or send Main In, Aux In or Main + Aux to the same path. In Initial sound, Env 4 controls Feed. Sub and Upper follow the sends of their parent oscillator.

- Drag the **A**, **B**, **C** and fourth input sends horizontally. The fourth send shows the selected noise or input name. Send one oscillator to multiple filters to split it. Turning all three sends down silences that source.
- Drag a response handle horizontally for cutoff and vertically for resonance. Drop a modulator on the plot to route it to cutoff. Drag a numeric field vertically to change its value, or drag a horizontal track along its length.
- Click the power button beside a filter to compare the sound with and without that filter. **Bypassed** passes sound straight through that stage. Its sends, position, mix settings and modulation stay in place. The switch applies across scenes and saves with the filter settings.
- **Separate** means each filter sends its sound straight to **Output mix**. To hear two filters in a row, raise **Send 1 → 2**. At 50%, half of Filter 1’s sound goes to Filter 2 and half stays in the mix. **Split** means some routing is active. At 100% on both sends, the filters are **Chained** and only the last filter feeds the mix directly. **Order** changes which filters the sends connect.
- Drag **Output mix** toward a filter to hear more of its remaining output. Reset the triangle for equal weight. The upper and lower halves accept separate X and Y modulation. **Stereo spread** moves the first filter’s input left and the last one right.
- Use **Drive** to add grit. **Pre** shapes the sound going into the filter. **Post** shapes the filtered sound.
- Raise **Return** on a filter to feed some of its sound back through it. **Damp** softens the high notes on each repeat. **Delay** spaces the repeats apart.
- Open **Shared feedback** to change the repeats across all three filters. With **Share** at zero each filter repeats its own sound. At 100% each repeats the previous filter in the chosen order, with the last feeding the first. **Drive** and **Shape** color the repeats. **Low cut** takes bass out of them. Click a filter’s return summary when the panel is closed to jump to that control.
- **Model** blends between a 12 dB/octave state-variable filter, a 24 dB/octave cascade, a notch and a bell. **Type** sweeps low-pass, band-pass and high-pass on the first two. On the notch it moves toward all-pass, and on the bell it adjusts gain. The plot shows the linear response including Mix, before nonlinear drive.
- Open a corner menu and hover a name or use the arrow keys. The bottom tooltip describes how each model changes the sound. Press Enter to choose it or Escape to cancel. Each of the four corners on F1, F2 and F3 can use a classic filter core. **SEM** and **OTA** give two-pole responses. **Transistor** uses a four-stage ladder. **IR3109** and **SSM2040** vary the feedback and saturation of a four-stage cascade. **CEM3320** uses two staggered pairs of poles. These are musical approximations. For a single core, move the pad to its corner and set Blend to 100%. Sweep Type from low-pass through band-pass to high-pass. The plot estimates their response at low signal levels.
- **Tracking** at 100% shifts cutoff by one octave for every octave played relative to middle C, including pitch bend. **Mix** blends the input with the filtered and shaped output. Drag the Drive knob at the right of each row to adjust that filter’s output shaper.
- Arm a scene, change the sends and routing, then save it. Drag an LFO onto its row to move between those signal paths. The sends, filter controls and their modulation depths are stored as scene moves.

## Build a stereo effects chain

Open **Effects** and click the power icon on a row. Bypassed rows turn grey and remain editable. Rate, Depth, Feedback and Mix each have a consistent track shape across the rack. The rack processes the stereo mix from top to bottom, after the voices. Drag the name or grip to move an effect. Release outside the rack or press Escape to cancel the drag. The preset stores the order. Saving a scene also stores its insert order. A short fade through the dry signal protects live reordering, and the buffers move with each effect.

- **J Chorus** is a separate stereo insert. Try Mode I for a slow sweep or II for faster motion. I+II uses a short, fast sweep shared across the channels. Rate and Depth trim the mode settings, Width controls the wet stereo spread, and Noise adds signal-dependent hiss. Noise defaults to zero. The delays follow [JUNO-60 chorus measurements](https://github.com/pendragon-andyh/Juno60/blob/master/Chorus/README.md). The bandwidth and saturation are approximations.
- **Chorus** uses two moving taps per side. Rate, Depth, Tap delay and Stereo set the speed, excursion, center time and stereo phase offset.
- **Phaser** sweeps six all-pass stages around Center. Turn up Resonance for sharper peaks.
- **Flanger** uses shorter delay times. Regen ranges from negative to positive for different comb responses.
- **Delay** spans 10 ms to two seconds. Time changes bend the pitch of the repeats. Low cut and High cut filter the echoes. Full Ping-pong sends the summed input to the left first and alternates subsequent repeats.
- **Reverb** uses eight damped, interconnected delays. Size changes their lengths. Decay is the nominal time for a 60 dB drop. Pre-delay separates the first reflections from the dry sound.
- **EQ** has shelves at 140 Hz and 5.7 kHz and a peak with adjustable frequency, gain and Q. The graph shows the response at the current Mix setting. Click the EQ preview in the rack to expand it.
- **Compressor** uses the louder channel to control both sides. The red line shows gain reduction. Makeup adds gain after compression.

- **SC Comp** uses Aux In, Main In, the rack signal or both external inputs as its detector. Hold Listen to monitor the filtered key.
- **Vocoder** uses the modulator spectrum to shape the carrier. Expand the insert to meter both signals. Synth includes preceding effects and the direct Main send.
- **Waveshaper** processes the stereo signal at its position in the rack, including any direct Main send. Click the Waveshaper row preview. Choose Linear, Soft clip, Hard clip, Fold or Rectify, or draw a curve. The horizontal axis is input level and the vertical axis is the curve response. Pre gain, Bias and Asymmetry change the input. Crush reduces resolution. The insert subtracts the response to silence before applying Output and Mix. Press Escape to return to the rack.
- **Spectral** applies Carve, Imprint or Cross using a separate choice of Main In or Aux In.

Drag a slider horizontally to change its value. While you drag a row, its neighbors slide into place and the signal path above the rack previews the new order. Drag a source over a slider or power icon and scroll to set the modulation depth before dropping it. After the drop, drag vertically to edit the depth. Power scales Mix continuously during morphs, leaving the chosen Mix setting intact. At zero power or zero mix the effect clears its history. The rack starts bypassed on Initial sound.

Try arming the fourth scene, enabling Delay and Reverb, then saving the scene. Recall scene 1 and drag Env 3 onto Morph 4. The rack is shared by the whole chord. The newest sounding voice drives it, including per-note scene moves. After the last voice ends the shared sources take over. Keep the effects enabled in the underlying sound if you want their tails to continue after a per-note morph releases.

## Try the Motion editor

Hold a chord on **scene 1**, drag **LFO 1** from the left column onto **Morph 4** and release. Click the selected source again to leave routing mode. Click the arrow beside **LFO 1** and switch **Classic** to **Custom** and pull the high point toward the start of the graph. Open **Hz** and choose **1 bar**. You should hear a quick sweep into Ripple and a slower return.

For independent movement on each note, drag **Env 2** onto **Morph 3**, open **Modulators → Matrix**, select the Env 2 cell on the Tine row and switch **Global** to **Per note**. Deselect the source before editing the envelope. Try a long attack on Env 2 and a short one on the amp envelope. Each note starts promptly, then slowly takes on the sound of Tine.

### Edit the two LFOs

- **Classic** uses the Shape slider to blend between sine, triangle, saw and pulse. **Custom** uses your drawing. Toggle between them without losing the drawing.
- Click the graph to add a point, up to 16 including endpoints. Drag a solid point to move it. Shift snaps to sixteenths of a cycle and eighths of the bipolar range. The endpoints stay at the start and end of the cycle. Right-click an interior point to remove it.
- Drag a hollow handle to bend a segment. Right-click it to straighten the segment. **Reset** restores the drawing and playback options for that LFO.
- **Hz** uses the Rate slider. Choose a host tempo division from 1/32 to four bars, with a 120 BPM fallback. A bar here is four quarter notes. Dimmed Rate and Shape settings become active again in Hz and Classic modes respectively.
- **Retrig** restarts on a note or chord. **Free** starts new voices from the running phase. **Once** holds the end value after one pass. **Key** scales the rate by pitch relative to middle C. The **R** menu selects the right channel’s phase offset from 0° to 180° in 45° steps, including modulation routed to scenes.

### Additional sources

**Env 1–4** default to Osc A, Osc B, Osc C and Feed (noise or the selected audio input), respectively. Open **Source envelopes** with the chevron. Toggle **A**, **B**, **C** and **Feed** independently on each row. The Modulators sidebar shows the source name for a single destination and the envelope number for multiple destinations or none. With all four buttons off, the envelope remains available for modulation. Assignments apply across the preset. Loading Motion also restores these assignments.

Each row defaults to **Add**. For each destination, Tableau sums the Add envelopes, multiplies the sum by each **Multiply** envelope and caps the result at full level before velocity scaling. If every row on that destination uses Multiply, Tableau uses their product alone. A source with no assigned envelope plays at a steady level while held by a key or sustain pedal, with a 1 ms fade at each edge.

Try **Twin Courses** or **Orchard Mandolin**. Env 2 starts the second string and Env 4 adds a second attack to Osc B. On **Plectrum Bass**, Env 4 multiplies Osc C to shorten the pick noise while the bass note rings. Compare **Lacquer Snare**, where Env 4 adds a burst of snare wires, with **Chrome Rimshot**, where it shortens the contact. These sounds leave Feed silent.

Drag a name or its read-only envelope preview in Modulators to use it as a source. Open the chevron to edit the four envelopes and their stage modulation. Turn on the chain in that editor to copy the shape of Env 1 to the other rows and edit them together. Turn it off to keep their current shapes and resume independent editing. Destinations, Add/Multiply settings and modulation depths stay independent. The voice lasts through the longest release. **Env 5–8** are freely drawable and start unassigned in Initial sound.

**Hold** jumps between random values. **Smooth** glides between them. Drag either label to assign it and the slider below it to set the rate. **Macro 1–4** are host-automatable unipolar controls. Drag a macro name in the left column to connect it, then turn the knob below the name to change its value. A macro has the same value for every voice.

The extra envelope settings, random rates and all sound routing depths are captured in scenes. Custom drawings, LFO playback options, macro positions, route response curves and connections driving scene blends belong to the preset and survive cue changes.

## Make a variation

1. Play MIDI or hold a key on the on-screen keyboard. Start with **Live** and dial in a sound.
2. Click the record dot on any row, then **Save** to store the current sound. Factory presets start with the original sound in scene 1 and their four variations in scenes 2–5. You can replace or clear any of the five.
3. Click **Live**, arm scene 3, turn up Pre-filter Drive, lower Cutoff and press **Save**. Use **+** to arm an empty row.
4. To make a variation, recall scene 3, arm scene 4, change Release and save. Scene 3 stays intact.
5. Click the third scene’s name and drag the fourth scene’s row upwards. At full depth you hear the fourth scene. Adjust **Jump Speed** to set the time for a direct recall, from immediate to four seconds.

Each scene stores an independent set of control positions and sound route depths. Saving a blend captures the knob settings and the current Orbit position. It excludes instantaneous note and LFO modulation. Jump Speed, performance routes, Orbit playback and manual Morph lanes stay independent of scene recall.

While armed, click another scene to use its sound before saving. **Cancel** leaves the current sound in place. To erase a scene, arm it, click **Clear**, then **Confirm**. Double-click a saved name to rename it and press Enter.

## Modulate a scene

1. Start on **Initial sound** and click scene 1. Hold a chord and drag **LFO 1** over the **Ripple** row or its planet in the small Orbit. Listen while hovering. Release to connect or move away and release to cancel. Escape also cancels.
2. At a manual setting of zero, the connection sweeps from scene 1 to Ripple and back. The lines below the scene name show its blend and modulation range.
3. While the source is selected, drag the row vertically to edit signed depth. Click the source again to edit the manual position. Right-click the destination with the source selected to remove the connection.
4. Open **Modulators → Matrix** and jump to **Scene morphs** if the morph rows are above the visible area. Select a cell to change its scope, polarity or bypass. Try **Env 1** on **Morph 3**, then select **Per note** and play a broken chord. Each note moves toward Tine as it attacks and falls back as it releases.

All 31 sources can drive any of the five saved slots. The five morph rows contain 155 possible connections. Each connection has a signed depth and three switches saved with the plugin preset. Cue changes and armed copies leave them in place. Clearing a slot removes its connections.

- **Global** starts retriggered LFOs and envelopes with the first note of a chord. The envelopes release after the last note, including notes held by sustain. Global velocity follows the latest strike. Global Mod follows the latest CC1. Global Pitch follows the on-screen wheel and the master channel bend.
- **Per note** follows each voice's own phase, envelope and velocity. Mod and Pitch follow that note’s MIDI channel. In MPE, Pitch combines master and member bend.
- **Unipolar** starts at the manual or automated scene position. Dropping a new source targets 100% from the lower half of the range or 0% from above halfway. **Bipolar** moves to both sides of the starting position. For a full symmetric sweep, use a 50% scene position and 50% bipolar depth.
- **Bypass** keeps the depth and options. Dropping the same source again reactivates the connection. **Remove** clears its settings.

The engine adds the modulation offsets to each Morph position, limits each result to 0–100%, then applies the same proportional blend as manual morphing. Every eight host samples it blends the controls and routing depths before applying voice modulation. Changes to glide velocity, LFO speed and envelope timing feed the next update. Voice smoothing keeps changes continuous.

## Route a source

- **Drag to audition.** Drag a source onto a sound control or a saved scene. Scroll while hovering to audition a signed depth. Hold Shift for finer steps. Release to connect. Move away or press Escape to cancel. A new sound route starts at +20%. After a drop the source stays selected for fine adjustment.
- **Tab to edit several depths.** Hover over a source and press Tab, or click its label outside Motion. Drag destination knobs vertically to set positive or negative depths. Try Env 2 on Cutoff, Position and Morph 2 in one pass. Click a different source to switch. The center of each dial is zero depth. Its outer arc shows the modulation range around the manual setting.
- **Return to the sound.** Press Tab again, click the active source or use its header button. With the pointer over a regular knob, Tab resumes the last source, initially LFO 1. Tab works when the host passes it to the editor. It ignores active drags and text entry.

Hold Shift for smaller moves. Right-click a destination in depth mode to remove its route. Depth edits on sound controls are stored in scenes. Mod routes to scenes stay with the preset.

**Modulators → Matrix** contains 15,221 sound connections and 155 morph connections. The source columns stay aligned as you scroll between them. Drag a cell vertically to edit it. LFOs, Pitch wheel and Glide velocity are bipolar on sound routes. The other sources are unipolar. The graphs and white markers follow the newest voice or the shared source for global modulation.

The footer follows the selected connection. Open **Linear** to select Ease in, Ease out, S curve, Steps or **Draw curve…**. On bipolar connections the response preserves the sign and the center point.

**Oscillators** stacks A, B and C on the left. Select a header or miniature waveform to edit its engine on the right. Drag the frame strip to select a frame and the Position slider to scan the wavetable. **Flow** connects the oscillators, filters and amp. In **Filters**, drag a response plot horizontally for frequency and vertically for resonance. Double-click a control to inspect it.

The seven voice shaping stages sit in the oscillator rows, the pre-filter mix and the three filter rows. Waveshaper is a stereo insert in Effects. The mix shaper processes each direct send bus before the filters. Zero drive bypasses that stage. The triangle blends soft saturation, hard clipping and folding. The voice path runs at twice the host rate and reports 12 samples of latency.

## Perform and automate

- Clicking a scene name cues that sound, centres Orbit and resets the five manual blends. Editing a recalled sound or manual blend copies it to Live before the first change.
- Automate **Cue** to select Live (0) or scenes 1 through 5 (1–5). Host cue automation leaves the independent Morph lanes and Orbit position in place. Empty slots have no morph weight.
- The current cue contributes the unused weight. When the total exceeds 100%, the active scene weights scale proportionally. Two full knobs give an equal blend.
- Automate individual sound controls and route depths on Live. With MPE off, pitch bend spans two semitones each way. CC1 drives the wheel source and CC64 controls sustain.

## Design limits

Tableau stores repeated WAV references once. Portable presets have a 128 MiB limit including scene snapshots.

The routing diagram offers defined paths. Filter models are original approximations. Macro processing reuses the four macro outlets. Formulas support arithmetic and functions with no loops or user scripts. WAV analysis tracks peak magnitudes and frequencies across up to 256 windows, without phase-locked reconstruction.

## Build and verify

For preset review, debug builds and local builds installed with `TABLEAU_PRESET_REVIEW=1 tableau/scripts/install.sh` show a red **!** left of each favourite star in both preset lists. Click it to flag a damaged preset without loading it. Click again to remove the flag. The first flag creates `~/Music/Tableau/Presets/Damaged presets.json`, grouped by galaxy. Standard release builds omit this control.

Run from the workspace root on macOS.

```sh
cargo check -p tableau
cargo test -p tableau oscillator_engine_ --quiet
tableau/scripts/install.sh
python3 -B tableau/scripts/check-installed.py --engines
python3 -B tableau/scripts/check-installed.py --demo target/tableau/Tableau.wav
cargo test -p tableau --quiet ui::tests::render_editor -- --ignored --exact
```

Orbit glass combines a figure-eight scene gesture with ladder and vowel filtering, granular playback, a glass resonator and velocity-scaled LFO modulation of the body mix. It uses four lanes on A, fast LFO 2 modulation of A’s FM depth and a scene-dependent sync blend on B. The demo layers the 32-harmonic Opal wavetable and scene-controlled Smear on oscillator C with a short synthesized strike loaded into the sample player. The first eight seconds use a custom, tempo-synced global LFO to morph Live toward Ripple, moving from a parallel split to a serial chain. The second pass uses Env 2 on each note to morph Strike toward Tine. Looping Env 5 scales the first sweep. LFO 4 scales Env 2 on the second pass. Pressure morphs toward Air via Env 6 and Slide changes resonance via LFO 3. Both passes use a reordered effects chain with 375 ms echoes, chorus, phaser, flanger, EQ, reverb and compression. The last four seconds let the sound decay.

To render just a few views without exporting presets or a video, run the following on macOS.

```sh
TABLEAU_PREVIEW_PAGES=Effects,EQ,Routes,SceneRoutes cargo test -p tableau --quiet ui::tests::render_editor -- --ignored --exact
```

The full render command needs macOS OpenGL and ffmpeg. It renders the editor pages and a 30 fps video in `target/tableau`. The editor test exports and reloads the opening sound as `target/tableau/Orbit glass.tableau` and exports `Glass gears.tableau` and `Phase bloom.tableau` to the same folder. The video test compares the stereo engine output to the installed CLAP recording before encoding.
