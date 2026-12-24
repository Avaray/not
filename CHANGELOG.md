# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0] - 2026-12-24

### Added
- WAV export in the TUI (Manager and Create, key `r`) now opens a folder picker: navigate folders by keyboard or mouse, save in the shown folder, then edit the proposed `<melody>.wav` file name. Existing files ask before overwriting, and Create exports the open melody even before it is saved.
- Release binaries now include Linux ARM64 (aarch64).

## [0.3.0] - 2026-12-13

### Added
- Library `t` sends the selected sound to a track of the open melody; with several visible tracks a picker shows each track's voice and note count.

### Fixed
- A pick parked on an empty track now shows in the Voice panel and track menu instead of staying invisible until the first note.
- Grid edits (writing, clearing, voice changes, transpose, undo/redo) keep every track in its slot instead of re-sorting voices after each edit.
- Writing a note no longer yanks the cursor to another row holding the same pitch and step, with a bogus "merged" message.
- Transposing a melody with a custom voice no longer clamps its out-of-range notes into the stock instrument range.

### Removed
- The `-o` short flag for `--output` (it was the only short flag and broke `--help` alignment).

### Changed
- Raised composition limits: melodies up to 90 s (was 10 s), notes up to 15 s (was 3 s), 1024 events per melody (was 128). The TUI tracker and its limit line follow the new cap.

## [0.2.0] - 2026-12-12

### Added
- Synth engine expansion: sub-layers, NES-style LFSR noise (long/short metallic), separate FM index decay, split noise filter path, true bitcrusher downsampling, and per-voice mono.
- Format v2: pads and sounds can embed a full custom `voice` (sparse `LayeredVoice`); older files keep loading and importing.
- Factory library grown to 220 melodies and 203 sounds: NES pack (Mario, Zelda, Mega Man 2) plus batches 2–6 (Streets of Rage 2, Donkey Kong Country 2, Super Metroid, Chrono Trigger, Final Fantasy VI–IX, Undertale, NieR: Automata, Journey, Golden Sun, Mother 3, Aria of Sorrow, Metroid Fusion, Mario & Luigi, Minish Cap, Pokémon).
- Track menu gains a `Sound` row showing the loaded library sound; picking one applies it straight to the track, by keyboard or mouse.
- Tracks remember the loaded sound name (Voice panel and track menu); picking from the voice editor applies and closes at once.
- Mouse-wheel scrolling in list popups and in the Manager/Library lists.
- Windows ARM64 release binary.

### Fixed
- Delay and reverb tails ring out instead of cutting at release.
- List popups scroll correctly with large sound libraries (position title, PgUp/Dn/Home/End).
- Custom voices ignore the fallback instrument note range and play the full MIDI range.
- Quit keys (Ctrl+C/Q) escape open modals; the voice editor gains `x` discard.
- List clicks map through the scroll offset, so a click after scrolling selects the row under the cursor.

## [0.1.0] - 2026-12-12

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
- Factory review set from `dzwieki.md`: 372 candidate melodies (124 reference sounds x 3 instrument variants) across 10 categories, generated by the data-driven `generate_factory` example for in-TUI audition before picking final built-ins.
- Factory library rebuilt from the review: 64 melodies in 6 agent categories (`start`, `step`, `done`, `question`, `warning`, `error`) with neutral names and descriptions; the 9 old starter commands are replaced by 6 seeded ones.
- Multi sets 4-6: 90 review candidates (3 sets x 6 categories x 5 instrument variants) composed from the approved reference melodies, pruned to 20 survivors after review.
- Factory library pruned to the 31 approved melodies with `<category>-<letter>` naming; each category's `-a` melody is the seeded command default.
- Gated pad voices in the TUI: a pad sounds while its key is held and stops on release (25 ms fade); key auto-repeat no longer retriggers held pads; new per-voice mixer `Stop` command.
- The `decay` knob now also scales sustain level (still neutral at 50), so `decay` 0 gives a short plucky envelope on any instrument instead of only steepening the slope to a loud sustain.
- Step sequencer in Create: 4 tracks x 16 steps with piano-key entry, ties, mutes, per-track octave and 1/16–1/32 grid; grid-fitting melodies open in Steps, off-grid legacy in the tracker.
- Track voice editor (`Enter` on the grid): 24 instruments, 7 macro-knobs, load/save library sounds, validated on close.
- Global transpose (`-`/`=`/`_`/`+`) moved to the step grid.
- DAW-style studio Create view (the default on terminals 100×28 and larger): clickable transport bar, clip grid with note names and playhead, bottom drawer (Piano/Voice/Song/Tracker tabs) and mouse painting; small terminals fall back to the classic view.

### Changed
- All 31 factory melodies quantized to the step grid (max shift 7 ticks, same notes/tempo/mix), so every one opens in the Steps editor; warning-d's stacked dyads moved to a split voice (cloned pad, pan 65).
- Piano audition (keyboard and clickable piano) is gated to exactly one step, so the preview sounds like the placed note instead of droning until key release.
- `Esc` in Create goes back to the Manager (studio: closes the drawer first); undo/redo (`Ctrl+Z`/`Ctrl+Y`) is now advertised in the Create footer hints.
- Piano `g`/`t` keys play notes in the Piano panel instead of switching the grid/tying; key-repeat suppression is now per-key, so fast runs with different keys always sound.
- Studio transport: clickable melody name (rename dialog), undo/redo buttons; `c` clears all notes (undoable); duplicate/rename refuse existing names.
- Track options menu (`p` or click the track header): instrument, custom name (max 16), accent color (8 + auto), octave, mute and per-track clear; names/colors persist in the melody file.
- Framed footer with key hints in every view; framed clickable tabs in Manager and Library; help popup widened.
- Clickable 60-color track palette with live preview (replaces the color name list); every framed panel in the app now pads content one cell from its border; dimmed footer frame and texts; tab highlight no longer overpaints its trailing space.
- Grid title and grid-switch message show beats in view (the grid always has 16 columns; resolution changes step length). Popups react to clicks only, never hover. All lists are mouse-selectable: popup lists pick on click, Manager/Library/Tracker/Settings rows select on click.
- Add/remove tracks in the track menu (`p`): the grid shows only used tracks (auto-fit on open, grow on write), so single-voice melodies open as one row; the last track and tracks with notes cannot be removed.
- Same-voice overlaps are refused with guidance ("change a voice (p) or move the notes") instead of stranding the grid on the off-grid screen; empty tracks park their voice until the first note.
- Studio transport melody name lost its underline (still clickable for rename; accent color marks it). Clickable "[+] add track" row under the last grid track. Removing a track with notes asks for confirmation (clickable yes/no, undoable); the menu shows the note count.
- Step grid grows from 4 to 6 mono tracks; new melodies start with 4. The visible track count is saved in the melody file, so user melodies reopen exactly as left (empty named/colored tracks included) while factory and legacy files without the field still auto-fit; old 4-slot `track_meta` arrays load with empty slots appended.

### Removed
- Pads, live recording, keymap and mouse settings, metronome, mood scales and kit presets (model, factory assets, exchange import, library tab); the kit+events format, engine and 31 factory melodies are unchanged.
- Second `notsound` binary for fish shell users; the README documents the `not` builtin conflict with a `command not` workaround instead, so releases ship one binary per platform.
