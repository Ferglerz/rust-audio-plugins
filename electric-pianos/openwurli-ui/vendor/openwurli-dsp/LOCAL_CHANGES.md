# Vendored OpenWurli DSP

[hal0zer0/openwurli 0.10.0](https://github.com/hal0zer0/openwurli/tree/a8db517f5dd73d0bb2442df0bdb981b0abf3ab37/crates/openwurli-dsp) is pinned in `UPSTREAM_REV`. The manifest expands the upstream workspace metadata and Melange pin. Rust 1.88 or newer is required. The license remains GPL-3.0-or-later.

## Sound and controls

* The hammer, air drag, pickup and learned correction tables are upstream data. The shipping circuit uses the handwritten preamp and behavioural power amp. The wrapper enables the retrained upper-mode corrections, disables hiss and sets the physical volume pot to 80%. After the speaker it applies upstream’s +12 dB alignment, optional Extra Sag and linear output Volume. The collection trim is separate.
* Hammer Hardness controls the reciprocal of contact time. Reed Decay scales the free decay rates. At 0% Age and neutral Reed Decay, all modes use the upstream decay rates. Pickup Drive scales the physical swing and the associated air drag. Age shifts the comb relative to each reed, varies the motion at the pickup, adds frequency-dependent clamp loss and weakens damper contact. It can slightly detune free motion past halfway. Keeping the original velocity at contact preserves exact matches with cached MIDI strikes.
* The pickup comb travels over 10 ms for sounding notes. Height moves both registers vertically. Distance changes the resting clearance on both sides of the reed bar. The rest capacitance and the slope used by the voice gate follow the movement.
* For a pedal repeat, project the moving fundamental’s velocity at the hammer using the beam’s mode shape. Scale the stock hammer response by relative approach speed, limited to 0–2×. This approximation allows a chord to reuse the cache. Keep the old oscillation moving during contact, sum all seven modes in quadrature at separation, and preserve pickup charge. A repeat during an unfinished contact instead recovers its instantaneous motion and starts a live contact at first touch. Independently held MIDI and editor keys retain their own ownership.
* The 64-key entry points ignore outside notes. Extended Notes uses the nearest end reed, transposes contact time and free motion together, and keeps the requested MIDI pitch for release, sustain and choke. The onscreen keyboard reads held and sustained notes independently.
* The reed uses the 0.10.0 phase-aware scalar oscillators with the shared `pleasant-dsp` rotation. The old SIMD experiment remains a wrapper test fixture. Its timings and equality claims apply only to 0.9.1.

## Host and circuits

The plugin requests a shared strike cache on activation. The last job owner cancels and joins the workers on deactivation. A changed sample rate or felt cannot use a mismatched cache. Automation can move the felt away from the cached setting without rebuilding on the audio thread. The upstream key tap and stage levels are available on the shipping engine and disabled in the plugin.

The wrapper’s `heavy-reference` feature enables `runtime-models` for circuit comparisons. Both chains receive the same voice sum and retain separate filter histories, with 100 ms live settling and a 20 ms crossfade.

- `tremolo.rs` scales the photocell time constants from ⅛× to 8× and caches the coefficients. `gen_tremolo.rs` retains reuse of an unchanged final
  transistor evaluation after early convergence. `dk_preamp/mod.rs`, `power_amp.rs` and `lib.rs` expose the
  circuit pairs for runtime selection. The generated preamp and power-amplifier
  BJT helpers also reuse their last pure evaluation on early exits that leave
  the internal junction voltages unchanged. All three helpers retain the final
  evaluation after a voltage update, including iteration exhaustion. Circuit
  equations, convergence thresholds and Jacobian calculations are unchanged.
  Their test-only `reuse_tests` modules share the frozen original helper in
  `../../tests/support/bjt_reuse_cases.rs`, loaded by the wrapper integration test.
  Preserve these small local changes and test hooks when regenerating the solvers.

## Verification

[Independent 0.10.0 fixtures](../../tests/fixtures/upstream-0.10.0/README.md) cover both circuit choices at 44.1, 48 and 96 kHz. Always generate references from the pinned upstream source. The wrapper tests separately cover cached and live strikes, pedal repeats, diagnostic taps, range handling and [neutral decay across registers](../../research/age-and-decay.md). Previous snapshots are retained for historical comparisons.

Plugin identifiers, parameter IDs and state format are unchanged. To restore an earlier sound, restore the corresponding wrapper, DSP and lockfile together and reinstall.
