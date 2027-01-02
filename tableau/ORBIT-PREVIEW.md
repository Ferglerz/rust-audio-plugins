# Orbit preview

## Live plug-in

Run `tableau/scripts/preview-orbit.sh live` from the workspace root on macOS. This drives the actual editor’s input handling and waits for the camera and generated textures. It writes [Solar](../target/tableau/orbit-live/orbit.png), [Solo](../target/tableau/orbit-live/solo.png), [Biospheres](../target/tableau/orbit-live/biospheres.png), [Dune](../target/tableau/orbit-live/dune.png), [Motion](../target/tableau/orbit-live/motion.png), [Browser](../target/tableau/orbit-live/browser.png), [Galaxy](../target/tableau/orbit-live/galaxy.png) and [Compact](../target/tableau/orbit-live/compact.png) to a separate folder. The test checks the five body, cue and blend targets, all six biospheres, direct solo switching and exit.

## Interactive design study

The HTML comparison below retains the experimental controls for design review. The plug-in exposes only **Biosphere** in solo. Auto, the sound profile and the designer controls are study features. Jump Speed stays with the DAW project. See [planet generation and preset storage](PLANET-PATCHES.md).

[Open the comparison](../target/tableau/orbit-preview/index.html) · [Planet designer](../target/tableau/orbit-preview/index.html#design-dark) · [Solo Air](../target/tableau/orbit-preview/solo-air-dark.png) · [Solo Ripple](../target/tableau/orbit-preview/solo-ripple-light.png) · [Orbit](../target/tableau/orbit-preview/orbit-dark.png) · [Halo](../target/tableau/orbit-preview/halo-dark.png) · [Galaxy](../target/tableau/orbit-preview/galaxy-dark.png)

The five planets are the scene controls. Click a planet to solo it, click its name to cue it and drag the name to adjust the blend. The comparison viewer retains the earlier arc studies. The performance view has no scene drawer. Scene capture, overwrite and clearing belong on the sound editing pages. The red dot beside Play records an Orbit path.

The viewer uses Tableau’s native 1436 × 764 renders. A fixed chord, figure-eight path and sky time make comparisons repeatable. The solo previews use the instrument’s scene isolation so the meters, keyboard spectrum and scene state reflect each sound. The local viewer plays rendered camera moves and stills without sending audio or changing the installed plugin.

## Try a performance

1. In **Orbit**, click the turquoise **planet** beside Air. The camera turns toward Air, lowers from about 34° to 14° above the plane and moves closer. Gold marks track the selected body during the turn. The scene name and **SOLO** appear in the foreground. The other four planets remain selectable in the distance.
2. Click a background planet to switch directly to its close-up. Click the foreground planet again, choose **Exit solo** or press **Escape** to restore the previous view. Keys **1–5** select Keys, Air, Tine, Ripple and Strike. The camera animates into solo from Orbit and Halo and reverses on exit. The viewer skips the movement when reduced motion is enabled.
3. Click the **Air** name. Cueing stops the path and centres the listener. Click **Live** to return to the starting view. Click the **arc** beside Air for the current blend amount during playback. The viewer demonstrates cue and morph with Air and solo with all five scenes.
4. Switch between **Orbit** and **Halo** with the arrow keys. Check whether the target for solo is distinct from the blend control, especially where the path approaches Air and Tine. Orbit places each arc beside its scene name. Halo wraps it around the planet.
5. Click the **ellipsis** above the keys for Motion, including path settings and six modulation sources. Click the **record dot** beside the central ring to inspect path recording. Try the **preset name**, **All galaxies**, **Solar** and the **corners** at the top right. Clicking the corners again restores the previous view.
6. Hold **C** to compare with the current editor. The Current tab retains its original wording and panels for comparison. Press **L** for the other theme and **F** for native size.

## Design a planet

1. Solo a planet and click **Palette**, or open **Design** directly. **Current patch** shows the five scenes in Initial sound. The number keys **1–5** switch between scenes while designing.
2. Switch between **Dune** and **Glacier**. Compare the same ridges under dunes and ice. The seed, terrain heights and weather stay fixed. **Auto** restores the family suggested by the sound. The scene name and blend arc keep their original identifying colours.
3. Use **Done** or **Escape** to go back. A choice follows the scene through Solo and the wide view. The viewer keeps choices for this browsing session. It never writes into presets.
4. Select **Factory examples** to compare one scene each from Sand harp, Frost canopy, Tidal air, Granular halo and Bit crush storm. Compare the fine grain and slow clouds of Grain with the turbulent air over Thunder. Pause the atmosphere beside **Sound profile** to inspect the surface. Reduced motion starts it paused. These examples have independent colour choices.

The profile estimates six traits from the stored patch settings and scene timbre. The preview uses 120 BPM and middle C for clocked sources. This gives each sound a stable identity across performances. The percentages describe the mapping, with no audio analysis or playback in the viewer.

| Input | Visual effect |
| --- | --- |
| Ordered sound values and modulation depths, quantised to 12 bits | Seeded continents, orientation and storms. Names, slots, palette and Orbit controls have no influence on the seed. |
| Routed modulation, drift and moving effects | Absolute depth contributes more at higher rates. Both modulation directions add together. The response tapers off as the atmosphere fills with fast currents. |
| Grains, noise, drive, effects, resonance and modulation density | Surface texture, terrain relief and the likelihood of rings. |
| Envelopes, delay, reverb and halo | Moisture influences coastlines and cloud cover. |
| Oscillator balance, filters, drive and colour effects | Brightness and warmth shape lighting, polar ice and the automatic palette. |

In the comparison, planets up to 48 pixels across use three layers of terrain noise and omit fine dust and surface shading from slopes. Larger planets use seven layers and a 384-pixel texture. Only the focused planet in Solo or Design plays the extra layer of moving clouds. The wide view and camera transitions use still weather. The same seed and large terrain features appear at both scales.

The [factory audit and storage guide](PLANET-PATCHES.md) lists the production texture sizes and the saved biosphere counts.

## Short render loop

Run from the workspace root on macOS with Cargo, OpenGL and ffmpeg. The first command builds the complete comparison. The others replace only selected images. Keep the viewer open and press **R** after a render.

```sh
tableau/scripts/preview-orbit.sh
tableau/scripts/preview-orbit.sh design
tableau/scripts/preview-orbit.sh catalog
tableau/scripts/preview-orbit.sh orbit,halo dark
tableau/scripts/preview-orbit.sh solo-air dark
TABLEAU_ORBIT_RADIUS=14 TABLEAU_ORBIT_STARS=0 tableau/scripts/preview-orbit.sh orbit dark
tableau/scripts/preview-orbit.sh orbit dark
```

The first argument accepts `all` or a comma-separated list of lowercase tab names. Use `solo` for all five close-ups or `solo-keys`, `solo-air`, `solo-tine`, `solo-ripple` or `solo-strike` for one. The second argument accepts `dark`, `light` or `both`. The arc radius accepts 8–14 logical pixels and defaults to 11. The nearby preset label limit accepts 0–6 per side and defaults to 2. Both settings are read at render time. Rerunning with the defaults restores the original design.

The wrapper selects `TABLEAU_PREVIEW_PAGES=OrbitStudy` in the existing `ui::tests::render_editor` test. It places the PNG stills, JPEG transition frames, projected planet hit targets, texture sheets and local HTML viewer in `target/tableau/orbit-preview/`. The viewer combines the native renders with interactive palette controls. Use `design` to regenerate both texture sizes and the cloud animation. Use `all` after changing the generator to refresh the camera frames and stills too. The separate `catalog` command writes the [factory inventory](../target/tableau/orbit-preview/planet-catalog.csv) without opening a graphics context. No plugin installation or DAW session is needed.

## Interaction checks

The sparse navigation and focused labels draw on the [No Man’s Sky galaxy map](https://www.nomanssky.com/media/legacy/uploads/2019/08/beyond-galaxy-map-1.jpg). [EVE’s radial controls](https://www.eveonline.com/news/view/new-radial-menu) informed the consistent relationship between each target and its actions. The [Overwatch HUD](https://bnetcmsus-a.akamaihd.net/cms/content_entry_media/c3/C32K1WG0RRO31532396522596.pdf#page=13) inspired the central progress ring.

| Area | Behaviour | What to check in the editor |
| --- | --- | --- |
| Planet | Click to toggle solo. Selecting a different planet changes the isolated scene. Return to the prior camera, cue and blend on exit. | Preserve the underlying mix and clock. Select planets before checking whether solo has disabled the blend pad. Let Escape exit solo before collapsing Orbit. |
| Scene name | Click the name to cue. Drag or scroll the name to blend. Shift-drag a planet to reposition it and right-click to exclude it. | Resolve clicks on release. Repositioning, dragging across the sky and recording a path through a planet must never toggle solo. |
| Transport | Combine play and pause with phase. Give path recording its own target. Leave mode, rate and locks independently adjustable. Hide these controls during solo. | Follow the engine through pause, Free and synchronized playback. Distinguish a recorded path from a scene change. |
| Motion | Open path settings and source handles from the ellipsis. Keep scene management on sound editing pages. | Preserve signed modulation depth, source dragging and undo grouping. Verify that the selected solo scene carries through to the editing pages. |
| Navigation | Open the preset name for browsing. Enter a galaxy to explore presets or drag it to the piano to audition by brightness. | Preserve partial-load status and search position. Clear sky hides floating controls. Toggling it again shows the transport. |

The viewer calculates planet hit areas from the same camera projections used for rendering. The live editor shares the projected planet and label positions with pointer handling. Test both themes with long names, empty slots, overlapping or repositioned planets, camera extremes and active path recording.
