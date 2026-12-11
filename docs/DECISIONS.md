# DECISIONS.md — not

One entry per decision: title · Date · Context · Decision · Consequences.

### DEC-001 — Instrument note ranges

Date: 2026-12-11 · Context: the spec requires per-instrument note ranges but does not give them. Decision: blip 60–108, bell 60–108, click 60–96, kick 24–55, hat 84–117, chirp 60–108, static 48–96, glitch 60–108, square 48–108, triangle 24–72, snare 36–84, zap 60–108, fmbass 24–60, brass 48–96, squelch 48–108, tick 60–108, shimmer 60–108, pulse 48–108, robot 48–96, riser 60–108, lead 48–108, growl 24–60, dub 36–84, crack 36–84. Consequences: values outside clamp with a warning; ranges can be retuned by ear later without format changes. (Redesigned 2026-12-11 into the Nothing Phone style palette, batch 1; extended with the NES batch 2, arcade batch 3, FM batch 4 and engine-showcase instruments.)

### DEC-002 — Name resolution order

Date: 2026-12-11 · Context: CLI names can mean a command or a melody. Decision: user command first, then user melody, then factory melody. Consequences: user files shadow factory names; `--render` and `--export` share the rule.

### DEC-003 — Data dir fallback

Date: 2026-12-11 · Context: `directories` may return no config dir on odd systems. Decision: fall back to the OS temp dir (`<temp>/not`). Consequences: the app always starts; such setups are rare and the temp dir is better than an error.

### DEC-004 — Schema errors vs range errors

Date: 2026-12-11 · Context: the spec says user data is clamped with a warning and never panics. Decision: values that parse but exceed limits are clamped with a warning; values that fail JSON parsing (wrong type, huge integers) make that file corrupt — config exits 3, library files are skipped with a warning. Consequences: simple structs, no raw/validated type split; imports stay strict either way.

### DEC-006 — TUI key conflicts

Date: 2026-12-11 · Context: pad keys (qwer/asdf/zxcv) collide with app shortcuts (q quit, e edit, d duplicate, s save-sound, v multi-select, Space play). Decision: letters play pads only in Pads focus; Enter edits the selected pad; q quits everywhere except Pads focus (where it plays pad 8); Q quits everywhere; Space plays/stops everywhere; v toggles multi-select in Tracker focus; F2 opens Settings. Consequences: spec shortcuts adjusted; Help documents the real bindings.

### DEC-007 — TUI audio shortcuts for stage 3

Date: 2026-12-11 · Context: pad preview must feel instant and playback needs a position cursor. Decision: pad buffers render on first hit and cache (background prerender deferred to stage 4); playback position comes from a wall clock started at play time, not from the mixer. Consequences: first pad hit may take ~100 ms; UI cursor may drift a few ms from real audio; both fine for stage 3.

### DEC-008 — Recording without key-release events

Date: 2026-12-11 · Context: most Linux terminals never report key release, so hold-for-length recording cannot rely on it. Decision: a press starts a note; release ends it when the terminal reports it, otherwise a second press of the same pad (re-trigger) or R stop ends it. Consequences: recording works everywhere; single undo step per take; count-in only with metronome on.

### DEC-005 — Config repaired on disk

Date: 2026-12-11 · Context: the spec says user config "is repaired with a warning". Decision: `config.json` is rewritten (atomically) when repairs were needed; library files are repaired in memory only and normalized on next save. Consequences: config self-heals; user melody files are never rewritten behind their back.

### DEC-009 — Engine expansion without breaking approved sounds

Date: 2026-12-11 · Context: more timbres were needed (pan, highpass, osc-B shift, ring mod, PWM sweep, sustained noise, delay feedback, resonant filter with envelope, chorus, bus compression). Decision: every new voice path is skipped when its parameter is neutral, so default renders stay bit-identical; only the master bus gained gentle compression (peak still capped at 1.0). Consequences: old files and approved batches keep working; new `pan` (default 50) and `reso` (default 0) knobs expose pan and resonance per pad, with old files defaulting to neutral.
