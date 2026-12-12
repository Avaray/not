# 🔔 not

**not** is a notification tool for [AI agents](https://en.wikipedia.org/wiki/AI_agent). It ships a list of sounds prepared for the most common situations in agent work: a task was completed, something failed, or a question needs your answer.

It needs no configuration: the sounds are built in, so you only tell the agent how to use the tool and you start getting sound notifications.

This is useful when the agent runs tasks while you do other things near the computer — you hear the progress and the events that need your attention. No need to keep watching the screen; you walk back to the computer only when a sound tells you to.

If the built-in sounds are not enough, `not` includes a full editor where you create your own: a step sequencer, a tracker, and a track voice editor with macro-knobs in the terminal UI.

![](/docs/images/screenshot.png)

Technically, `not` is a [command-line tool](https://en.wikipedia.org/wiki/Command-line_interface) with a [terminal UI](https://en.wikipedia.org/wiki/Text-based_user_interface), written in [Rust](https://rust-lang.org/). No audio files to manage: every sound is a small [JSON](https://en.wikipedia.org/wiki/JSON) melody rendered by a built-in synth, and a background daemon queues overlapping sounds.

- **Built for agents:** silence means success, non-zero exit code means error, `--list-json` for discovery.
- **Zero-config start:** install and play factory sounds by name right away; the 6 starter commands (`start`, `step`, `done`, `question`, `warning`, `error`) are seeded automatically.
- **Background daemon:** queues overlapping sounds, coalesces duplicates, `--stop` silences everything.
- **TUI composer:** step sequencer, tracker, track voice editor with macro-knobs and a factory library. Works in 80×24.
- **Shareable:** export/import melodies and single sounds as JSON.

## Install

Download a ready binary from [GitHub Releases](https://github.com/Avaray/not/releases) (`not-linux-amd64`, `not-macos-arm64`, `not-macos-amd64`, `not-windows-amd64.exe`), `chmod +x` on Linux/macOS, run — or install from source:

```sh
cargo install not
```

Linux needs ALSA headers to compile:

```sh
sudo apt-get install libasound2-dev pkg-config
```

> **fish shell:** `not` is a fish builtin (it negates exit statuses), so a bare `not done` never reaches this tool. In fish, run `command not done` — or add `abbr --add not command not` to your `config.fish` to keep typing `not`.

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

`not` is a command you can use to notify me with sound signals about individual stages of your work. I may be away from the screen (another room); sounds tell me what is going on.

To play a notification, pass the right sound name to the tool, e.g. `not done` when you finish a task. Silence means success.

Rules:
1. Play `start` when starting a long task, `done` when finishing it.
2. Play `step` when finishing one stage of a longer task, at most a few per task.
3. Play `question` when asking me something (add `--wait` so the sound finishes before you continue).
4. Play `error` when you hit a real problem, `warning` when something looks suspicious but you continue.
5. Run `not --stop` to silence all queued sounds.
6. In fish shell run `command not <name>` instead of `not <name>` (`not` is a fish builtin).

Never:
- Play more than one sound per step; never spam after every command.
- Ignore a non-zero exit: it means that sound does not exist — run `not` (or `not --list-json` for JSON) to list available sounds, then retry.
- Use sounds as the only status report; still write the text summary.
```

Useful flags for scripts: `--wait` (block until the sound finishes), `--stop` (silence the queue), `--repeat N --gap MS`, `--volume 0-1`, `--list-json` (machine-readable list).

## Quick start

```sh
not done            # play a starter command through the daemon
not                 # list your commands
not --tui           # open the composer
not --stop          # silence everything
```

The first run creates `config.json`, seeding a command for every starter melody the factory ships, so everything works before you configure anything. Factory melodies are always playable by name (e.g. `not done-a`).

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
      --import <FILE>       Import an exchange file (melody, sound or bundle)
      --overwrite           Overwrite on name collisions during import
      --data-dir <DIR>      Use this data directory instead of the default
      --config-path         Print resolved data paths and exit
      --list-json           List commands as JSON and exit
```

Names resolve in order: your command → your melody → factory melody. Exit code is 0 on success, 1 on unknown name or bad usage, 2 when audio is unavailable, 3 on corrupt `config.json`.

## The TUI

```sh
not --tui
```

Three views, switched with `1`/`2`/`3`, plus popups for settings (`F2`) and help (`?`):

1. **Manager** — your commands and melodies: preview, remap, rename, duplicate, delete, export/import.
2. **Create** — a DAW-style studio: a clickable transport bar, a 6-track × 16-step clip grid with piano-key entry (`a`–`l`), ties, mutes, per-track octave and grid resolution (`g`), and Piano / Voice / Song / Tracker panels. `Enter` opens the track voice editor (24 instruments, 7 macro-knobs, load/save sounds). Off-grid legacy melodies open in the Tracker panel instead. Click to paint notes, drag to draw/erase; the keyboard stays complete.
3. **Library** — the read-only factory library: preview and copy melodies and sounds into your library.

Press `?` for the key cheat-sheet. The layout adapts to small terminals (compact mode below 100 columns, minimum usable 80×24). Terminals below 100×28 show the classic Create view with classic keys instead of the studio.

## Data location

All data lives in one directory:

- default: `~/.config/not` (Linux), `%APPDATA%\not` (Windows), `~/Library/Application Support/not` (macOS),
- override with `--data-dir <DIR>` or the `NOT_DATA_DIR` environment variable (the flag wins).

Layout: `config.json` (settings + your commands), `melodies/`, `sounds/`. File name (without extension) is the object name. Run `not --config-path` to see the resolved paths.

## Factory library and sharing

The binary embeds a factory library of 31 reviewed melodies in 6 agent categories (`done` a–c, `error` a–d, `question` a–g, `start` a–e, `step` a–d, `warning` a–h); each category's `-a` melody is the seeded default for that starter command. 14 factory sounds cover the classic instruments for composing your own. Your files shadow factory entries of the same name; nothing is ever modified in place — TUI copies factory objects into your library first ("copy semantics").

Share single files (they are plain JSON) or bundles:

```sh
not --export done warning -o greetings.json   # export melodies
not --import greetings.json                   # import (melody, sound or bundle)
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

This project is licensed under the [MIT](LICENSE) License.
