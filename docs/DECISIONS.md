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

### DEC-010 — Step sequencer replaces pads

Date: 2026-12-11 · Context: pad playing never felt right for composing (gated one-shots, no visual arrangement). Decision: 4 mono tracks x 16 steps as the primary editor; the grid decompiles kit+events at 1/16–1/32 and compiles back, so the tracker stays the editor for off-grid legacy (0/31 factory melodies fit the grid, all stay intact). Piano-key entry with gated audition and auto-advance; Shift only auditions. Consequences: visual composing with zero migration; same-voice tracks merge on re-decompile, so the cursor follows the note and the voice editor blocks clashes.

### DEC-011 — Presets, REC, keymap and mouse removed

Date: 2026-12-11 · Context: kit presets, live recording, configurable keymap, mouse capture, metronome and mood scales only served the pad workflow. Decision: remove them all; global transpose moves to the step grid; the track voice editor buffers instrument+knobs and validates range and voice clashes on close; tracker Insert keeps voice 0 with `,`/`.` adjust. Kit+events storage, the engine and all 31 factory melodies stay untouched. Consequences: ~2000 lines deleted; user docs say "voice" while the `pad` storage fields keep their names for format stability.

### DEC-012 — Experimental DAW-style Create view

Date: 2026-12-12 · Context: the dotted Steps grid looks poor and the always-visible tracker wastes space. Decision: an experimental Create view behind `--experimental-ui` (transport bar, DAW clip grid, bottom drawer with Piano/Voice/Song/Tracker tabs, mouse support); it reuses all classic key handling and music logic, only redraws and adds mouse. Terminals below 100x28 fall back to the classic view with classic keys. Consequences: one music core, two skins; mouse is an add-on, keyboard stays complete; the experiment can be dropped or promoted without touching the model.

### DEC-013 — Positional per-track display metadata

Date: 2026-12-12 · Context: tracks needed custom names and accent colors. Decision: `MelodyBody.track_meta` (4 slots, serde-defaulted, omitted when empty) stores label + palette index per track position — same positional semantics as step mutes/octaves, so heavy edits that reorder voices can shift labels with their slots. Consequences: old files load unchanged; empty tracks keep their names; voice edits never drop labels.

### DEC-014 — Visible track count with pending empty-track voices

Date: 2026-12-12 · Context: 4 rows always shown even for single-voice melodies, and writing a same-voice note onto another default-voice track stranded the grid on the off-grid screen (overlaps decompile to None). Decision: session-level `tracks_visible` auto-fits to used tracks on open, grows on write, shrinks only via explicit Remove (never the last or a non-empty track); `apply_pattern` refuses same-voice overlaps with guidance, and voices picked for empty tracks park in session `pending_voice` until the first note (the kit has no pads to hold them). Consequences: melodies open at their natural size; the off-grid screen is unreachable by normal grid edits; pending voices are session-only, like mutes.

### DEC-015 — Six tracks with a persisted visible count

Date: 2026-12-12 · Context: 4 tracks felt cramped, and auto-fit forgot the user's layout (a melody with 2 used + 4 empty named tracks reopened as 1 row). Decision: `TRACK_COUNT` 6 (voice budget stays 12); new melodies start with 4 visible; `MelodyBody.tracks_shown` persists the count on save/rename/duplicate, 0/missing means auto-fit (factory + legacy files), clamped to used..6 on open; old 4-slot `track_meta` arrays pad to 6 on load. Consequences: user layouts (names, colors, empty tracks) survive reload; the grid height check follows the visible count, so small terminals only complain when 6 rows truly do not fit.
