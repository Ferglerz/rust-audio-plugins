# Evidence for the six Stage 73 instruments

Each position represents one build from its period. Production changes overlapped. A serviced piano can have replacement tines, tips, electronics and pickup adjustments. The notes below identify which parts determine the rendered sound and where an estimate enters the model.

## From the drawings to the sound

| Mode and representative build | Physical evidence | What the renderer does |
| --- | --- | --- |
| **Sparkletop · circa 1967 mono Suitcase** | Felt hammers, early tines, the original 73-pickup bus and the Jordan mono preamp. The contemporary circuit distinguishes this instrument from the later stereo Suitcase. [Original harp, fig. 10-3](https://www.fenderrhodes.com/service-manuals/1979/ch10.html) · [Jordan schematic, fig. 11-17](https://www.fenderrhodes.com/org/manual/fig11-17.jpg) · [Instrument and harp recordings](https://www.fenderrhodes.com/html/models/silvertop.html) | Softer strikes have a longer contact pulse. The original pickup grouping drives the active bass, treble, loudness and mono tremolo network. Output is taken at the preamp wiper under the cabinet input load. |
| **Early Mark I · 1972 Stage** | Rhodes introduced neoprene tips in early 1971, after introducing the molded shank and wooden hammer head. A photographed 1972 piano has square tips. A repairer's circuit trace shows the early grounded 10 kΩ tone pot and 1 µF shunt. [Factory action, figs. 8-3 and 8-4](https://www.fenderrhodes.com/service-manuals/1979/ch8.html) · [1972 tip photograph](https://www.vintagevibe.com/blogs/news/the-definitive-guide-to-vintage-vibe-hammer-tips) · [Morrin's two Stage circuits](https://sites.google.com/site/davidmorrinoldsite/home/trouble/trouble-keyboards/rhodes) | Models ⅜-inch square tips and treble cut. Fully clockwise still leaves the tone-pot load across the harp. The revised pickup wiring and 10 kΩ volume feed the jack. |
| **Mid Mark I · 1974–75 Stage, hybrid action build** | A dated 1974 specimen has the wood-head, molded-shank hammer, as does the Early reference period. All-plastic hammers appear at the later end of the transition. Morrin measured a 1974-dated bass-cut panel with an unusual volume pot. The 10 kΩ volume variant is the one modeled here. [1974 instrument](https://vintagerockkeyboards.com/2015/08/04/fender-rhodes-stage-piano/) · [1975 restoration](https://chicagoelectricpiano.com/blogs/news/sale-1975-rhodes-mark-stage-73) · [Panel trace and pot variants](https://sites.google.com/site/davidmorrinoldsite/home/trouble/trouble-keyboards/rhodes) | Shares the early square-tip excitation and switches to the later bass-cut panel. |
| **Late Mark I · 1976–79 Stage** | The factory manual gives hammer numbers, tip heights and hardness zones, pickup bus grouping and voicing adjustments. The Stage drawing specifies both pots and the capacitor. [Factory adjustments, ch. 4](https://www.fenderrhodes.com/service-manuals/1979/ch4.html) · [Harp, fig. 10-4](https://www.fenderrhodes.com/service-manuals/1979/ch10.html) · [Stage panel](https://www.fenderrhodes.com/img/service/manual/stgschem.gif) | Uses the four-strength per-key calibration, graduated tips, 47 nF bass network and jack load. This is also the legacy-session default. |
| **Mark II · later plastic-key Stage** | The plastic keybed had two balance-rail positions. The patent gives an example spacing of ⅜ inch. Factory designer Mike Peterson describes the reduced hammer stroke. [Patent US4308783A, fig. 3](https://patents.google.com/patent/US4308783A/en) · [Peterson's account](https://loudroundrecords.com/RhodesPiano.htm) · [Mark II instruments](https://www.fenderrhodes.com/models/mark2.html) | Selects the rear position, reducing hammer swing for a given key speed. The passive Stage panel is shared. The register-dependent sustain comes from the direct-harp comparison below. Its source piano's key material is unknown. |
| **Mark V · 1984 Stage** | Rhodes advertised a two-inch hammer stroke compared with 1⅝ inches. Steve Woodyard describes bends in the damper arms that reduce whipping. A contemporary reviewer observed volume, tone and a mono jack. [1984 Rhodes advertisement](https://www.worldradiohistory.com/Archive-All-Music/Musician/1980/Musician-1984-11.pdf) · [Woodyard on dampers](https://www.fenderrhodes.com/service/action-inspection.html) · [1985 hands-on review](https://www.muzines.co.uk/articles/fender-stage-73-mk-v/5058) | More hammer swing on hard strikes and faster damping on release. The panel uses the later Stage network provisionally. A verified Mark V board trace or jack sweep would establish its component values and response. |

### Pickup wiring and output level

In figure 10-3 the bus cuts define seven parallel bass pickups followed by eleven groups of six, all in series. Figure 10-4 shows four bass pickups followed by 23 triplets. The same moving pickup therefore contributes 1/7 or 1/6 of its open-circuit voltage in the original harness and 1/4 or 1/3 in the revised harness. Relative series impedance changes from 1/7 + 11/6 to 1/4 + 23/3, a factor of about 4.01. The manual also describes a fourfold increase in basic output without specifying the excitation or load. The model computes the voltage at the selected load for the actual keys played. [Factory wiring comparison](https://www.fenderrhodes.com/service-manuals/1979/ch10.html)

The independent decks expand all 73 pickups. The renderer reduces identical pickup branches analytically. Nominal values are 180 Ω and an estimated 75 mH per pickup. The Stage jack sees a 1 MΩ input. Cable capacitance defaults to 300 pF. On the later panel at full volume and bass, moving from 100 to 1000 pF raises the 5 kHz response by 0.71 dB. At half volume the change is 0.01 dB. For scale, Mogami specifies 130 pF/m for W2524 instrument cable. The later bass control is a 50 kΩ rheostat bridged by 47 nF. Pot taper between endpoints is an approximation. [Cable specification](https://mogamicable.com/category/bulk/guitar/) · [Pickup resistance notes](https://www.fenderrhodes.com/service/pickups.html) · [Late panel drawing](https://www.fenderrhodes.com/img/service/manual/stgschem.gif) · [Early and late traces](https://sites.google.com/site/davidmorrinoldsite/home/trouble/trouble-keyboards/rhodes)

### Jordan electronics

Figure 11-17 gives the 33 kΩ and 10 kΩ input resistors, the two collector-feedback Darlington pairs, and the 100 kΩ bass and treble controls. The modeled network includes the 0.1 µF bass capacitors, 5 nF treble branch, Q6 follower and filter, 100 kΩ loudness pot and its RC return. The next stage loads the wiper through 1 µF and 10 kΩ. This output can feed an external amp or cabinet effect. The plugin models the small-signal response at that point. [Jordan AU-0598/AU-0599 schematic](https://www.fenderrhodes.com/org/manual/fig11-17.jpg)

The SPICE deck solves the biased transistor circuit at 13.5 V using a nominal silicon transistor gain of 200. The renderer uses the resulting linearized transconductances. Device spread and large-signal clipping remain unmeasured. The tremolo table comes from a transient simulation of the Q1 oscillator at three speed resistances. The renderer interpolates its shape and approximates Q7's shunt attenuation from zero to full depth. Actual FET threshold, depth-pot law and maximum attenuation need a hardware measurement. The default loudness is 80% for headroom, both tone pots are centred, and tremolo starts off. [Transistor deck](jordan.cir) · [Oscillator deck](jordan_lfo.cir)

### Mechanical assumptions

- The Late Mark I table supplies four swing anchors, pickup height and gap. Mark II starts from the harp setup used to calibrate its decay, then applies the individual pickup adjustments measured below. Across four Mark II notes, applying the new Late Mark I voicing raised the median octave-balance error to 27.09 dB. The original Mark II setup gave 13.79 dB with the shared elastic hammer. The factory's strike line varies across the keyboard. A model-wide change of tine supplier, logo, harp support or case weight has no assigned spectral coefficient. A measured per-era strike line, flexural spectrum or pickup setup could support one. [Factory adjustments](https://www.fenderrhodes.com/service-manuals/1979/ch4.html) · [Original calibration and dry strikes](https://github.com/jstolberg/rhodes/tree/dedf7156f159c85e1c43802cb0764497d0f361fb)
- For early and mid Stage tips, the model scales contact time by the square root of the ratio of the ⅜-inch cube height to the later tip height in the same zone. Later heights are ¼, 5/16, ⅜ and 7/16 inch. Relative contact time also changes excitation of the inharmonic modes. The compliance scaling is an engineering estimate. Felt uses a separate estimated contact multiplier of `1 + 0.6 × (1 − velocity)`. The recordings lack hammer-speed or contact-time measurements. [Tip profiles](https://www.vintagevibe.com/blogs/news/the-definitive-guide-to-vintage-vibe-hammer-tips) · [Factory tip table](https://www.fenderrhodes.com/service-manuals/1979/ch4.html)
- Mark II uses estimated front and rear lever arms of 7.5 and 5.5 inches with the patent's ⅜-inch shift. This gives approximately 89% of reference swing. Mark V scales swing by `1 + velocity × (2 / 1.625 − 1)`. Its damper loss rate increases by an estimated 10%. The throw dimensions and damper construction establish the direction of these changes. The velocity and release curves are modeling choices. [Mark II patent](https://patents.google.com/patent/US4308783A/en) · [Mark V advertisement](https://www.worldradiohistory.com/Archive-All-Music/Musician/1980/Musician-1984-11.pdf) · [Damper construction](https://www.fenderrhodes.com/service/action-inspection.html)

## Electrical verification

The probe excites one pickup at a time and records the panel before decimation. The comparison uses a half-second impulse at four times the host rate and the SPICE AC solution from 40 Hz to 10 kHz. Settings cover 44.1, 48 and 96 kHz, three volume settings, tone endpoints and centre, and pickups on both sides of the bass group transitions. The Jordan sweeps also exercise both tone controls. The tolerance is 0.5 dB.

| Electrical output | Sweeps | Largest magnitude difference |
| --- | ---: | ---: |
| Early Stage jack, 100 / 300 / 1000 pF | 81 | 0.185 dB |
| Later Stage jack, 100 / 300 / 1000 pF | 81 | 0.118 dB |
| Jordan loaded preamp wiper, tremolo off | 45 | 0.204 dB |

The controls change different frequency ranges. With the same G3 pickup driven and volume fully up, ngspice gives the following change from fully counterclockwise to fully clockwise. For Jordan, the other tone control is centred.

| Control travel | At 80 Hz | At 1 kHz | At 5 kHz |
| --- | ---: | ---: | ---: |
| Early Stage Tone | +0.6 dB | +24.2 dB | +43.5 dB |
| Later Stage Bass Boost | +11.0 dB | −0.2 dB | −0.2 dB |
| Jordan Bass | +17.0 dB | −0.4 dB | 0.0 dB |
| Jordan Treble | +0.8 dB | +10.0 dB | +22.7 dB |

Nine additional time-domain checks measure the envelope of a 1 kHz carrier at the Jordan output. The oscillator deck predicts 2.331, 4.648 and 8.727 Hz. Output at 50% and 100% depth tracked these within 0.010 Hz. At 0%, 50% and 100% depth the largest error in fractional envelope excursion was 0.00047. These figures measure agreement with the component model and the selected attenuation law. [Electrical checks](check_eras.py)

The transient input sweep drives the original harness’s equivalent source impedance with calibrated sine amplitudes. With both tone controls centred, volume at 80% and tremolo off, the nominal transistor deck predicts 0.25 dB of gain reduction at 100 mV peak and 3.82 dB at 300 mV peak at 1 kHz. At 80 Hz it predicts 0.07 and 0.99 dB respectively. The CSV reports second and third harmonics as well. These are simulated harp-voltage thresholds. Converting plugin level to physical volts and verifying onset of overload require a measured hardware sweep. The shipping Jordan path uses the small-signal response. [Jordan deck](jordan.cir) · [Sweep implementation](check_eras.py)

### Early and Mid Mark I through Peterson

Early and Mid share swing, cube-tip contact, damper loss, tine and pickup calibration, revised harp grouping and Peterson playback gain. Peterson takes the harp before either passive Stage panel. Its load, active EQ, volume and stereo lamp modulation also share the same code. On the installed VST3, all 57 matching isolated strikes and the shared phrase were sample-identical at both 0% and 80% vibrato intensity. At minimum passive tone, none of those strikes or the phrase matched. [Tine excitation](../src/tine.rs) · [Routing](../src/engine.rs) · [Playback gain and voicing](../src/era.rs)

The hardware evidence does not establish a separate hammer for the specified 1972 and 1974 hybrid builds. Vintage Vibe's comparison of original pickups identifies a shorter metal mounting bracket from 1974, with the bobbin, magnet and pole piece carried over from 1972–73. The earlier 1970–71 pickup had a different, stronger magnet. The earliest years also include felt tips. Those are candidates for a different 1970–71 representative build. For the current 1972 and 1974 builds, a measured strike line, escapement, tip hardness or raw-harp spectrum at matched pickup height and gap could support a difference. The factory manual identifies strike line and escapement as adjustments that change power response and light-touch sensitivity. [Original pickup comparison](https://www.vintagevibe.com/blogs/news/history-of-rhodes-pickups) · [Strike line, fig. 9-2](https://www.fenderrhodes.com/service-manuals/1979/ch9.html) · [Escapement and harness, ch. 10](https://www.fenderrhodes.com/service-manuals/1979/ch10.html)

The Peterson preamp now implements the circuitry previously reduced to fixed EQ. Factory figure 11-8 has a buffered input, active bass and treble feedback networks with linear 100 kΩ pots, a further follower and a 100 kΩ volume network before optical modulation. A nominal-transistor SPICE trace with the revised harp predicts **19.18 dB** of bass-control travel at 80 Hz and **26.35 dB** of treble-control travel at 5 kHz. At centred EQ, the trace has 1.29 dB less gain at 80 Hz and 2.31 dB less at 5 kHz than at 1 kHz. This is a circuit simulation through the 3.3 kΩ branch ahead of the photocells, with no cabinet or measured device spread. The live preamp includes the base-emitter and base-collector capacitances of all six transistors at their nominal operating point. It solves at twelve times host rate, combining three steps per harp sample when the controls change. Across nine pot settings at 44.1, 48 and 96 kHz, the largest difference from the analog simulation at the same frequency fell from 0.286 to 0.087 dB over 40 Hz–10 kHz. Maximum phase error was 0.097°. Including the digital sampling response in the reference gives maximum errors of 0.001 dB and 0.009°. [Factory schematic, fig. 11-8](https://www.fenderrhodes.com/org/manual/fig11-8.jpg) · [Live linearized circuit](../src/peterson.rs) · [Transistor trace](peterson_audio.cir) · [AC comparison](check_peterson.py)

The previous centre-EQ trim let a full-boost Mark V chord reach +5.09 dBFS at the default master. A fixed gain of 0.0645 at the pre-optical reference node lowered that build by 6.09 dB at every pot position. The J1 calibration below preserves its 1 kHz level. The wrapper sweep covers all six native outputs, all five Peterson outputs with EQ centred and fully boosted, full-velocity single keys, transposed two-hand chords and overlapping chords under sustain. Across 44.1, 48 and 96 kHz the loudest performance in that sweep reached −1.004 dBFS. On the installed VST3, the original full-boost Early/Mid eight-note test went from +1.62 to −4.47 dBFS. Additional pedal-held chords across the registers and intermediate tone settings peaked at −0.66 dBFS on Mark V at 96 kHz, with treble fully up and bass at 35%. Striking all 73 keys simultaneously reached +10.68 dBFS in the separate stress test. [Headroom regression](../../openwurli-ui/src/tests/calibration.rs) · [Performance peaks](../../../target/stage73-revision-audit/peterson-corrections/performance-peaks.csv) · [Installed three-rate chord checks](../../../target/stage73-revision-audit/peterson-corrections/installed-mixed-rates.csv)

A separate transient run at full bass, treble and volume predicts 0.03 dB of gain reduction for an 80 Hz, 100 mV-peak open-circuit harp signal and 1.81 dB at 300 mV peak. At 1 kHz the corresponding reductions are 0.02 and 0.56 dB. The live circuit models the small-signal response. Calibrating transistor overload needs simultaneous voltage measurements at the harp jack and preamp output on hard strikes. [Nominal drive sweep](../../../target/stage73-revision-audit/peterson-corrections/nominal-drive.csv)

### Peterson stereo outputs at J1

Figure 11-8 shows the 3.3 kΩ node feeding both ORP61 photocells and a single 10 kΩ dry feed. The feed ends at the strapped wiper of the 50 kΩ reverse-log intensity pot R1A. Two 47 kΩ arms connect that junction to the two photocell outputs. Each tap goes through 0.22 µF into its own selected 2N3392 emitter follower. Each base has a 100 kΩ bias resistor to the shared, 10 µF-bypassed 47 kΩ / 47 kΩ divider. Both collectors share a supply fed through 4.7 kΩ and bypassed by 100 µF. Each emitter has 4.7 kΩ to ground and a 5 µF series output capacitor. The upper follower feeds channel 1 on J1 pin 2. The lower follower feeds channel 2 on pin 3. Pin 1 carries regulated +25 V and pin 4 is signal ground. [Factory preamp schematic, figure 11-8](https://www.fenderrhodes.com/org/manual/fig11-8.jpg) · [Two-channel simulation circuit](peterson_j1.inc)

Figure 11-10 routes each signal through the supply assembly to its power module and extension jack. Figure 11-9 shows a 10 kΩ input trimmer across each module input. The nominal simulation uses 10 kΩ per channel with the extension jacks empty and omits additional loading at the trimmer wipers. It also checks paired 1 MΩ line inputs and a 10 kΩ / 4.7 kΩ asymmetric load. With one cell fixed at 2 kΩ and the other at 2 MΩ, the half-intensity pin-to-pin difference is 7.96 dB at 1 kHz and 7.84 dB at 40 Hz under the module loads. Paired 1 MΩ inputs give 7.83 and 7.74 dB. Swapping the cells swaps both complete pin responses with matched loads. [Factory wiring, figure 11-10](https://www.fenderrhodes.com/org/manual/fig11-10.jpg) · [Power module, figure 11-9](https://www.fenderrhodes.com/org/manual/fig11-9.jpg) · [AC magnitudes and phases](../../../target/stage73-revision-audit/peterson-j1/j1-ac.csv)

The live pan solves R1A, both arms and both cells together. At midband each follower presents about 673 kΩ at its base, or 87.1 kΩ with its 100 kΩ bias arm in parallel. The old implementation added a second linear dry blend after solving the resistors. The drawing accounts for the dry signal in the resistor network itself. One fixed gain aligns the two lit cells at the off position to the existing 1 kHz output calibration. Zero host intensity selects S1 off, giving both lamps return paths through their 68 Ω resistors and CR5/CR6. Switching lets the lamp and cell envelopes settle. The live circuit and SPICE trace both carry the shared supply, bias, both followers and their coupling capacitors through to J1. The previous build used the midband approximation. [Live optical network](../src/peterson.rs) · [Host switch and pot routing](../src/engine.rs)

With a 1 kHz, 1 mV-peak harp source, centre EQ, full preamp volume and 5 Hz lamp drive, the initial 14 ms lamp model gave the following maximum-to-minimum swings over two settled cycles. The matched branches move half a cycle apart. Mono is the arithmetic mean of the two pin voltages. The drawing specifies the pot as reverse-log but gives no midpoint resistance. The simulation and DSP use 12.5 kΩ at halfway, 2 kΩ / 2 MΩ lit and dark resistances, and the same estimated filament and photocell response. Measuring R1A at halfway and recording both loaded J1 pins over several cycles on an identified preamp would establish the hardware depth and mono ripple. [Transient comparison](check_peterson_j1.py) · [J1 envelopes](../../../target/stage73-revision-audit/peterson-j1/j1-pan.csv)

| Intensity | J1 pin 2 | J1 pin 3 | Mono ripple |
| ---: | ---: | ---: | ---: |
| 0% | 0.00 dB | 0.00 dB | 0.00 dB |
| 25% | 5.51 dB | 5.51 dB | 1.98 dB |
| 50% | 7.24 dB | 7.24 dB | 2.46 dB |
| 75% | 12.35 dB | 12.35 dB | 3.54 dB |
| 100% | 23.22 dB | 23.22 dB | 4.67 dB |

When the extra dry blend was removed, held E4 at half intensity went from 2.71 to **7.25 dB on each channel** in the installed VST3. Mono ripple went from 1.06 to 2.47 dB. The zero-intensity phrase matched the previous build sample for sample, as did all six native-panel phrases. Early and Mid Mark I produced identical Peterson phrases at each of the five tested intensities. The CLAP also produced stereo output at 44.1, 48 and 96 kHz. [Installed measurements](../../../target/stage73-revision-audit/peterson-j1/installed-depth.csv) · [Level-matched stereo phrase, previous then corrected](../../../target/stage73-revision-audit/peterson-j1/half-depth-before-after.wav)

From the repository root, run `python3 electric-pianos/stage73/research/check_peterson_j1.py target/stage73-revision-audit/peterson-j1` with ngspice and NumPy. Run `cargo test -p stage73 half_intensity_tracks_both_loaded_j1_pins --quiet` for the live pan at 44.1, 48 and 96 kHz. For the installed VST3 comparison, run `python3 electric-pianos/openwurli-ui/research/peterson_j1_host.py "PATH/TO/Electric Pianos.vst3" target/stage73-revision-audit/peterson-j1 before` on the previous build, then repeat with `after` on the corrected build. The host records all parameter values and executable hashes, measures held E4 at MIDI velocity 80 and exports the level-matched phrase with the previous build first. [Installed host probe](../../openwurli-ui/research/peterson_j1_host.py)

#### Hardware evidence for half-intensity vibrato

At 5 Hz and half travel the initial 14 ms lamp model gave **7.24 dB per channel** (2.30:1 in amplitude) and **2.46 dB in mono**. A published Peterson stereo waveform shows a similar excursion at an undocumented setting. Its channels open more gradually as a fraction of each cycle than that first model. The original pot law and a recording at a known speed and knob position are still needed to determine the error at noon. The DSP and ngspice share the same optical assumptions. [Hardware waveform and caption](https://www.avionstudios.com/blog/2018/11/12/retro-flyer-long-flight-edition) · [Live lamp, cell and pot model](../src/peterson.rs)

| Part | Primary evidence | What remains unmeasured in the model |
| --- | --- | --- |
| #19 incandescent lamp | GE lists 14.4 V, 100 mA, 0.9 mean spherical candlepower and a C-6 filament. Its family guidance gives 100–300 ms to 90% brightness and 40–100 ms decay, with faster response for low-current lamps. [GE #19 entry](https://www.casa.co.nz/electrics/lamps/GE-MiniatureLampCatalog_52p.pdf#page=23) · [GE timing guidance](https://www.casa.co.nz/electrics/lamps/GE-MiniatureLampCatalog_52p.pdf#page=21) | No #19-specific light-versus-time trace under the Peterson drive was located. The original 14/24 ms thermal constants followed by cubing imply 47 ms from cold to 90% light and 18 ms from fully lit to 10%. The lamp in a running 5 Hz oscillator starts each transition partly warm. |
| ORP61 photocell | Mullard's November 1970 data sheet identifies a side-illuminated CdS cell. Graph B9114 gives DC current versus voltage at 1, 10, 50 and 500 lux. At 50 lux, 2700 K and 30 V, its 200–800 µA specification corresponds to 37.5–150 kΩ, typically 60 kΩ. The dark-current limit implies at least 199 MΩ in the specified test after 20 s in darkness. [Mullard test conditions](https://www.rsp-italy.it/Electronics/Databooks/Mullard/_contents/Mullard%20Book%202%20Part%202%20Valves%201973-11.pdf#page=154) · [DC curves](https://www.rsp-italy.it/Electronics/Databooks/Mullard/_contents/Mullard%20Book%202%20Part%202%20Valves%201973-11.pdf#page=157) | The sheet supplies neither an ORP61 transient curve nor the actual illuminance inside the Peterson assembly. The 2 kΩ lit and 2 MΩ dark endpoints and 6/16 ms conductance response are estimates. A 5 Hz half-cycle gives the cell only 100 ms before the lamp drive reverses. |
| Intensity pot R1A | The factory drawing specifies 50 kΩ reverse-log clockwise. Vintage Vibe says CTS made both the originals and its same-taper reproduction. [Factory figure 11-8](https://www.fenderrhodes.com/org/manual/fig11-8.jpg) · [Vintage Vibe CTS replacement](https://www.vintagevibe.com/products/fender-rhodes-4-pin-concentric-pots-reproduction) | Neither source publishes resistance at half rotation or the full travel curve. Our quadratic law gives a 12.5 kΩ shunt at halfway. |

**The hardware waveform.** Avion Studios identifies the photographed stereo tracks as a Peterson preamp playing a decaying note. I traced the displayed envelope heights on each channel across six cycles, compensating for note decay by interpolating between adjacent peaks in log amplitude. With the nominal edge threshold, the median displayed peak/trough ratios are **2.38:1 and 2.46:1**, equivalent to 7.5 and 7.8 dB if the display is amplitude-linear. Opening from 20% to 80% of the local swing takes roughly **11% and 15% of a cycle**, and closing from 80% to 20% takes **26% and 22%**. Across four image thresholds the channel median opening times span 11–16%. The original model at 5 Hz takes **5.1%** to open and **19.3%** to close. With its speed raised to 7.14 Hz it takes 7.5% and 21.8%. The picture gives no time or amplitude scale, intensity setting, output load or board revision. Its alternating peaks support the stereo behavior and suggest a slower opening worth checking on hardware. It cannot establish a noon depth, mono ripple or component time constant. [Original photograph](https://images.squarespace-cdn.com/content/v1/5590f6dae4b0b23e50b3d068/1542074602149-Y5VYRP56M8CBK29KS7GJ/20180822_000113.jpg) · [Per-cycle traces](../../../target/stage73-revision-audit/peterson-optics/photo-envelope.csv)

**Which assumptions move the result?** The following one-at-a-time ngspice runs use 1 kHz at 1 mV peak, 5 Hz drive, centre EQ, full volume and 10 kΩ on each J1 output. Both channels give the same depth with matched cells. The alternative values illustrate sensitivity. They do not bound production units. [All sensitivity runs, including rate and edge times](../../../target/stage73-revision-audit/peterson-optics/half-sensitivity.csv)

| Assumption at half travel | Depth per channel | Mono ripple |
| --- | ---: | ---: |
| Original 14 ms heating model, R1A = 12.5 kΩ | 7.24 dB | 2.46 dB |
| R1A = 5 kΩ | 10.37 dB | 3.18 dB |
| R1A = 15 kΩ | 6.77 dB | 2.34 dB |
| Dark endpoint raised from 2 MΩ to 200 MΩ | 7.43 dB | 2.52 dB |
| Filament times doubled | 5.99 dB | 1.96 dB |
| Photocell times doubled | 3.27 dB | 1.19 dB |

**Decisive bench check.** Record both J1 pins simultaneously on an identified original preamp, with a steady 1 kHz input, 10 kΩ total load per pin, the oscillator measured at 5 Hz and the intensity shaft at half mechanical travel. Two seconds gives ten cycles of stereo depth, edge timing and mono ripple. With power off, isolate R1A from parallel circuit paths and measure its end-to-end and wiper-to-ground-end resistances at 0%, 25%, 50%, 75% and 100% travel. Record its CTS markings. To separate lamp heating from cell persistence, capture lamp current and photodiode light output during repeated switching at the board's operating voltage, then measure cell conductance under the same illumination and alignment. A second original assembly would help distinguish a design trait from part ageing or channel mismatch.

Run `python3 electric-pianos/stage73/research/peterson_optics.py target/stage73-revision-audit/peterson-optics` with ngspice and NumPy. To reproduce the image analysis, add `--avion-photo PATH/TO/20180822_000113.jpg` and install Pillow. The analyzed image was 2172 × 1209 pixels, SHA-256 `fe8cc832b73f1eab3168240925fdccae2d01d3a508db0213355973ec1b4a715b`. [Analysis script](peterson_optics.py)

#### Slower Peterson opening at 5 Hz

Take A uses the preceding installed VST3. Take B changes the filament heating estimate from 14 to **50 ms**. Filament cooling stays at 24 ms, cell response at 6/16 ms, and R1A at 12.5 kΩ at half travel. A 16-setting J1 comparison varied either heating or cell opening, using one change per candidate. Among the settings tested, 50 ms heating gave the smallest worst-channel shape error against Avion's two photographed envelopes. Each photographed track is the median of six cycles, with note decay removed. Each curve is normalized to its own excursion and aligned at the rising midpoint. The RMS shape errors as fractions of the full excursion fell from 0.161/0.225 to 0.056/0.053. The photograph's speed, intensity, load and display scale remain unknown. The 50 ms value is an audition setting inferred from the audio envelope. [Avion's Peterson waveform](https://www.avionstudios.com/blog/2018/11/12/retro-flyer-long-flight-edition) · [Candidate sweep](../../../target/stage73-revision-audit/peterson-opening/opening-sweep.csv) · [Aligned envelopes](../../../target/stage73-revision-audit/peterson-opening/opening-envelopes.csv)

| 5 Hz, half intensity | A, previous | B, slower | Avion, upper / lower track |
| --- | ---: | ---: | --- |
| Opening, 20–80% of swing, as % of cycle | 5.1% | 13.7% | 11% / 15% |
| Closing, 80–20% of swing, as % of cycle | 19.3% | 19.5% | 26% / 22% |
| J1 channel swing, max/min | 7.24 dB | 7.40 dB | 2.38:1 / 2.46:1 displayed height |
| J1 mono ripple, max/min | 2.46 dB | 1.32 dB | Unknown |

On a held E4 in the VST3, the opening went from 10.2–10.3 ms to 27.4–27.5 ms, channel swing from 7.28 to 7.43 dB, and mono ripple from 2.48 to 1.32 dB. The two early Mark I eras gave identical phrase samples in each build. The six native-panel phrases and vibrato-off Peterson phrase matched across builds. The stereo listening files play A, a one-third-second gap, then B, with one body-RMS gain per take. [Held E4 A/B](../../../target/stage73-revision-audit/peterson-opening/held-E4-before-after.wav) · [Phrase A/B](../../../target/stage73-revision-audit/peterson-opening/half-depth-before-after.wav) · [Installed measurements](../../../target/stage73-revision-audit/peterson-opening/installed-depth.csv)

To repeat the sweep, run `peterson_optics.py OUTPUT --opening-trial --avion-photo IMAGE` and `check_peterson_j1.py OUTPUT`. Render A and B with `peterson_j1_host.py BUNDLE OUTPUT before` and `peterson_j1_host.py BUNDLE OUTPUT after --reference-pan OUTPUT/j1-pan.csv`. Both use Pedalboard at 48 kHz, 128-frame blocks and a fresh reset per take. The receipts record every host parameter and the executable hashes. [Take A receipt](../../../target/stage73-revision-audit/peterson-opening/before-host.json) · [Take B receipt](../../../target/stage73-revision-audit/peterson-opening/after-host.json)

#### Low notes through the J1 buffers

The live circuit now solves the optical currents, both output transistors, their common bias and bypass capacitors, and the separate coupling capacitors and 10 kΩ loads on J1 pins 2 and 3. Current drawn by the optical network also loads the preceding 5 µF / 3.3 kΩ node. Each host sample contains four harp samples. At each harp sample the solver holds the lamp resistances and solves the three audio currents at each of three finer integration steps, taking both jack voltages at the middle step. Capacitor histories persist across tone and volume automation. The old pre-optical probe remains available. [Live J1 circuit](../src/peterson.rs) · [Integration and port readouts](../../../pleasant-dsp/src/circuit.rs)

At 1 kHz, with centre EQ, full volume and vibrato off, the loaded SPICE trace gives 6.05234 V/V at either J1 pin versus 6.26822 V/V at the previous build’s unloaded optical node. The live jack-to-host gain is therefore 0.0645 / 0.96555815. This is one calibration for every key, control setting and sample rate. With that alignment, the following changes were measured in the installed VST3 at 48 kHz, in 128-frame blocks, with fresh MIDI-80 strikes. The fundamental is a Hann-weighted projection over 190–740 ms from the start of each take. Body RMS covers that same window and includes all partials. [Installed low-key measurements](../../../target/stage73-revision-audit/j1-buffers/installed-low-notes.csv)

| Note | SPICE fundamental change, off | Installed fundamental change, off | Installed body change, off | Installed fundamental change, 5 Hz at half intensity, L / R |
| --- | ---: | ---: | ---: | ---: |
| E1, 41.20 Hz | −0.31 dB | −0.31 dB | −0.05 dB | −0.35 / −0.35 dB |
| A1, 55.00 Hz | −0.18 dB | −0.18 dB | −0.09 dB | −0.20 / −0.20 dB |
| C2, 65.41 Hz | −0.13 dB | −0.13 dB | −0.05 dB | −0.14 / −0.14 dB |
| E2, 82.41 Hz | −0.08 dB | −0.08 dB | −0.04 dB | −0.09 / −0.09 dB |

At E1 the off-state circuit adds 17.19° of phase lead relative to the previous approximation. At E2 the lead falls to 8.75°. The probe compares complex harp-to-pin transfer at every semitone from E1 to E3, with off and opposite fixed bright/dark cells at half and full intensity, at three EQ/volume combinations and 44.1, 48 and 96 kHz. Across 2,250 pin measurements the largest magnitude error fell from 0.5411 to 0.00033 dB and the largest phase error from 21.18° to 0.0017°. Those are comparisons to the nominal small-signal component model. Selected transistor spread, actual lamp and cell dynamics, pot taper and the module input loading of a particular instrument still require bench measurements. [Per-pin magnitude and phase](../../../target/stage73-revision-audit/j1-buffers/j1-low-keys.csv)

The host also applies the complex SPICE off-state transfer ratio to each previous VST3 strike. Across the five tested bass keys, the RMS difference between that waveform and the new installed output was at least 119 dB below the note. For moving vibrato, the check recovers the equivalent harp waveform from the old vibrato-off recording, scales it to 1 mV peak for the transistor simulation and drives the complete ngspice transient circuit at half intensity. From 400 to 750 ms, after the lamp drive has settled, both pins on E1, A1 and E2 agree with the transient simulation to within 0.001 dB in RMS level. The waveform residual is 51.7–54.6 dB below the note. [Off-state waveform residuals](../../../target/stage73-revision-audit/j1-buffers/installed-spice-residual.csv) · [Moving-vibrato waveform residuals](../../../target/stage73-revision-audit/j1-buffers/installed-half-spice.csv) · [Stereo A/B at a shared gain, previous then current](../../../target/stage73-revision-audit/j1-buffers/low-notes-before-after.wav)

To reproduce from the repository root, retain the previous VST3, then run the following with ngspice, NumPy, SoundFile, Pedalboard and Mido available. The output directory holds the raw comparisons, host settings and listening clip.

```sh
out=target/stage73-revision-audit/j1-buffers
cargo build -p stage73 --release --example probe
python3 electric-pianos/stage73/research/check_j1_buffers.py target/release/examples/probe "$out"
python3 electric-pianos/openwurli-ui/research/peterson_bass_host.py "$previous_vst3" "$current_vst3" "$out"
python3 electric-pianos/stage73/research/check_j1_buffers.py target/release/examples/probe "$out" --moving-notes
```

## Recording comparisons

Olivier Grall recorded his Sparkletop directly from the harp. For the upper three notes of two chords in `sparkle4.mp3`, the median octave-balance error at nominal velocity 0.69 fell from 9.28 to 5.89 dB. Lowering all tines by 0.75 mm moved the first chord’s median from 13.94 to 12.33 dB and the second’s from 2.13 to 17.88 dB. The recording has no measured strike speeds. [Grall’s harp recordings](https://www.fenderrhodes.com/html/models/silvertop.html)

Three pitches in `sparkle2.mp3` have exposed releases. The intervals below measure how long the fundamental takes to fall a further 6 dB after it first crosses −3 and −9 dB. This avoids assuming an exact key-up or pedal timestamp. All model strikes used velocity 0.69. The first A4 informed the contact time scale. The other releases show the variation across the performance. The Sparkletop now ramps felt loading quadratically, with twice the Stage time scale. This better follows the first A4 and D5. The later A4 has a quicker initial release than the model. [Release measurement](check_releases.py)

| Strike and location | Recorded −3 to −9 / −9 to −15 dB | Model |
| --- | ---: | ---: |
| A4 at 12.290 s, calibration | 19 / 10 ms | 17 / 10 ms |
| B♭4 at 12.460 s | 16 / 7 ms | 16 / 10 ms |
| A4 at 13.190 s | 10 / 11 ms | 17 / 10 ms |
| D5 at 16.655 s | 19 / 9 ms | 16 / 10 ms |

Tim Kahn recorded a Mark II harp through a Bellari tube preamp. E3 and E6 set the fundamental loss multipliers to 1.05 and 0.29, with logarithmic interpolation across semitones. Above E6 the multiplier increases quadratically to 0.435 at E7. Both ends clamp to the native keyboard. E7 is now a calibration point. E4 remains outside the decay fit. Measured velocities and a keybed identification would help separate this particular harp's voicing from plastic-key action. [E3 recording](https://freesound.org/people/tim.kahn/sounds/65725/) · [E4](https://freesound.org/people/tim.kahn/sounds/65726/) · [E6](https://freesound.org/people/tim.kahn/sounds/65659/) · [E7](https://freesound.org/people/tim.kahn/sounds/65660/)

A second pass compared 17 individual notes from Kahn’s harp at a fixed modeled velocity of 0.69. At 13 pitches, the stock height and gap were adjusted to the recorded octave and third harmonic during the attack and early sustain. The fit limited changes in fundamental level to 3 dB. The pickups can be positioned individually, and interpolating the same offset to neighboring keys sometimes deepened an octave cancellation. Across all 17 notes the median absolute octave error fell from 13.49 to 1.24 dB over 90–300 ms. In the 400–620 ms window excluded from fitting, octave error fell from 14.43 to 3.85 dB and third-harmonic error from 17.08 to 11.46 dB. These are harmonic levels relative to each strike’s fundamental. The MP3 previews include the Bellari preamp and the original strike velocities are unknown. The optional neighbor filenames are listed by Freesound ID in the comparison script. [Tim Kahn’s Mark II recordings](https://freesound.org/people/tim.kahn/packs/3957/) · [Reference comparison](era_audio.py) · [Individual pickup adjustments](calibration.py)

| Mark II fundamental decay at modeled velocity 0.69 | Recording | Before treble revision | Current |
| --- | ---: | ---: | ---: |
| E3, fitted | −2.78 dB/s | −3.18 dB/s | −3.18 dB/s |
| E4, held out | −3.73 dB/s | −3.81 dB/s | −3.81 dB/s |
| E6, fitted | −12.32 dB/s | −12.79 dB/s | −12.79 dB/s |
| E7, fitted | −44.51 dB/s | −29.52 dB/s | −44.00 dB/s |

The two model columns use fresh 48 kHz harp renders from the same checkout, changing only the Mark II loss above E6. The recording column uses the previous measurements. At velocities 0.37075, 0.69 and 1.0, the revised E7 slopes are −44.00, −44.00 and −43.98 dB/s. The check also covered MIDI 86–99. Variation across adjacent notes remains substantial. The new multiplier describes a single harp and the upper octave still needs independent recordings. [Windowing and fundamental fit](measurements.py)

Before refining pickup geometry, the median Mark II second-harmonic error across these four notes was 13.79 dB. The resolved attack peak is 7.24 dB too weak on E3 and 6.17 dB too weak on held-out E4, compared with 13.53 and 11.64 dB previously. On E4 the recorded peak was at 2414 Hz and the model peak was at 2386 Hz. E6 had no resolved peak by the same criterion. These recordings give partial validation of sustain and show the remaining spectral error. Isolated, velocity-controlled recordings from identified early, mid and Mark V instruments would support independent calibration of their attacks and releases. The Late Mark I recording comparisons are in the [instrument README](../README.md).

## Level-matched playback

The Electric Pianos VST3 played 25 keys from E1 through E7 in minor thirds at each of MIDI velocities 40, 64, 88 and 112. Each note sounded for 400 ms at 48 kHz with stock tone and 50% master. RMS combines the energy in both channels over all 100 held notes. Tremolo was off and the Peterson intensity was zero. The era trims below were measured with the earlier fixed-EQ Peterson path. The current Peterson circuit has an additional fixed jack-to-host gain calibrated at full boost. The native-panel RMS target in this measurement was −34.50 dBFS. Each adjustment is a fixed gain after the electronics and slews over 10 ms when switching. The raw jack and harp remain available in the offline probe.

| Era | Previous stock RMS, dBFS | Stock adjustment, dB | Peterson adjustment, dB |
| --- | ---: | ---: | ---: |
| Sparkletop | −34.06 | −0.44 | — |
| Early Mark I | −36.44 | +1.94 | +1.47 |
| Mid Mark I | −35.19 | +0.69 | +1.47 |
| Late Mark I | −36.52 | +2.02 | +2.85 |
| Mark II | −41.64 | +7.14 | +7.85 |
| Mark V | −34.04 | −0.46 | +0.27 |

A separate phrase with eight single notes and three chords spanned 2.08 dB across the six stock outputs. Five eras were within 0.45 dB. Mark II played the phrase most quietly. Register balance, touch response and release still affect the loudness of any particular performance.

### Which eras earn a selector position?

- **Sparkletop** earns its place through the felt strike, earlier pickup wiring and mono Jordan controls. The direct-harp comparison above puts the median second-harmonic error at 5.89 dB on six notes taken from chords. Those recordings provide no strike velocities.
- **Early and Mid Mark I** share the same modeled square-tip action, swing and pickup setup. At stock tone their median absolute differences were 0.30 dB for the second harmonic relative to the fundamental and 0.71 dB for the third (90–300 ms, the 100 matched strikes above). Through the Peterson output they produced identical samples. Early’s passive panel cuts treble and Mid’s restores bass. Both representative instruments used hybrid hammers. Separate harp voicing requires evidence from comparable specimens or a separately identified construction change.
- **Late Mark I** is the best recording-backed reference and merits its own entry. Its per-key pickup geometry and four velocity anchors give a median 3.97 dB change in octave balance versus Mid on the same grid. The independent 1977 harp comparisons still show substantial note-to-note error. [Recording fits and held-out results](../README.md#late-mark-i-recording-comparisons)
- **Mark II** merits its own entry for the different touch and longer upper-register sustain. On held-out E4 the fundamental decay was within 0.24 dB/s of the recording. On E7 it decayed about 15 dB/s too slowly. The newer 17-note comparison above measures the individual pickup adjustments. The high-register decay and several third harmonics still merit direct hardware comparison.
- **Mark V** merits a provisional entry. The longer throw and revised damper have historical support. The model's stock second and third harmonics differ from Late Mark I by median absolute amounts of 3.79 and 3.21 dB relative to the fundamental. Direct recordings at known velocities and a panel trace would establish how closely its attack, release and EQ match a particular Mark V.

Run the installed comparison with NumPy, Mido and Pedalboard. The WAV plays the same short phrase in selector order, with one export gain for all six takes. The CSV records every measured strike. [Measurement and listening-clip generator](../../openwurli-ui/research/stage_levels.py)

```sh
python3 electric-pianos/openwurli-ui/research/stage_levels.py "$HOME/Library/Audio/Plug-Ins/VST3/Electric Pianos.vst3" target/electric-pianos-voicing
```

## Reproducing the evidence

From the workspace root, with ngspice, NumPy, SciPy and SoundFile available, run

```sh
cargo build -p stage73 --release --example probe
python3 electric-pianos/stage73/research/check_eras.py target/release/examples/probe target/stage73-eras
python3 electric-pianos/stage73/research/era_audio.py target/release/examples/probe target/stage73-eras
```

The first script writes signed circuit errors, tremolo measurements and `jordan-overload.csv`. The second writes fixed-gain and level-matched WAVs plus a per-strike CSV. Each WAV plays the six modes in selector order, with E2, G3 and E6 at three velocities per mode. Fixed gain preserves differences in electrical level. Level matching applies one RMS gain to each nine-strike take.

Run `python3 electric-pianos/stage73/research/check_peterson.py target/stage73-revision-audit/peterson-followup` for the Peterson reference curves. Pass `--probe target/release/examples/probe` to compare the live circuit with ngspice at 44.1, 48 and 96 kHz. The optional `--harp-taps` argument takes one or more mono 48 kHz WAVs, such as the Early Mark I harp captures under `target/model-similarity/source-taps/`. The resulting WAV plays centre, bass minimum, bass maximum, treble minimum and treble maximum, using one body-RMS gain per group of notes. The audition uses the circuit's complex AC response before optical modulation.

To reproduce the hardware and pickup-height comparisons, supply a third argument to `era_audio.py` pointing to the reference directory. Use Grall's original `sparkle4.mp3` and the high-quality MP3 previews for Kahn's four Freesound IDs named `65725.mp3`, `65726.mp3`, `65659.mp3` and `65660.mp3`. The scripts produce `hardware-errors.csv` and `height-check.csv`. For the release checks, run `python3 electric-pianos/stage73/research/check_releases.py target/release/examples/probe /path/to/sparkle2.mp3 target/stage73-eras`. Only the development scripts read recordings. To regenerate the checked-in oscillator tables, run `python3 electric-pianos/stage73/research/jordan_lfo.py`.

### Installed six-era cross-check

The November 2026 18-model Electric Pianos VST3 was replayed with the generator above. Across its 100 matched stock note/velocity pairs per era, phrase levels stayed between −34.505 and −34.469 dBFS RMS. That alignment makes it possible to compare the harmonic changes separately from the overall playback level. The table gives median absolute differences between matching strikes. The Sparkletop/Early values below describe the stock settings. Moving the Jordan controls or the early treble-cut pot samples different parts of their distinct electrical responses.

| Representative builds | Strike RMS | H2/H1 | H3/H1 |
| --- | ---: | ---: | ---: |
| Sparkletop and Early Mark I | 0.39 dB | 0.56 dB | 0.83 dB |
| Early and Mid Mark I | 0.20 dB | 0.30 dB | 0.71 dB |
| Mid and Late Mark I | 0.79 dB | 3.97 dB | 1.20 dB |
| Late Mark I and Mark II | 2.63 dB | 9.45 dB | 8.70 dB |
| Late Mark I and Mark V | 0.88 dB | 3.79 dB | 3.19 dB |

The two early square-tip models still gave identical stock-phrase level through the optional Peterson at zero intensity. Their measured native-panel difference follows the treble-cut versus bass-cut circuit. Late Mark I and Mark II include different measured pickup voicings. The Mark II lever ratio and Mark V swing/damper changes use mechanical estimates with the documented dimensions and construction. The measurements here do not establish a production-wide signature for every piano built in each period. [Installed measurement generator](../../openwurli-ui/research/stage_levels.py)
