## Status: Complete — working VST3 plugin in Ableton Live

## What was built
A stereo gain VST3 plugin in Rust using nih-plug. Single file (`src/lib.rs`), ~220 lines. Verified working in Ableton Live.

Features:
- Gain parameter: -30 to +30 dB, logarithmic skew, 50ms smoothing
- Custom egui GUI: heading, ParamSlider, dB text readout
- Exports both VST3 and CLAP formats
- 3 unit tests (apply_gain helper)
- Design doc + implementation plan in `docs/plans/`

## Final commit
`5f36c23` — "fix: wire apply_gain into process(), correct design doc param domain"

## Installed
`~/Library/Audio/Plug-Ins/VST3/Demo Gain.vst3`

## What's next (optional extensions)
1. **VU meter** — `Arc<AtomicF32>` shared audio→GUI; introduces Rust atomics
2. **Dry/wet mix** — second `FloatParam`; practice with multiple params
3. **Custom knob** — draw a rotary knob in egui instead of a slider

## Re-deploy after code changes
```bash
cargo xtask bundle demo_gain --release && cp -r "target/bundled/Demo Gain.vst3" ~/Library/Audio/Plug-Ins/VST3/
```
