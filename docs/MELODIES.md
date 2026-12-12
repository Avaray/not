# Writing melodies for `not`

This guide is for AI agents that compose melodies. Follow the taste rules:
melodies that break them get deleted.

The factory library (around 200 melodies and 200 sounds under
`assets/factory/`) is the style reference — browse it before composing.
Sounds are single voices saved as files; melodies combine up to 12 of
them over time.

## Melody JSON

One file = one melody. File name (without `.json`) is the melody name:
`[a-z0-9_-]`, max 32 chars. Time unit is the tick: 96 ticks = one beat,
so a 1/16 note = 24 ticks. Keep melodies short (factory takes 1-3 s,
never over ~10 s). Tempo 60-200. Max 128 events.

```json
{
  "format": "not-melody",
  "version": 2,
  "description": "Blip up pair",
  "tempo": 150,
  "volume": 1.0,
  "repeat": { "count": 1, "gap_ms": 0 },
  "kit": {
    "grid": [3, 4],
    "pads": [
      {"instrument": "blip", "note": 79, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 35, "reso": 0}},
      {"instrument": "blip", "note": 86, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 65, "reso": 0}},
      {"instrument": "blip", "note": 80, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 35, "reso": 0}},
      {"instrument": "blip", "note": 81, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 65, "reso": 0}},
      {"instrument": "blip", "note": 82, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 35, "reso": 0}},
      {"instrument": "blip", "note": 83, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 65, "reso": 0}},
      {"instrument": "blip", "note": 84, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 35, "reso": 0}},
      {"instrument": "blip", "note": 85, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 65, "reso": 0}},
      {"instrument": "blip", "note": 86, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 35, "reso": 0}},
      {"instrument": "blip", "note": 87, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 65, "reso": 0}},
      {"instrument": "blip", "note": 88, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 35, "reso": 0}},
      {"instrument": "blip", "note": 89, "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 65, "reso": 0}}
    ]
  },
  "events": [
    {"start": 0, "len": 24, "pad": 0},
    {"start": 24, "len": 24, "pad": 1}
  ]
}
```

Rules: `grid` is always `[3, 4]` with exactly 12 voice slots (other
sizes are clamped and padded/truncated with a warning, so just use
12). Each voice needs `instrument`, `note` (MIDI number, 60 = C4)
and `tweaks`. Without a custom `voice` block the note is clamped
into the instrument range; voices WITH a custom block play the full
MIDI range (the instrument id is only a fallback label then). Events
point at voices by index. Events of the same voice must not overlap.
Unused slots still need valid filler entries.
Note: the JSON fields are still named `pads`/`pad` for format stability —
in the app these are called voices, and the text below says voices.

The optional `sound` field on a voice is display-only (the name of the
library sound it came from, shown on the track). Omit it in
hand-written files; the app fills it when a sound is loaded.

Step grid: the TUI composes on a 6-track x 16-step grid at 1/8, 1/16
or 1/32 (picked automatically, 1/16 first). A melody opens there
(instead of the legacy tracker) when every event starts and ends on
the 1/32 grid (multiples of 12 ticks), the music fits in 16 steps,
uses at most 6 different voices and 12 different (voice, note) pairs,
and no voice plays two notes at once. The example above meets all of
this.

Optional layout fields (omit them unless you need them):

```json
{
  "tracks_shown": 4,
  "track_meta": [
    {"label": "lead"}, {"color": 7}, {}, {}, {}, {}
  ]
}
```

`tracks_shown` (1-6) fixes how many grid rows the melody opens with;
omit it (or 0) to auto-fit the used tracks — factory files do this.
`track_meta` holds 6 positional slots with an optional `label` (track
name, max 16 chars) and an optional `color` (studio palette index);
empty slots are `{}` and the whole field is omitted when empty. Both
are display-only: slots follow track positions, so heavy edits that
reorder voices can shift names with their slots.

## Custom voices (format v2)

A voice can carry a full synth patch in a sparse `voice` block (only
non-default fields are written). The same block appears in sound files
(`"format": "not-sound"`), which are one voice plus an optional
`notes` string for tuning remarks (JSON has no comments). Example:

```json
{
  "format": "not-sound",
  "version": 2,
  "instrument": "kick",
  "note": 36,
  "tweaks": {"level": 100, "brightness": 50, "decay": 50, "detune": 50, "grit": 50, "pan": 50, "reso": 0},
  "voice": {
    "main": {
      "tone_mix": 0.0,
      "noise_mix": 1.0,
      "noise_decay_ms": 700,
      "noise_kind": "lfsr_long",
      "attack_ms": 1,
      "decay_ms": 700,
      "sustain_level": 0.0,
      "release_ms": 700,
      "cutoff_hz": 150.0,
      "cutoff_env_st": 39.86,
      "cutoff_env_ms": 500,
      "drive": 0.4,
      "crush_bits": 4,
      "mono": true
    }
  },
  "notes": "Bomb: noise LP 1.5k>150 (500) drive .4 E 1/700/0/700 crush 4"
}
```

Rules: `instrument` stays as the fallback id (editor row, label when
the sound name is missing) — pick the closest match. Knob `tweaks`
apply on top of the custom patch either way. An optional `sub` layer
adds a second full voice with its own time offset and level; look at
the factory sounds for working
patches and copy their blocks rather than inventing params from
scratch. Out-of-range params are clamped with a warning, never fatal.

## Instruments

24 instruments. `note` must stay inside the range (unless the voice
has a custom `voice` block — see above).

| Instrument | Notes | Instrument | Notes |
|---|---|---|---|
| blip | 60-108 | tick | 60-108 |
| bell | 60-108 | shimmer | 60-108 |
| click | 60-96 | pulse | 48-108 |
| kick | 24-55 | robot | 48-96 |
| hat | 84-117 | riser | 60-108 |
| chirp | 60-108 | lead | 48-108 |
| static | 48-96 | growl | 24-60 |
| glitch | 60-108 | dub | 36-84 |
| square | 48-108 | crack | 36-84 |
| triangle | 24-72 | zap | 60-108 |
| snare | 36-84 | fmbass | 24-60 |
| brass | 48-96 | squelch | 48-108 |

Most used: Blip, Tick, Shimmer, Riser. Never use Chirp, Dub, Pulse or
Static as the lead voice (see taste rules).

## Knobs (`tweaks`)

All knobs take 0-100. Missing keys fall back to defaults.

| Knob | Default | Effect |
|---|---|---|
| level | 100 | voice loudness |
| brightness | 50 | tone brightness, 50 = neutral |
| decay | 50 | envelope speed + sustain, 0 = short pluck |
| detune | 50 | chorus spread, 50 = neutral |
| grit | 50 | distortion dirt, 50 = neutral |
| pan | 50 | stereo, 50 = center |
| reso | 0 | filter resonance, 0 = off |

## Taste rules

Six agent categories: `start`, `step`, `done`, `question`, `warning`,
`error`. Shapes that survive review:

- `step`: ascending Blip climbs, 2-4 notes, high (72-91), tempo 150-165.
- `start`: short high 2-note up-chirps (Tick 85-95) or 4-note climbs,
  tempo 145-165. Tick is start-only, never use it elsewhere.
- `done`: ascending lines with variety — Brass groove with low bass,
  minimal 2-note Square pair, or Brass arp + bass. Tempo 120-140.
- `question`: stutter and jumps, never smooth climbs. Same-note beeps
  (Click 70x4), alternating pairs (Blip 84-87), big 2-note jumps
  (Riser 84-91), short arps. Tempo 140-150.
- `warning`: 2-note pairs in any direction and any interval (even a
  semitone), plus stacked hits: two notes at the same `start`, e.g. a
  Snare low+high stack or a Blip dyad stabbed 3 times. Tempo 130-150.
- `error`: ALWAYS descending, tempo 120-130. Narrow Robot descends
  (67-65-62) or low legato FmBass triads (down to note 34). FmBass
  owns the deep lows.

Never generate: Chirp leads; smooth stepwise question climbs; Dub or
Static leads for error; 3-note start chirps; 5-note Square step climbs;
composed Brass dones (all were cut); the same motif in several
instruments (only one version survives — pick the best instrument).
Positives live at notes 70-97, errors at 34-70.

## Check your work

Validate strictness and render a preview (name = file stem).
`--import` takes a melody, a sound, or a bundle file:

```sh
NOT_DATA_DIR=/tmp/not-check not --import mymelody.json
NOT_DATA_DIR=/tmp/not-check not --render mymelody -o mymelody.wav
```

Import rejects bad files with the reason. Keep the WAV out of the repo.
