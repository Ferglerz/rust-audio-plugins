# Scene planets in Tableau

In **Orbit → Solar**, click a planet and open **Biosphere**. The six choices change the scene’s colours. The plug-in derives its geography, rings and atmosphere from the saved sound. A new capture picks a family automatically. Recording over an occupied scene keeps its family. Changing it is undoable and has no effect on audio, cue, morph weights or the Orbit path.

## What travels with a sound

| Data | Where it lives |
| --- | --- |
| Biosphere | The scene’s `biosphere` field in the project and in `.tableau` files. Allowed values are `dune`, `glacier`, `lagoon`, `canopy`, `caldera` and `aurora`. A scene without a choice uses the sound estimate. Saving a preset fills every occupied slot. |
| Terrain seed and visual traits | Derived on demand. No extra automation or image data is stored. |
| Jump Speed | The existing host parameter `t47_fade`. Projects retain the value. Full loads, partial imports and preset undo leave it alone. |
| Latch and playback locks | Per-instance preferences. Playback includes the path and planet positions. |

A partial **Scenes** import brings the biospheres with it. Other sections leave them alone. Factory sounds get explicit assignments when Tableau builds each program. Saving one writes a user copy through the normal preset browser. Opening the editor never rewrites the user’s collection.

The current preset schema rejects unknown fields, including the old top-level `fade` field. Older control dimensions and invalid biosphere identifiers are also rejected. Project parameter IDs stay unchanged.

## Mapping a sound

Start with the stored scene patch. If the scene has a timbre snapshot, apply it to a copy of the shared design. Hash the ordered sound knob values and modulation depths at 12-bit precision. Scene names, slot numbers, colour choices, Orbit controls, playback position, current notes and host tempo stay out of the seed.

| Musical characteristic | What it influences |
| --- | --- |
| Routed LFOs, moving envelopes, random modulation, drift and wet effect sweeps | Faster rates increase atmospheric activity. Opposite depths add by magnitude. Muted routes and unused clocks contribute nothing. The response saturates smoothly. |
| Noise, grains, drive, modulation density, resonance and spectral effects | Surface texture, relief and the probability of rings |
| Envelope shape, delay, reverb and halo | Moisture, coastlines and cloud cover |
| Oscillator balance, filter sends and cutoff, drive and EQ | Brightness and warmth |

Synced clocks use 120 BPM and middle C as a stable reference. The overview uses 48-pixel surfaces. Solo requests a 320-pixel surface and a 16-frame weather loop for the foreground planet. A worker renders one job at a time. The editor checks the sound and palette again before uploading results and reuses weather across recolours.

## Factory audit

Run `tableau/scripts/preview-orbit.sh catalog` from the workspace root on macOS to regenerate the [scene inventory](../target/tableau/orbit-preview/planet-catalog.csv). It records both the estimated family and the saved assignment. All 4,550 scenes in 910 sounds across 19 galaxies have distinct seeds and six traits in range.

| Biosphere | Typical sound | Scenes |
| --- | --- | ---: |
| Dune | Dry, warm, short | 519 |
| Glacier | Bright, cool, glassy | 575 |
| Lagoon | Spacious, wet, sustained | 1,312 |
| Canopy | Balanced, organic | 674 |
| Caldera | Warm, fast, volatile | 535 |
| Aurora | Layered, grainy, animated | 935 |

The factory builder uses musical intent for themed presets. For example, **Sand harp** stays in Dune. **Frost canopy** uses Glacier until the Thaw scene moves into Lagoon. In total 158 scenes in 41 presets differ from the automatic estimate. The remaining 4,392 follow the sound estimate. These choices use the stored controls and factory descriptions. The audit checks data and coverage, with no listening pass.
