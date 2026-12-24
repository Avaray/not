# not — Specification

Implementation spec for the `not` application: what it does, how it looks,
and how it behaves. Rust (edition 2024, latest stable). Version 0.1.0.

## 1. Purpose and scope

`not` is a CLI + TUI tool for creating and playing short notification
sounds (device blips, robots, errors, warnings). The user composes melodies
on a step sequencer in the TUI. An AI agent plays them from the terminal,
e.g. `not done`, to inform a user who is nearby but away from the screen.
The project is public (crates.io) and targets **Linux and Windows**
(macOS builds in CI, lightly tested).

**Glossary:** command (a CLI name pointing at a melody), melody (a finished
piece: kit, i.e. a set of voices, + events), voice (one timbre: instrument
+ note + knobs; called `pad` in the data format), sound (a saved voice for
reuse), instrument (one of the built-in timbres).

**Priorities:** (1) ease of use — the TUI must not feel like a synthesizer;
(2) a "wow" look in the Nothing Glyph spirit, not realism (terminal colors,
waveform preview); (3) behavior first, looks last. Installation must work
immediately, with no configuration.

**Out of scope for v1:** MIDI and hardware controllers, importing own audio
files, OS notifications, tray icon, endless alarms, source routing
(`--source`), network playback, step-grid sizes other than 6×16.

## 2. Limits (enforced on data load, import, and in the TUI)

| Parameter | Value |
| --- | --- |
| Single sound (note with release and effect tails) | 25 ms – 3 s |
| Whole melody (with tails) | max 90 s; default factory melodies 1–3 s |
| Repeats (`repeat.count`, melody and command) | 1–10 |
| Gap between repeats (`gap_ms`) | 0–5000, counted from the end of one play to the start of the next |
| Tempo | 60–200 BPM |
| Events per melody | max 1024 |
| Queue (`max_queue` setting) | default 10, range 1–100 |
| Total queue time (`max_queue_seconds`) | default 120 s |
| Name (command, melody, sound) | `[a-z0-9_-]`, 1–32 chars, must not start with `-` |
| Import file | max 1 MB, max 200 melodies per bundle |
| Library files | max 1000 melodies and 1000 sounds; excess ignored with a warning |
| Voice macro-knobs (`tweaks`) | 0–100, known keys only; missing key = default |

Out-of-range values: user data is repaired with a warning (clamp), imports
are rejected with a clear error. Never panic on a bad file.

## 3. CLI

There are no reserved names, so **every management command is a flag**
(starts with `-`). Every bare argument is a name to play.

**Name resolution:** user command first, then user melody, then factory
melody.

| Call | Action |
| --- | --- |
| `not` (no args) | Prints user commands, one per line: `name`, or `name – [missing melody 'x']` for broken ones. Exit 0. |
| `not done` | Queues the command and returns immediately. **Silence on success.** |
| `not done question` | Several names = several queue entries in that order. |
| `--repeat N`, `--gap MS`, `--volume 0..1` | Per-call overrides (chain: melody ← command ← flag). |
| `--wait` | Waits until the entry has fully played (with repeats). |
| `--stop` | Clears the queue and silences the current sound (~20 ms fade-out). |
| `--tui` | Runs the TUI in the foreground in the current terminal (blocks until exit). Create uses the studio view on terminals 100×28 and larger, the classic view below that. |
| `--render NAME --output file.wav` | Renders a melody to WAV without playing. |
| `--export [NAME...] --output file.json` | Exports melodies to a bundle (no names: all user melodies). |
| `--import file.json [--overwrite]` | Imports a file (melody, sound or bundle, by its `format` field). Name collisions get `_2`, `_3` suffixes unless `--overwrite`. Importing melodies adds same-named commands when the name is free. |
| `--data-dir DIR` | Uses the given data directory (`NOT_DATA_DIR` does the same; the flag wins). |
| `--config-path`, `--list-json`, `--help`, `--version` | Helpers (`--config-path` prints resolved paths). |

The CLI has no flags for adding or removing commands and sounds; the TUI
does that.

**Errors** (stderr, short English message so an agent knows what to do):

- Unknown name: `unknown command or melody 'foo'. available: done, error, question, …` (the user command names), exit **1**.
- Command without a melody: `command 'x' points to missing melody 'y'`, exit **1**.
- Bad argument or usage: exit **1**.
- No audio device or the daemon failed to start: exit **2** (`audio device unavailable`).
- Corrupt `config.json`: exit **3** (message with the file path and error location; the file is not overwritten).
- Queue full: sound skipped, warning on stderr, exit **0**.

The binary is named `not` (a single `[[bin]]`). In the **fish** shell `not`
is a builtin command, so the README documents the workaround
(`command not ...`). If the data directory does not exist, the first call
(CLI or TUI) creates it with the default command set (§9), so `not start`
works right after install.

## 4. Daemon and protocol

**Model:** a short-lived daemon in the same binary (hidden `--daemon` mode).
The client connects to a local socket. When the daemon is down, the client
starts it detached from the terminal (Windows:
`CREATE_NO_WINDOW | DETACHED_PROCESS`; Linux: a new session via `setsid`),
passing the resolved data directory, then retries with a short backoff
(up to ~2 s).

- **Transport:** the `interprocess` crate (local socket: a Unix socket in
  the data directory; a named pipe on Windows named after the directory).
  Different data directories get separate daemons. A stale socket file
  after a crash is removed and rebound.
- **Single instance:** the socket acts as the lock. When two clients start
  the daemon at once, the second one fails to bind and exits quietly.
- **Protocol:** line-delimited JSON (one line = one message) with a `proto`
  version field. Requests: `ping`, `play {name, repeat?, gap_ms?, volume?,
  wait?}`, `stop`, `shutdown`. Replies: `{ok:true}` or `{ok:false,
  error:"unknown_command", message, available:[…]}`. For `wait` the daemon
  later sends `{event:"finished"}`.
- **Versions:** `ping` returns the program version. On mismatch (after an
  upgrade) the client asks the old daemon to `shutdown` and starts a new
  one.
- **Data:** the daemon reads `config.json` and the needed melodies on every
  `play` (files are small), so TUI edits apply instantly. Files are written
  atomically (temp file + rename).
- **Lifecycle:** the daemon holds an open audio stream (`cpal`), the queue
  and the mixer. After `idle_timeout_s` (default 5 s) with no sounds and no
  clients it exits.
- **Audio:** one output stream for the daemon's lifetime. No device: error
  exit 2. Bluetooth and some cards "fall asleep", so the optional
  `lead_in_ms` setting (default 0) adds silence before the first sound.
- **Volume:** default 100% (`master_volume = 1.0`), i.e. full scale against
  the system volume. The output always passes a soft limiter, since summed
  notes would clip otherwise.

## 5. Queue (smart)

Every call creates an **entry**
`{melody, repeats_left, gap_ms, volume, last_end}`. Entries live until all
repeats have played. Nothing is interrupted by new commands. The exception
is `--stop`.

**Ordering rule: round-robin over entries.**

1. Entries form a cycle in arrival order. A cursor points at the next entry.
2. The scheduler picks the first entry from the cursor that is **ready**
   (its `gap_ms` has passed since its last play) and is not the entry that
   just played. Exception: if it is the only entry with repeats left, it
   plays again after `gap_ms` of silence.
3. After playing: `repeats_left -= 1`, the cursor moves past the entry,
   entries without repeats are removed.
4. A new entry joins at the **end of the current round** (just before the
   cursor), so it never overtakes waiting entries.
5. When no entry is ready, the scheduler waits for the earliest one. Time
   spent playing other entries counts towards their gaps.

**Reference example (unit test):** A×5, B×1, C×5 arriving together →
`A B C A C A C A C A C`. The same entry never plays twice in a row while
another entry is playable.

**Other rules:**

- **Queue limit** (`max_queue`, default 10 entries; entries count, not
  repeats): excess is skipped with a warning. Plus the
  `max_queue_seconds` fuse.
- **Coalescing:** an entry identical (same melody and parameters) to an
  entry already in the queue that has not started yet is skipped. An agent
  in a loop cannot turn `info` into a wall of sound.
- **`--stop`:** clears the whole queue and fades out.
- The scheduler runs on an abstract clock (a `Clock` trait) so it can be
  tested without audio.

## 6. Data model

**Data directory** (`--data-dir`, then `NOT_DATA_DIR`, then the
`directories` crate, e.g. `~/.config/not`):

```
<data-dir>/
  config.json       // settings + commands
  melodies/*.json   // user melodies (file name = melody name)
  sounds/*.json     // user sounds (file name = sound name)
  daemon.sock       // daemon socket (on Windows a pipe named after the dir)
```

**`config.json`:**

```json
{
  "version": 2,
  "settings": {
    "master_volume": 1.0,
    "max_queue": 10,
    "max_queue_seconds": 120,
    "idle_timeout_s": 5,
    "lead_in_ms": 0
  },
  "commands": {
    "done": { "melody": "done-a" },
    "error": { "melody": "error-a", "repeat": { "count": 3, "gap_ms": 200 }, "volume": 0.9 }
  }
}
```

**Melody** (`melodies/<name>.json`):

```json
{
  "format": "not-melody",
  "version": 2,
  "description": "Something needs attention",
  "tempo": 140,
  "volume": 1.0,
  "repeat": { "count": 2, "gap_ms": 300 },
  "kit": {
    "grid": [3, 4],
    "pads": [
      { "instrument": "blip", "note": 57 },
      { "instrument": "blip", "note": 60, "tweaks": { "brightness": 70, "decay": 40 } }
    ]
  },
  "events": [
    { "start": 0,  "len": 24, "pad": 1 },
    { "start": 48, "len": 48, "pad": 0 }
  ],
  "tracks_shown": 4,
  "track_meta": [
    { "label": "lead" }, { "color": 7 }, {}, {}, {}, {}
  ]
}
```

(A real file has exactly `rows × cols` kit entries; shortened here.)

**Sound** (`sounds/<name>.json`):
`{ "format": "not-sound", "version": 2, "instrument": "blip", "note": 96,
"tweaks": { "decay": 80 } }`.

- **The object name is the file name** without `.json`; any name field in
  the file is ignored. Bundle entries carry their names.
- **Copy, not reference:** a melody stores its own copy of the kit (voice
  set). Libraries are palettes to copy from, so sharing never breaks saved
  songs, and exporting a melody is a single file.
- **Time in ticks:** 96 ticks per quarter note (1/16 = 24 ticks). Tempo
  changes rescale the melody without rewriting events. `start` and `len`
  are ticks, `pad` is the voice index in the kit (0–11, the field keeps its
  historic name).
- **Notes:** MIDI numbers (60 = C4). Each instrument has an allowed range;
  values outside are clamped — except on voices with a custom `voice`
  block, which play the full MIDI range (the instrument id is only a
  fallback label then).
- **Macro-knobs (`tweaks`, optional):** `level` (voice loudness, default
  100), `brightness`, `decay`, `detune`, `grit`, `pan` (default 50) and
  `reso` (default 0). Range 0–100; a missing key means the default.
  Unknown keys are ignored with a warning, out-of-range values clamped.
- **Custom voice (`voice`, optional, format v2):** a pad or sound may embed
  a full `LayeredVoice` (`main` params + optional `sub` layer). Missing keys
  fall back to engine defaults, so hand-written files stay sparse; when the
  field is absent the pad renders the baked-in instrument. Tweaks apply on
  top either way. Sounds may also carry free-form tuning `notes` (JSON has
  no comments).
- **Layout fields (optional, display-only):** `tracks_shown` (1–6) fixes
  how many step-grid rows open; omit (or 0) to auto-fit the used tracks.
  `track_meta` holds 6 positional slots with `label` (max 16 chars) and
  `color` (palette index); omitted when empty. Grid edits keep rows in
  their slots, so names stay put; only Tracker edits (which reshape the
  music freely) can re-sort voices into new slots.
- **Kit grid** is a parameter (`grid`); the format allows 2×3 … 3×5, while
  the factory and the TUI use 3×4.
- **`version`** field + a migration function. An unknown newer version is
  refused with a message, never overwritten.
- **Note entry** in the step sequencer uses a fixed piano map (`a`–`l`,
  chromatic from the track-octave C); Shift + key only auditions.
  Non-QWERTY layouts work best-effort (v1).

## 7. Audio engine

- **Offline rendering:** `render_melody(body, sample_rate) ->
  Vec<[f32; 2]>` (stereo, so instruments can do a "wide" wow effect). A
  pure function, no I/O. The same function serves the daemon, the TUI
  and WAV export.
- **Determinism:** noise comes from a seeded generator (the seed depends on
  the melody, voice and event). Two renders of the same melody are
  bit-identical.
- **Polyphony:** events may overlap. A note lasts as long as its event
  (`len`), then rings out per the instrument release. Every note has a
  minimal attack and release (a few ms) so there are no clicks.
- **Time cap:** rendering cuts at 15 s per note and 90 s per melody, with a
  fade-out tail.
- **Mixer (cpal):** small and custom. Holds active buffers with positions,
  supports a fast fade-out on `--stop` and a limiter on the output. No
  allocation or locks in the callback (channel or lock-free queue).
  Buffers render when added to the queue, at the device sample rate.
- **Oscillators** are band-limited (PolyBLEP) for square and saw, so high
  notes stay clean.

### Built-in instruments (fixed within a format version)

The user never sees synthesis parameters; they pick an instrument, a note
and at most a few macro-knobs. Each instrument is a parameter structure
(not hardcoded logic), and knobs map onto it in the engine.

| Id | Character | Synthesis idea |
| --- | --- | --- |
| `blip` | short sine blip | sine, fast envelope, bright, dry |
| `bell` | FM bell | FM at ratio 2.4, medium decay, short delay |
| `click` | mechanical tick | noise impulse + short tonal body |
| `kick` | soft 606 kick | pitch-dropping sine + click, sub |
| `hat` | dry 606 hat | bright noise impulse + high square, very short |
| `chirp` | modem chirp | upward glissando, fast vibrato, noise, light bitcrush |
| `static` | data-noise burst | noise + tremolo-gated square, bitcrush |
| `glitch` | digital glitch | narrow square, heavy bitcrush, short pitch drop |
| `square` | bright NES lead | 50% square, bright, light bitcrush |
| `triangle` | soft NES bass | triangle, low filter, sub |
| `snare` | noise snare | triangle + long noise impulse |
| `zap` | arcade laser | saw dropping ~3 octaves in 0.15 s, attack noise |
| `fmbass` | 16-bit FM bass | 1:1 FM with drive, sub, punchy |
| `brass` | FM brass | saw + light FM, fast attack, detune |
| `squelch` | acid blip | square, resonance + cutoff envelope |
| `tick` | bright tick | noise and sine through a highpass |
| `shimmer` | chorus bell | FM + light chorus |
| `pulse` | PWM square | sweeping pulse width |
| `robot` | robotic blip | square + ring modulation |
| `riser` | rising blip | pitch-rising sine |
| `lead` | fat lead | square + octave up |
| `growl` | growling bass | FM + resonance, drive, sub |
| `dub` | dubby triangle | delay with high feedback |
| `crack` | juicy snare | sustained noise |

Every instrument gets a subtle stereo element (detune or ping-pong delay)
— the cheapest "wow" there is.

## 8. TUI (ratatui + crossterm, dark theme, English)

**Views (separate screens, never one crowded one):** Manager (user commands
and melodies), Create (a focused composing mode, no tree), Library
(read-only factory library), Settings (a modal window), Help (a modal
window with shortcuts, key `?`). Switching: `1` Manager, `2` Create,
`3` Library, `?` Help, F2 Settings, `q` quits (`Q` inside Create, where `q`
sits next to piano keys; with unsaved changes the first `q` only warns and
the second one quits). The bottom status bar always shows contextual hints
and state (unsaved-changes `●`, daemon, audio device).

**Manager (view 1):** two tabs (Tab): Commands and Melodies. Commands: a
table of commands (command, melody, tempo, events, time, override marker
`*`), name filtering (`/`), a waveform preview of the selected command (a
static block-character plot rendered once by the §7 function) and a
playback progress bar with a beat ruler. Actions: Enter edits the melody
(goes to Create), `p` plays a preview, `m` remaps the melody (a browser),
`o` edits command overrides (repeat/gap/volume), `a` adds a command, `d`
duplicates a command, Delete removes a command (the melody file stays).
Melodies: user melodies (edit, duplicate, delete files, export).
`e` exports JSON, `r` exports WAV (a folder picker opens in the launch
folder: Enter/click descends into a subfolder, the top row saves in the
shown folder, then a file name with `<melody>.wav` proposed; an existing
file asks before overwriting), `i` imports (a dialog with a path and a
current-directory hint). Names validate live. Rows select on mouse click,
the wheel scrolls the tables. The factory library lives in the Library
view, not the Manager.

**Step sequencer in Create mode (6 tracks × 16 steps):**

- Each track is one monophonic voice (instrument + knobs); steps are notes,
  rests and ties (`t` extends a note leftwards). The grid is a live view
  of kit + events: every action decompiles the melody at the chosen
  resolution and compiles it back, so tracker edits show immediately.
- Entry: piano keys `a`–`l` audition the gated voice, write a note and
  advance the cursor; Shift + key only auditions. Backspace/Delete clears
  a step, `m` mutes a track (preview only, saved music stays), `z`/`x`
  shifts the track octave, `g` switches the grid 1/16, 1/32, 1/8 (only
  when the music fits).
- The title shows the resolution, beats in view and the voice budget
  (`3/12 voices`, max 12 distinct voices per melody). A note written with
  another track's voice merges into it, and the cursor follows the note
  with a message. Same-voice overlaps are refused with guidance instead of
  stranding the grid on the off-grid screen.
- The grid shows only used tracks: it auto-fits on open, grows on write,
  and the track menu adds/removes rows (never the last track; removing a
  track with notes asks for confirmation and is undoable). New melodies
  start with 4 visible tracks; the count persists in the file
  (`tracks_shown`), so user melodies reopen exactly as left.
- Enter on the grid opens the track voice editor: a list of 24
  instruments, the audition pitch with octave shifts (`-`/`+`,
  `PgDn`/`PgUp`, never written to the steps) and a macro-knob section
  (`k` folds/unfolds): `level`, `brightness`, `decay`, `detune`, `grit`,
  `pan`, `reso` as 0–100 bars (`-`/`+`), changed ones marked `*`, `0`
  resets to default. Every change plays a sample. `l` loads a library
  sound: picking applies it to the track at once and closes the editor.
  `s` saves the voice as a user sound. Closing applies the voice
  to the whole track (one undo step); blockers: notes outside the
  instrument range, or a voice taken by another track. A voice picked for
  an empty track parks until the first note. Tracks remember the loaded
  sound name (shown in the Voice panel and the track menu).
- Whole-melody transpose (`-`/`=` semitone, `_`/`+` octave) with clamping
  to instrument ranges.
- Opening a melody decompiles the music: grid-fitting music opens in
  steps, off-grid (legacy) in the tracker with a message. Empty/new
  melodies always open in steps.
- Track options menu (`p`): instrument, sound (loads a library sound
  straight onto the track), custom name (max 16 chars), accent
  color, octave, mute, per-track clear, add/remove track. Names/colors
  persist in the melody file.

**Tracker (the legacy view for off-grid music, in Create mode):**

- A time-sorted event table with columns: No., time (bars + ms), voice
  (`vox`), instrument (colored), note, length. Snap grid: 1/4, 1/8, 1/16,
  1/32, off (`g` switches). A summary row shows total time and the 90 s
  limit line.
- Shortcuts: `Insert` adds an event at the time cursor, arrows navigate,
  `[`/`]` moves in time by one snap step, `+`/`-` changes length, `,`/`.`
  (or `PgUp`/`PgDn`) changes the voice, Delete removes, Ctrl+D
  duplicates, `v` multi-selects rows (Space plays and stops in every
  view). **Undo/redo** (Ctrl+Z / Ctrl+Y) is mandatory.
- An event cannot pass the 90 s limit or overlap the same voice in the
  same place. The playback cursor highlights current rows.

**Transport and melody fields (Create mode):** ▶/■ (Space), preview loop
(`l`), melody volume, `repeat.count` and `gap_ms` fields, tempo, name
(validated live) and description, Save (Ctrl+S), Duplicate, Delete, Export
(JSON/WAV with the same folder picker as the Manager; WAV renders the open
melody as-is, saved or not), Import, new melody (`N`), rename (`n`), edit description (`D`),
clear all notes (`c`, undoable). Tab cycles steps/tracker/transport focus.
Settings: master volume, `max_queue`, `max_queue_seconds`, `idle_timeout_s`,
`lead_in_ms`. Esc goes back to the Manager.

**Library (view 3):** two sections (Tab): Melodies (220) and Sounds (203),
all read-only. Melody: `u` "Use as…" copies to the user library and adds a
free command. Sound: `u` copies to user sounds, Enter/Space plays a
preview. `t` sends the sound to a track of the open melody (one
visible track loads at once, more tracks open a picker showing each
track's voice and note count). The mouse wheel scrolls the list.

**Studio view (the default Create skin):** a transport bar (clickable
play/stop-with-time, loop toggle, melody name with rename, tempo −/+,
grid switch, volume −/+, save-when-dirty, undo/redo buttons), a DAW clip
grid (step-number header, track rows with names and mute flags, note
blocks with note names, connected ties, playhead, a clickable `[+] add
track` row under the last track) and a bottom drawer with Piano / Voice /
Song / Tracker tabs. Mouse: click paints a note, drag draws/erases, track
headers mute or open the track menu, transport and panels are clickable,
the wheel scrolls list popups. Keyboard stays complete and reuses the
classic bindings. Terminals below 100×28 fall back to the classic view
with classic keys.

**Colors (the "wow" factor):** each of the 24 instruments has its own
color; truecolor with a 16-color ANSI fallback, `NO_COLOR` respected, the
terminal background stays transparent (no forced background). Progress bar
with a beat ruler, playback cursor in the tracker, column playhead in the
steps. The palette must look good on a dark background and suit ratatui
showcase screenshots.

**Small terminals (responsiveness):** minimum 80×24; below that an overlay
says "terminal too small" instead of breaking the layout. Breakpoints:
≥100 columns full layout, 80–99 compact mode (shorter descriptions,
narrower tracker, folded waveform preview). No fixed widths that run off
screen; long texts truncate with `…`. Test at 80×24, 100×30 and 120×40.

**TUI playback** runs on its own engine (its own cpal stream), not through
the daemon, so note audition reacts instantly. Opening a melody prerenders
its voices up front (in a background thread), and a keypress only starts
the ready buffer, gated on release. Goal: audition latency under ~30 ms
(small audio buffers, immediate refresh on key events). Note: with direct
ALSA a second process may fail to get the device. PipeWire and PulseAudio
are fine, so the README says so.

**Windows:** a console subsystem (the CLI must print errors). The TUI runs
in the same console window; Windows Terminal is recommended, on the older
conhost colors drop to 16.

## 9. Factory library

Built into the binary (`include_str!` from
`assets/factory/{melodies,sounds}/*.json`), read-only.

**Melodies (220):** the original 31 agent-category melodies plus retro
game-style packs. The 6 agent categories (`done`, `error`, `question`,
`start`, `step`, `warning`) keep `<category>-<letter>` naming and stay
1–3 s long; each category's `-a` variant is the default sound of the
seeded command. Pack melodies group by filename prefix (`mario-`,
`zelda-`, `megaman-`, …), one prefix per game/style.

**Sounds (203):** single-voice presets for composing, mostly custom
format-v2 voices in the same pack prefixes. Melodies that use them
store their own copy (never a reference).

**Semantic rules** (after a second you hear what happened): rising notes =
connect, start, success; falling = disconnect, shutdown, error; one
repeated tone = alarm, attention; dissonance (tritones, minor seconds) =
warning; a short rising tail = a question. Every category must be
recognizable by rhythm and melody direction, not just timbre.

**First run:** `config.json` gets 6 seeded commands (`start`, `step`,
`done`, `question`, `warning`, `error`), each pointing at its category's
`-a` variant.

## 10. Export and import

- **File formats:** `not-melody` (one melody), `not-sound` (one sound),
  `not-bundle` (a melody pack:
  `{ "format": "not-bundle", "version": 2, "melodies": [ { "name": …, … }
  ] }`). CLI `--export` always writes a bundle; the TUI exports single
  files. `--import` detects the format by the `format` field.
- **Import is distrustful:** schema validation plus every §2 limit,
  unknown instruments rejected or fixed to a safe value with a warning,
  unknown `tweaks` keys rejected with a warning, name collisions solved by
  suffix or `--overwrite`. A bad file must never hang or crash the app.
- **WAV:** `hound`, 16-bit stereo, 44.1 kHz, one melody pass (no repeats),
  with limiter. Available from the TUI (`r` in the Manager or Create: pick
  a folder, then a file name; existing files ask before overwriting) and
  the CLI (`--render`).

## 11. Project structure and dependencies

One crate (lib + bin), `tui` feature on by default.
`cargo install --no-default-features` gives a CLI + daemon build (smaller
binary, no UI).

```
src/
  main.rs      // entry point, CLI / daemon / TUI dispatch
  model/       // Command, Melody, Sound, Settings, validation, migrations, bundle, pattern
  engine/      // oscillators, filters, envelopes, instruments, render, limiter, WAV
  audio/       // cpal stream, mixer
  queue/       // round-robin scheduler, Clock trait
  daemon/      // socket server, protocol, lifecycle
  cli/         // clap, client, error messages
  tui/         // ratatui, views, step sequencer, tracker, voice editor, undo, settings
assets/factory/{melodies,sounds}/*.json
```

**Dependencies:** `cpal`, `serde`, `serde_json`, `clap`, `interprocess`,
`directories`, `hound`, `thiserror`, `ratatui` + `crossterm` (the `tui`
feature). No `rodio` — the mixer is custom. The README notes
`libasound2-dev` for Linux builds. Keys come from
`crossterm::event::KeyCode`, including press and release events (for
gating audition).

## 12. Tests (the agent cannot hear, so tests are its ears)

- **Scheduler:** the A×5, B×1, C×5 → `A B C A C A C A C A C` example on a
  fake clock. Plus: a new entry mid-play, a single entry with a gap, the
  queue limit, coalescing, `--stop`.
- **Render:** no NaN or infinities, peak ≤ 1.0 after the limiter, first and
  last samples near zero (no clicks), length within 25 ms–90 s (a single
  note ≤ 15 s), determinism, no silence (RMS above a threshold) for every
  instrument and every in-range note; extreme knobs (0 and 100) give no
  NaN and no clipping.
- **Data:** JSON round-trips, migrations, value clamping, name validation,
  command mappings (command → user melody → factory resolution), factory
  shadowing, import fuzzing (random and corrupt files never panic).
- **Protocol:** an integration test with a stub mixer: daemon startup, two
  clients at once, a stale daemon version, `--wait`, an unknown name and a
  command without a melody (messages and exit 1).
- **Factory library:** every melody validates and fits in 1–3 s (the test
  blocks adding a bad file); every sound validates.
- **Seed:** first run seeds only commands whose melodies exist in the
  factory; every seeded command must play.
- **Listening tool:** `--render` produces WAVs of all factory melodies,
  and a human listens and steers iterations ("this one sharper, this one
  quieter").
- **TUI:** smoke tests drive keys and mouse through the real `App`
  (classic and studio views): grid painting, voice editing, add/remove
  tracks, save/reload round-trips, popups, small-terminal fallback.

