# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- First public release: CLI + daemon + TUI for short notification sounds.
- 8-instrument synth engine with 5 macro-knobs (`level`, `brightness`, `decay`, `detune`, `grit`).
- Background daemon with queue, duplicate coalescing, `--stop`, `--wait`, `--repeat`/`--gap`/`--volume` overrides.
- Minimal CLI: play by name, `--tui`, `--render` to WAV, `--export`/`--import`, `--list-json`, `--config-path`, `--data-dir` (`NOT_DATA_DIR`).
- Ratatui TUI: Manager (commands, melodies, Factory tab), Create (12 pads, tracker, REC with metronome, moods, transpose, waveform preview, mouse support), Settings; compact mode for small terminals.
- Embedded factory library batch 1 (Nothing Phone style): 2 melodies, 8 sounds, 1 pad preset. Starter commands (`info`, `question`, `done`, `warning`, `error`, `connected`, `disconnected`, `startup`, `shutdown`) are seeded only for melodies the factory ships; more batches follow.
- Embedded factory library batch 2 (NES chiptune): 3 melodies, 3 sounds, 1 pad preset; new `square`, `triangle` and `snare` instruments.
- Embedded factory library batch 3 (arcade): 4 melodies, 1 sound, 1 pad preset; new `zap` instrument.
- Embedded factory library batch 4 (16-bit FM): 3 melodies, 2 sounds, 1 pad preset; new `fmbass` and `brass` instruments.
- Engine expansion: per-voice pan, highpass, osc-B pitch shift, ring modulation, PWM sweep, sustained noise, delay feedback, resonant filter with cutoff envelope, chorus, and a gentle bus compressor; new `pan` and `reso` macro-knobs (old files default to neutral).
- Showcase presets `nothing-new` and `retro-new` with 10 new instruments (`squelch`, `tick`, `shimmer`, `pulse`, `robot`, `riser`, `lead`, `growl`, `dub`, `crack`).
- Second `notsound` binary for fish shell users (`not` is a fish builtin).
