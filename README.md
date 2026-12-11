# 🤖 not - sound notifications for AI agents

**not** is a notification tool for AI agents. It ships a list of sounds prepared for the most common situations in agent work: a task was completed, something failed, or a question needs your answer.

It needs no configuration: the sounds are built in, so you only tell the agent how to use the tool and you start getting sound notifications.

This is useful when the agent runs tasks while you do other things near the computer — you hear the progress and the events that need your attention. No need to keep watching the screen; you walk back to the computer only when a sound tells you to.

If the built-in sounds are not enough, `not` includes a full editor where you create your own: pads, tracker, recording, and macro-knobs in the terminal UI.

Technically, `not` is a command-line tool with a terminal UI, written in Rust. No audio files to manage: every sound is a small JSON melody rendered by a built-in synth, and a background daemon queues overlapping sounds.

- **Built for agents:** silence means success, non-zero exit code means error, `--list-json` for discovery.
- **Zero-config start:** install and play factory sounds by name right away; the 9 starter commands (`info`, `question`, `done`, `warning`, `error`, `connected`, `disconnected`, `startup`, `shutdown`) are seeded automatically once their melodies exist.
- **Background daemon:** queues overlapping sounds, coalesces duplicates, `--stop` silences everything.
- **TUI composer:** pads, tracker, live recording, macro-knobs, presets and a factory library. Works in 80×24.
- **Shareable:** export/import melodies, single sounds and pad presets as JSON.

## Install

```sh
cargo install not
```

Linux needs ALSA headers to compile:

```sh
sudo apt-get install libasound2-dev pkg-config
```

> **fish shell:** `not` is a fish builtin, so this package also installs an identical `notsound` binary. In fish, use `notsound done` (or `command not done`).

## Supported platforms

Release binaries are single portable files: download, `chmod +x` (Linux/macOS), run. No extra assets needed — the factory sounds are embedded in the binary.

| OS | Status | Requirements |
| --- | --- | --- |
| Linux (x86_64) | primary, fully supported | runtime: `libasound2` (present on desktop distros); to compile: `libasound2-dev` + `pkg-config`; PipeWire/PulseAudio recommended so the TUI and daemon can play at once |
| Windows 10/11 (x86_64) | supported | no extra dependencies (uses WASAPI); a bare system may need the Visual C++ Redistributable |
| macOS (arm64 + x86_64) | builds in CI, lightly tested | no extra dependencies (uses CoreAudio) |

Data lives in `~/.config/not` (Linux), `%APPDATA%\not` (Windows) or `~/Library/Application Support/not` (macOS); override with `--data-dir` or `NOT_DATA_DIR`.

## For AI agents: instructions you can paste

Give your agent the block below (e.g. in `AGENTS.md`) so it announces progress with sounds:

```markdown
## Sound notifications (`not`)

`not` plays short notification sounds. I may be away from the screen (another room); sounds tell me what is going on.

Rules:
1. Play a sound with `not <name>`. Silence means success; non-zero exit means error.
2. List available names with `not` (or `not --list-json` for JSON).
3. Play `startup` when starting a long task, `done` when finishing it, `question` when blocked on my answer, `error` when a step fails, `warning` when something looks suspicious but you continue.
4. Use `info` for neutral progress pings, at most a few per task.
5. Add `--wait` when the sound must finish before you continue (right before asking me a question).
6. Run `not --stop` to silence all queued sounds.
7. In fish shell the binary is `notsound` (`not` is a fish builtin).

Never:
- Play more than one sound per step; never spam after every command.
- Ignore a non-zero exit: it means an unknown name — list names and retry.
- Use sounds as the only status report; still write the text summary.
```

Useful flags for scripts: `--wait` (block until the sound finishes), `--stop` (silence the queue), `--repeat N --gap MS`, `--volume 0-1`, `--list-json` (machine-readable list).

> **Note:** the factory library is being rebuilt sound-by-sound. The starter commands above (`done`, `question`, …) are the design target and return with a later batch; until then try `not notify-1` and `not notify-2`.

## Quick start

```sh
not notify-1        # play a factory melody through the daemon
not                 # list your commands
not --tui           # open the composer
not --stop          # silence everything
```

The first run creates `config.json`, seeding a command for every starter melody the factory ships, so everything works before you configure anything. Factory melodies are always playable by name (e.g. `not notify-1`).

## CLI reference

```text
Usage: not [OPTIONS] [NAME]...

Arguments:
  [NAME]...  Command or melody names to play

Options:
      --repeat <REPEAT>     Repeat count for this call (1-10)
      --gap <GAP>           Gap between repeats in ms for this call (0-5000)
      --volume <VOLUME>     Volume for this call (0-1)
      --wait                Wait until the entry has fully played
      --stop                Clear the queue and silence the current sound
      --tui                 Run the terminal interface
      --render <NAME>       Render a melody to WAV without playing it
  -o, --output <FILE>       Output file for --render and --export
      --export [<NAME>...]  Export melodies to an exchange file (no names: all user melodies)
      --import <FILE>       Import an exchange file (melody, sound, preset or bundle)
      --overwrite           Overwrite on name collisions during import
      --data-dir <DIR>      Use this data directory instead of the default
      --config-path         Print resolved data paths and exit
      --list-json           List commands as JSON and exit
```

Names resolve in order: your command → your melody → factory melody. Exit code is 0 on success, 1 on unknown name, unreadable data or daemon failure.

## The TUI

```sh
not --tui
```

Three views, switched with `1`/`2`/`3` or Tab:

1. **Manager** — your commands and melodies: preview, rename, duplicate, delete; Factory tab with built-in sounds to copy (`Use as…`).
2. **Create** — 12 responsive pads, 8 instruments, 5 macro-knobs (`level`, `brightness`, `decay`, `detune`, `grit`), step tracker, REC with metronome, mood and transpose.
3. **Settings** — audio device, volume, queue limits, key map.

Press `?` for the key cheat-sheet. The layout adapts to small terminals (compact mode below ~100×30, minimum usable 80×24). Mouse clicks work on pads and tracker cells.

## Data location

All data lives in one directory:

- default: `~/.config/not` (Linux), `%APPDATA%\not` (Windows), `~/Library/Application Support/not` (macOS),
- override with `--data-dir <DIR>` or the `NOT_DATA_DIR` environment variable (the flag wins).

Layout: `config.json` (settings + your commands), `melodies/`, `sounds/`, `presets/`. File name (without extension) is the object name. Run `not --config-path` to see the resolved paths.

## Factory library and sharing

The binary embeds a factory library that grows in small reviewed batches: batch 1 is the Nothing Phone style palette (2 melodies, 8 sounds, preset `nothing`); batch 2 is Classic NES chiptune (melodies `nes-coin`, `nes-win`, `nes-lose`, sounds `square`, `triangle`, `snare`, preset `nes`); batch 3 is mechanical arcade (melodies `arc-coin`, `arc-alert`, `arc-win`, `arc-boom`, sound `zap`, preset `arcade`); batch 4 is 16-bit FM (melodies `fm-ring`, `fm-win`, `fm-lose`, sounds `fmbass`, `brass`, preset `fm16`). Two showcase presets use the newest engine features: `nothing-new` (resonant, chorus, PWM, ring-mod and riser instruments in stereo) and `retro-new` (octave lead, growling FM bass, dub delay, sustained snare). Your files shadow factory entries of the same name; nothing is ever modified in place — TUI copies factory objects into your library first ("copy semantics").

Share single files (they are plain JSON) or bundles:

```sh
not --export done warning -o greetings.json   # export melodies
not --import greetings.json                   # import (melody, sound, preset or bundle)
not --render done -o done.wav                 # render any melody to WAV
```

## Audio notes (Linux)

- With PipeWire or PulseAudio, the TUI and the daemon can play at the same time.
- With bare ALSA (`hw:` device), only one process can open the device: if the daemon holds it, TUI playback fails with a device-busy error. Prefer PipeWire/PulseAudio, or stop the daemon while composing.

## Building from source

```sh
cargo build --release          # full build with TUI (default)
cargo build --release --no-default-features   # headless: daemon + CLI only
cargo test
```

## License

MIT. See [LICENSE](LICENSE).
