# Writing melodies for `not`

This guide is for AI agents that compose melodies and retro game sounds.
Follow the taste rules: melodies that break them get deleted.

The factory library (around 200 melodies and 200 sounds under
`assets/factory/`) is the style reference — browse it before composing.
Sounds are single voices saved as files; melodies combine up to 12 of
them over time. The second half of this file is the full retro
sound-design reference (sets, recipes, translation tables).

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

---

# Retro sound design

## What to expect

| Set | Inspiration | Original hardware | How close you get |
|---|---|---|---|
| A. 8-bit | Super Mario, the first Zelda (NES) | 2 pulse channels, triangle, noise, DPCM samples | very close |
| B. Handheld | Pokémon on GBA | 4 Game Boy channels + 2 PCM sample channels | good vibe |
| C. 32-bit JRPG | Final Fantasy VII–IX (PS1) | 24 sampled voices (ADPCM), hardware reverb | vibe, not a copy |
| D. Fantasy adventure | later Zelda entries | mostly samples | vibe, not a copy |

Start with set A, it maps to the engine almost 1:1. A set is three
things: **presets**, **shared effect settings** and **arrangement
rules**. Presets alone are not enough. All jingles below are original,
in the spirit of the era — nothing is transcribed from games, and no
preset value was extracted from game data. Treat every value as a
starting point for tuning by ear.

## Engine mechanics for authors

Three rules buy more than parameter values alone:

1. **Layers.** If two events can sound at once, define an instrument
   as a list: preset + time offset + note + level. That works around
   most limitations with no DSP changes. In a melody file a layer is a
   second simultaneous event; in a voice it is the `sub` block.
2. **The noise envelope multiplies the main one**, so noise can be
   shorter than the tone but never longer. That is why a proper snare
   needs two layers (tone + noise).
3. **In drums use sustain 0 and release ≈ decay**, so event length
   never changes the sound.

**Notation:** ADSR is A (ms) / D (ms) / S (level) / R (ms). Cutoff in
Hz, resonance as Q, FM index in radians. Levels and reverb are on a
0–1 scale. PW is the square pulse width (fixed unless a sweep is
noted). Values are starting points for tuning by ear.

## Recipe notation

| Code | Meaning |
|---|---|
| `sq12 sq25 sq50` | square wave with that pulse width |
| `tri saw sin noise` | oscillator or noise only |
| `KS 900` | Karplus-Strong (`karplus: true`), ring time about 900 ms |
| `FM r1 i3` | modulator ratio 1, index 3 |
| `E 1/120/0.6/20` | attack ms / decay ms / sustain level / release ms |
| `LP 3k>300 (200)` | low-pass starts at 3 kHz and decays to 300 Hz in 200 ms |
| `drop 12/40` | starts 12 semitones above, falls to the note in 40 ms |
| `rise 12/150` | starts 12 semitones below, climbs to the note in 150 ms |
| `vib 6/0.2/200` | vibrato 6 Hz, ±0.2 semitone, starts after 200 ms |
| `crush 4` | bitcrusher at 4 bits |
| `rev .3` `cho` `dly 230` `trem 5` | reverb mix, chorus, delay in ms, tremolo in Hz |
| `st` | stereo detune |

`+` means mix in the same voice. `Layer:` means a second simultaneous
event.

## Original test phrases

Play every preset with its phrase (all original sequences):

| ID | Notes | Timing |
|---|---|---|
| T1 lead | D5 F5 G5 C6 A5 G5 | 200 ms each, last 600 ms |
| T2 bass | D2 D2 D3 D2 C2 C2 G2 C3 | 150 ms each |
| T3 arpeggio | D4 F4 A4 C5, four times | 40 ms each |
| T4 chords | (D3 A3 F4), then (A#2 F3 D4) | 1500 ms each |
| T5 plucks | D3 A3 C4 F4 A4 C5 | 110 ms each |
| T6 bells | A5 E6 D6 G5 | 350 ms each |
| T7 drums | 16 steps: kick 1, 9, 11; snare 5, 13; hat on odd steps | 125 ms per step |
| H hold | D3 | 1800 ms |

## Recipe value translation (measured, sample rate 44100)

Recipe values are true physical units; the engine needs authoring-time
translation for two of them.

FM index: recipes state radians; the engine applies index × 0.1 cycle
(0.628 rad/unit), so recipe values are scaled ×1.59 at authoring time
(confirmed by ear against a Chowning bell).

One-pole filter cutoffs warp upward; recipe (true Hz) values translate
to these nominals (actual −3dB in parentheses):

| Recipe | LP nominal | Recipe | HP nominal |
|---|---|---|---|
| 150 | 150.0 | 500 | 466.6 |
| 500 | 499.8 | 800 | 717.4 |
| 1500 | 1494.3 | 1500 | 1231.3 |
| 2000 | 1986.6 | 2000 | 1546.6 |
| 3000 | 2955.3 | 4000 | 2490.6 |
| 8000 | 7247.6 | 7000 | 3311.2 |
| 9000 | 7962.1 | 8000 | 3488.9 |
| open | 15000 | | |

Nominal HP above ~4.5k never reaches −3dB (passes only a Nyquist
sliver), so high recipe HP values MUST be translated, never used raw.
LP filter sweeps (`3k>500 (150)`): base = translated end,
`cutoff_env_st` = 12·log2(start/end) from true values,
`cutoff_env_ms` = recipe time.

Karplus-Strong ring time to −40dB vs damping (measured at 220 Hz;
scales roughly 1/f, so higher notes ring shorter — physical, keep it):

| Ring | Damping | Ring | Damping |
|---|---|---|---|
| 250 ms | 0.935 | 900 ms | 0.983 |
| 350 ms | 0.952 | 1200 ms | 0.987 |
| 700 ms | 0.978 | 2000 ms | 0.9925 |

KS presets need sustain 1.0 and release ≈ ring time (notes are short).

## Grid timing cookbook

Steps: 1/8, 1/16, 1/32; tempo 60–200 (integer). Common exact fits:

| ms | grid |
|---|---|
| 200 | 1/8 @150 |
| 150 | 1/16 @100 |
| 125 | 1/16 @120 |
| 120 | 1/16 @125 |
| 110 | 1/16 @136 (≈110.3) |
| 90 | 1/16 @167 (≈89.8) |
| 80 | 1/16 @188 (≈79.8) |
| 60 | 1/32 @125 |
| 45 | 1/32 @167 (≈44.9) |
| 40 | 1/32 @188 (≈39.9) |

No exact fit → tracker melody with exact tick timing (e.g. 33 ms arp
at tempo 170 = 9 ticks), noted in the description. With S=0 and decay
shorter than the step, gating a hit to the full step sounds identical.

## Pack authoring rules

Packs are themed preset sets (one game/style each) plus playable
melodies. Files live flat in `assets/factory/sounds` and
`assets/factory/melodies`; the pack is the filename prefix (`mario-`,
`zelda-`, `megaman-`, …).

- Sounds carry the preset (`voice` with full params + `notes` citing
  the recipe). Melodies are self-contained copies for notification use
  and exact-timing audition — commands can only play melodies.
- All chip-pack voices are `mono: true`, no reverb/chorus/detune.
- Hats use short (metallic) LFSR, snares/booms long LFSR, both clocked
  per-sample (`noise_rate_hz: 0`) until auditioned otherwise.
- Echo voices are second pads in the same melody: same voice, `level`
  24–28 (≈0.3–0.35×), events offset by the echo time.
- Single-note effects still get a melody file (exact gate length), so
  every preset is playable as a notification.
- Guesses (values the recipe omits) go in the sound `notes` and are
  listed in the pack report for the audition.

---

## A. 8-bit (NES style)

**Shared:** mono, centered pan, no reverb, chorus or stereo detune. LP
wide open (at least 12 kHz) unless a recipe says otherwise.

**Trick:** the bitcrusher sits after the envelope, so it quantizes the
ring-out too. At 4–5 bits you get stair-stepped loudness like on the
console.

| Preset | Recipe |
|---|---|
| Lead | square PW 25%, ADSR 1/120/0.6/20, 6 Hz vibrato ±0.2 st after 200 ms, 5-bit crush |
| Harmony | square PW 12.5%, ADSR 1/80/0.4/20, level 0.6 of the lead |
| Bass | triangle, ADSR 1/1/1/5, 4-bit crush |
| Kick | triangle A1, drop +24 st over 40 ms, ADSR 1/90/0/90 |
| Snare | noise only, HP 500 Hz, LP 8 kHz, ADSR 1/110/0/110, 4-bit crush |
| Hat | noise only, HP 7 kHz, ADSR 1/30/0/30 |

### Effects

| Effect | Sound | Notes |
|---|---|---|
| Jump | PW 25%, rise from −12 st over 150 ms, ADSR 1/200/0/200 | A4 |
| Point | PW 50% | G5 (60 ms), then D6 (300 ms) |
| Power-up | PW 25% | D4 A4 E5 D5 A5 E6, every 45 ms |
| Damage | PW 50% + noise 0.4, drop +12 st over 200 ms | C3 |
| Shot | PW 12.5%, drop +36 st over 120 ms | C4 |
| Explosion | noise, LP with envelope 3 kHz → 200 Hz, D 600 ms, 4-bit crush | any |
| Cursor | PW 12.5%, D 30 ms | A5 |

### Arrangement rules

- At most 4 voices at once: lead, harmony, bass, drums.
- Play chords as arpeggios, 30–50 ms notes.
- A sound effect briefly "steals" one channel from the music.
- Do echo with a second pulse channel: the same melody, later and
  quieter.

---

## B. Handheld (GBA style)

**Character:** a cheap-sounding "pocket orchestra" plus Game Boy
squares.

**Shared (in every preset):** 8-bit crush, downsampling to about
13 kHz (`crush_rate_hz`), LP at most 7 kHz, short reverb 0.12.

| Preset | Recipe |
|---|---|
| Trumpet | sine, FM ratio 1, index 2.5, ADSR 20/150/0.8/80, rise from −0.5 st over 30 ms, 5.5 Hz vibrato after 250 ms |
| Flute | triangle, noise 0.05, LP 4 kHz, ADSR 40/100/0.85/100, vibrato after 300 ms |
| Strings | 2× saw with stereo detune, LP 4 kHz, ADSR 70/200/0.8/200 |
| Pizzicato | Karplus-Strong, ring-out about 250 ms, LP 3 kHz |
| Bells | sine, FM ratio 3.5, index 1.5, ADSR 1/600/0/600 |
| PSG pulse | square PW 12.5%, ADSR 1/100/0.5/30, doubles the melody at level 0.4 |
| Bass | sine, FM ratio 1, index 2, LP 2 kHz, ADSR 2/200/0.5/50 |
| Drums | 909 kick (D 180 ms), snare (D 130 ms), closed hat (D 40 ms) — see Drums below |

### Effects

| Effect | Sound | Notes |
|---|---|---|
| Creature cry | PW 25%, FM ratio 1.5, index 3, drop +7 st over 250 ms, 18 Hz vibrato ±1 st, ADSR 5/300/0/100 | C3–C6 |
| Impact hit | noise LP 2.5 kHz (D 120 ms) + sine with drop +12 st | C2 |
| Confirm | PW 50% | C6, E6, 50 ms each |

Creature voices can be generated procedurally: randomize note, ratio,
index and drop depth from a fixed seed. Every species then gets its own
reproducible voice.

---

## C. 32-bit JRPG (PS1 style)

**Character:** orchestra, lots of space, gentle top end.

**Shared:** LP at most 10 kHz, the same reverb settings in every
preset (about 0.3, less on bass and drums), wide panorama, long
releases.

| Preset | Recipe |
|---|---|
| Harp | Karplus-Strong, 2 s ring-out, LP 5 kHz, reverb 0.35 |
| Strings | 2× saw with stereo detune, chorus, LP 3 kHz, HP 150 Hz, ADSR 350/500/0.8/1200 |
| "Aah" choir | two saw layers: LP 750 Hz and 1150 Hz, both Q 5 and keytrack 0; HP 300 Hz, chorus, 5 Hz vibrato, ADSR 300/300/0.85/900 |
| Oboe | square PW 15%, LP 3 kHz Q 2, HP 400 Hz, ADSR 40/100/0.8/150, vibrato after 300 ms |
| Horn | sine, FM ratio 1, index 1.5, LP 1.8 kHz, ADSR 90/300/0.7/300 |
| Piano | FM ratio 1, index 1.8, ADSR 2/2000/0/300 + Karplus-Strong layer at 0.4 |
| Celesta / crystal | sine, FM ratio 4, index 0.6, ADSR 1/1500/0/1500, reverb 0.45 |
| Timpani | sine D2, drop +2 st over 60 ms, D 900 ms, LP 600 Hz, short noise; second layer a fifth up at 0.35 |
| Soft bass | triangle + sub, LP 800 Hz, ADSR 10/300/0.7/200 |
| Industrial bass | saw, drive 0.5, LP 500 Hz → 2 kHz, Q 4 |
| Industrial metal | sine, FM ratio 1.41, index 8, D 200 ms, 8-bit crush |

Resonance with keytrack 0 fakes a formant in the choir: a fixed band
boost like in the human voice. Piano and choir will be the weakest
approximations.

**Harp arpeggio example** (every 110 ms): D3 A3 C4 F4 A4 C5, then A#2
F3 A3 D4 F4 A4.

---

## D. Fantasy adventure

For the vibe of the first, 8-bit Zelda use set A. This set aims at a
warmer, "forest" sound.

| Preset | Recipe |
|---|---|
| Ocarina | sine, noise 0.03, LP 5 kHz, ADSR 40/100/0.9/150, 5 Hz vibrato ±0.2 st after 250 ms, 30 ms glide, reverb 0.3; range A4–F6 |
| Harp, horn, strings, celesta | as in set C |

### Effects

| Effect | Sound | Notes |
|---|---|---|
| Secret discovered | celesta | C5 D5 G5 C6 D6 every 90 ms, last one 800 ms |
| Item fanfare | horn + strings | F4 C5 A#4 every 150 ms, then F5 900 ms |
| Magic sparkle | celesta + 180 ms delay | D5 G5 A5 D6 G6 every 60 ms |
| Gem pickup | celesta, short | D6, F#6, 40 ms each |
| Sword slash | noise, HP 500 Hz, LP 6 kHz → 800 Hz, ADSR 30/150/0/150 | any |
| Low health | PW 50%, 80 ms | A5 every 500 ms |

## Drums

Starting points for tuning by ear (set B uses the 909 kick, snare and
hat with its own decays):

- **808 kick:** sine, G1 (49 Hz). Pitch drop +12 st over 15 ms. D
  700 ms, LP 500 Hz, drive 0.15.
- **909 kick:** sine or triangle, A1 (55 Hz). Drop +30 st over 40 ms,
  D 300 ms. Noise click (5 ms decay, level 0.15) with LP at 8 kHz or
  higher. Drive 0.4, which also subjectively lengthens the tail.
- **Snare (tone : noise ≈ 40 : 60):** tone: triangle F#3 (185 Hz),
  drop +6 st over 20 ms, D 110 ms. Noise: HP 1.8 kHz, LP 9 kHz, D
  180 ms. 80s "gated snare": an extra noise layer with high sustain,
  250 ms event, R 10 ms.
- **Clap:** noise only, HP 900 Hz, LP 3 kHz. Events at 0/10/20/30 ms:
  three with D 8 ms, the last with D 180 ms. If it sounds
  comb-filtered, give each hit a different seed.
- **Plain hat:** noise, HP 8 kHz, resonant LP 11 kHz with Q 2. Closed
  D 45 ms, open D 400 ms. Choke the open hat on the next closed hit.
- **808 hat:** six square layers: 205, 304, 370, 523, 540 and 800 Hz,
  then HP around 7 kHz. Filters are linear, so filtering the layers
  separately equals filtering the sum. The HP needs at least
  12 dB/oct; a one-pole HP gives a buzzing chord — then try everything
  3 octaves up.
- **808 cowbell:** squares at 540 and 800 Hz (C#5 −45 cents, G5 +35).
  HP 500 Hz, LP 2.5 kHz, D 300 ms.

---

## 1. Super Mario Bros. (NES, 1985)
Chip: two pulse channels, one triangle, one noise, one sample channel. Mono.

| Sound | Settings | Play |
|---|---|---|
| Bouncy lead | sq50, E 1/90/0.4/20, crush 5 | T1 |
| Harmony | sq25, E 1/80/0.4/20, level .6 | T1 one octave down |
| Triangle bass | tri, E 1/1/1/5, crush 4 | T2 |
| Chip snare | noise, HP 500, LP 8k, E 1/110/0/110, crush 4 | T7 |
| Chip hat | noise, HP 7k, E 1/30/0/30 | T7 |
| Jump | sq25, rise 12/150, E 1/200/0/200 | A4 |
| Pickup | sq50, E 1/300/0/60 | G5 (60 ms), D6 (300 ms) |
| Power-up | sq25, E 1/45/0.5/10 | D4 A4 E5 D5 A5 E6, 45 ms |
| Bonus life | sq12, E 1/80/0.6/20 | A4 B4 F#5 E5 B5, 80 ms |
| Ceiling bump | tri, drop 7/60, E 1/80/0/80 | E2 |
| Block break | noise, LP 3k>500 (150), E 1/180/0/180, crush 4 | any |
| Small projectile | sq12, rise 19/60, E 1/70/0/70 | G5 |
| Stomp | sq50 + noise .3, drop 10/50, E 1/70/0/70 | G3 |
| Warp | sq25, drop 12/60, E 1/70/0/70 | A3 three times, 80 ms |
| Fail | sq50, E 2/160/0.5/40 | A4 F4 D4 A#3, 180 ms |

## 2. The Legend of Zelda (NES, 1986)
The Japanese original ran on the Famicom Disk System, which added a wavetable channel.

| Sound | Settings | Play |
|---|---|---|
| Heroic lead | sq50, E 5/100/0.8/40, vib 6/0.2/250 | T1 |
| Echo voice | sq25, level .35, 120 ms late | T1 |
| Dungeon arpeggio | sq12, E 1/60/0.3/10 | T3 at 90 ms |
| March bass | tri, crush 4 | T2 |
| Blade swing | noise, HP 1.5k, LP 9k>2k (120), E 10/110/0/100 | any |
| Blade beam | sq25, vib 25/2/0, E 1/300/0/100 | C6 |
| Bomb | noise, LP 1.5k>150 (500), drive .4, E 1/700/0/700, crush 4 | any |
| Small gem | sq50, E 1/40/0/40 | D6 F#6, 40 ms |
| Low health | sq50, E 1/80/0/20 | A5 every 500 ms |
| Secret found | sq25, E 1/90/0.6/30 | C5 D5 G5 C6 D6, 90 ms |
| Stairs | noise, LP 2k, E 1/60/0/60 | 4 hits, 130 ms |
| Enemy hit | sq50, drop 5/40, E 1/60/0/60 | D4 |

## 3. Mega Man 2 (NES)
Same chip. The style leans on fast arpeggios, echo and vibrato.

| Sound | Settings | Play |
|---|---|---|
| Driving lead | sq25, E 1/150/0.7/20, vib 7/0.25/180 | T1 at 120 ms |
| Lead echo | same, level .3, 180 ms late | T1 |
| Arpeggio chords | sq12, E 1/30/0.6/5 | T3 at 33 ms |
| Octave bass | tri, E 1/90/0.8/5 | D2 D3 alternating, 110 ms |
| Triangle tom | tri, drop 19/90, E 1/120/0/120 | A2 G2 E2 |
| Tight snare | noise, HP 800, E 1/90/0/90, crush 4 | T7 |
| Tick hat | noise, HP 8k, E 1/25/0/25 | T7 |
| Arm cannon | sq50, drop 24/70, E 1/90/0/90 | A4 |
| Charging | sq12, PWM sweep, rise 24/1500, trem 20, E 1/1500/1/50 | C5, 1500 ms |
| Metal hit | sq12 + noise .5, drop 12/30, E 1/70/0/70 | C5 |
| Teleport | sq25, rise 36/200, E 1/250/0/50 | C6 |

## 4. Streets of Rage 2 (Mega Drive, 1992)
Chip: six 4-operator FM voices plus a PSG with three squares and noise. With one modulator, these are reductions.

| Sound | Settings | Play |
|---|---|---|
| Slap bass | sin, FM r1 i4, E 1/220/0.2/40, drive .2 | T2 |
| Rubber bass | sin + sub .4, FM r2 i2, E 1/300/0.4/50, glide 30 | T2 |
| Club organ | sin + osc2 +1 oct .5, FM r2 i1, E 2/200/0.5/60, cho | (D4 F4 A4) short stabs |
| FM brass | sin, FM r1 i3.5, E 25/200/0.7/80, rise 1/30, st | T4, 300 ms chords |
| Glass pluck | sin, FM r3.5 i2, E 1/300/0/150, dly 230 | T5 |
| Night lead | saw + sq50, LP 3k Q2, glide 50, vib 5.5/0.2/250, dly 230 | T1 |
| Deep pad | saw + saw, st, LP 2k, cho, E 200/400/0.7/600 | T4 |
| Club kick | sin A1, drop 30/35, E 1/220/0/220, drive .4 | T7 |
| Snare body | tri F#3, drop 6/20, E 1/100/0/100. Layer: noise, HP 1.8k, E 1/160/0/160 | T7 |
| Open hat | noise, HP 8k, E 1/250/0/100 | offbeats |
| Punch | noise, LP 1.2k. Layer: sin C2, drop 19/50, E 1/110/0/110, drive .6 | one hit |
| Missed swing | noise, HP 600, LP 5k>1k (90), E 20/80/0/60 | one hit |

## 5. Donkey Kong Country 2 (SNES, 1995)
Chip: eight voices playing compressed samples from 64 KB of audio RAM, with hardware echo. Use `dly 220` as the echo.

| Sound | Settings | Play |
|---|---|---|
| Airy pad | saw + saw, st, LP 1.8k, cho, rev .4, E 500/500/0.8/900 | T4 |
| Wood mallet | sin, FM r4 i1, E 1/350/0/200 | T5 |
| Soft flute | tri + noise .04, E 70/100/0.85/200, vib 5/0.2/300 | T1 at 350 ms |
| Water drop | sin, rise 12/40, E 1/150/0/150, dly 220 | A5 E5 C6, uneven |
| Deep bass | sin + sub .5, LP 500, E 10/500/0.6/200 | T2 at 300 ms |
| Shaker | noise, HP 6k, E 15/60/0/30 | every 125 ms |
| Deep tom | sin, drop 7/80, E 1/400/0/400, rev .3 | D2 A2 |
| Cannon blast | noise, LP 2.5k>200 (400). Layer: sin A1, drop 24/80, E 1/600/0/600 | one hit |
| Wind bed | noise, LP 900 Q3, E 800/500/0.8/1000 | H |

## 6. Super Metroid (SNES, 1994)

| Sound | Settings | Play |
|---|---|---|
| Cavern drone | saw + sub, LP 300 Q3, cho, E 800/500/0.8/1200 | H |
| Cold choir | saw, LP 750 Q5. Layer: saw, LP 1150 Q5. Both keytrack 0, rev .5, E 400/300/0.8/900 | T4 |
| Lonely lead | tri, glide 80, vib 4.5/0.3/300, dly 350 | T1 at 500 ms |
| Heartbeat | sin A1, drop 5/40, LP 200, E 2/140/0/140 | two hits 220 ms apart, every second |
| Alarm | sq50, LP 2.5k, rise 5/250, E 5/300/0/50 | A4 every 400 ms |
| Beam shot | saw, drop 30/110, LP 5k>800 (100), E 1/140/0/140 | C4 |
| Missile | noise + saw .4, drop 12/200, LP 4k>500 (300), E 1/350/0/350 | C3 |
| Door | noise, LP 600 Q4. Layer: sin, rise 12/300, E 30/400/0/200 | C3 |
| Station hum | sin, FM r2.01 i1, trem 8, E 200/200/1/300 | A3, 1800 ms |

## 7. Chrono Trigger (SNES, 1995)

| Sound | Settings | Play |
|---|---|---|
| Wood flute | tri + noise .05, LP 4k, E 60/100/0.85/180, vib 5/0.2/300 | T1 |
| Nylon guitar | KS 900, LP 3.5k | T5 |
| Warm strings | saw + saw, st, LP 3k, HP 150, cho, E 200/300/0.8/600 | T4 |
| Hand bell | sin, FM r3.5 i2, E 1/1200/0/1200, rev .35 | T6 |
| Fretless bass | tri, LP 900, glide 60, E 15/300/0.7/120 | T2 |
| Timpani | sin + noise .2 (noise decay 30), drop 2/60, LP 600, E 2/900/0/900 | D2 A1 |
| Time shimmer | sin, FM r5 i1.5, trem 11, dly 90, E 300/1000/0/500 | D5 A5 E6 B6, 80 ms |
| Clock tick | sq12 + noise, HP 4k, E 1/15/0/15 | C7 C6 every 500 ms |

## 8. Final Fantasy VI (SNES, 1994)

| Sound | Settings | Play |
|---|---|---|
| March trumpet | sin, FM r1 i2.8, rise 0.5/30, E 20/120/0.8/80 | T1 |
| Oboe | sq (PW 15%), LP 3k Q2, HP 400, E 40/100/0.8/150, vib 5.5/0.2/300 | T1 at 400 ms |
| Theatre organ | sin + osc2 +1 oct .6, FM r3 i0.6, trem 6, E 10/50/1/150 | T4 |
| Harp | KS 1800, LP 5k, rev .3 | T5 |
| March snare | noise, HP 1.5k, LP 7k, E 1/70/0/70 | every 125 ms, accent each 4th |
| Low brass | saw, LP 900, drive .2, E 60/200/0.8/200 | D2 A2 |
| Music box | sin, FM r4 i0.8, E 1/700/0/700 | T6 |

## 9. Final Fantasy VII, VIII, IX (PS1)
Sound unit: 24 sample voices (ADPCM) with hardware reverb. Use `rev .3` and LP 10k throughout.

| Sound | Settings | Play |
|---|---|---|
| Harp | KS 2000, LP 5k | T5 |
| Strings | saw + saw, st, cho, LP 3k, HP 150, E 350/500/0.8/1200 | T4 |
| Choir | saw, LP 750 Q5. Layer: saw, LP 1150 Q5. Keytrack 0, HP 300, E 300/300/0.85/900 | T4 |
| French horn | sin, FM r1 i1.5, LP 1.8k, E 90/300/0.7/300 | T1 at 500 ms |
| Piano | sin, FM r1 i1.8, E 2/2000/0/300. Layer: KS 1500, level .4 | T4 |
| Celesta | sin, FM r4 i0.6, rev .45, E 1/1500/0/1500 | T6 |
| Timpani | sin D2, drop 2/60, E 2/900/0/900. Layer: a fifth up, level .35 | D2 |
| Industrial bass | saw, drive .5, LP 2k>500 (150) Q4, E 2/200/0.6/40 | T2 |
| Metal clank | sin, FM r1.41 i8, E 1/200/0/200, crush 8 | D4 D4 A3 |
| Crystal | sin, FM r5.4 i1, E 2/1800/0/1000, dly 260 | D6 A6 |
| Menu move | sin + osc2 +1 oct, E 1/45/0/20 | E6 |
| Menu confirm | sin, FM r2 i0.8, E 1/90/0/40 | A5 D6, 60 ms |
| Healing | sin, FM r3 i0.7, E 5/500/0/300, dly 180 | F5 A#5 D6 G6, 90 ms |
| Spell charge | saw, st, rise 12/1200, trem 12, LP 2.5k Q4, E 600/900/0/300 | D3, 1500 ms |
| Win sting | sin, FM r1 i2.5, E 10/120/0.8/100 | F4 A#4 D5 C5 F5, 140 ms |

## 10. Undertale (2015)
A mix of chip sounds and sampled instruments. Dialogue plays short voice blips that differ by character.

| Sound | Settings | Play |
|---|---|---|
| Chip lead | sq25, st, E 1/120/0.6/40, dly 200 | T1 |
| Square bass | sq50, LP 1.2k, E 1/200/0.6/30 | T2 |
| Soft piano | sin, FM r1 i1.2, E 2/1500/0/300 | T4 |
| Neutral voice | sq50, E 1/40/0/10 | A4, 10 times, 70 ms |
| Deep voice | saw, LP 900, E 1/55/0/10 | C3, 8 times, 90 ms |
| Small voice | tri, rise 2/20, E 1/35/0/10 | E5, 12 times, 55 ms |
| Damage | sq50 + noise, drop 12/120, LP 2k, crush 4, E 1/160/0/160 | C3 |
| Heal | sin, FM r2 i1, E 1/120/0/80 | D5 G5 B5 C#6, 60 ms |
| Menu move | sq50, E 1/25/0/10 | D6 |

## 11. NieR: Automata (2017)
Mostly live instruments and vocals, so expect only a hint. Hacking sections switch to 8-bit arrangements.

| Sound | Settings | Play |
|---|---|---|
| Felt piano | sin, FM r1 i1, LP 2.5k, rev .45, E 8/2200/0/500 | T4 |
| Wide strings | saw + saw, st, cho, LP 2.5k, rev .5, E 600/500/0.85/1200 | T4 |
| Distant voice | saw, LP 800 Q5, keytrack 0, vib 5/0.3/350, rev .55, E 500/300/0.8/900 | T1 at 600 ms |
| Fragile bell | sin, FM r3.5 i1, E 2/1400/0/900, rev .5 | T6 |
| Low pulse | sin A1, drop 12/30, E 2/400/0/400 | every 500 ms |
| Hacking lead | sq25, crush 4, E 1/90/0.5/10 | T3 |
| Hacking bass | tri, crush 4 | T2 |
| Hacking shot | sq12, drop 19/40, E 1/50/0/50, crush 4 | A5 |

## 12. Journey (2012)
The score was recorded with live players, with a prominent solo cello. Synthesis gives only a sketch.

| Sound | Settings | Play |
|---|---|---|
| Solo cello | saw + noise .02, LP 1.6k Q1.5, HP 90, glide 90, vib 5/0.25/350, rev .35, E 180/300/0.85/500 | D3 F3 A3 G3, 600 ms |
| Low flute | tri + noise .08, LP 2k, E 150/200/0.8/400 | T1 at 600 ms, one octave down |
| Harp | KS 2000, LP 4k, rev .4 | T5 |
| Desert pad | saw + saw, st, cho, LP 1.2k, E 900/500/0.8/1200 | T4 |
| Bright call | sin + tri, rise 3/60, vib 9/0.4/0, rev .5, E 8/350/0/200 | A5 |
| Soft call | same, E 80/700/0/300 | D5 |
| Sand slide | noise, LP 2.5k, HP 300, trem 3, E 300/500/0.8/500 | H |
| Cloth flutter | noise, LP 1.5k, trem 14, E 20/400/0/200 | one hit |

## 13. Golden Sun and The Lost Age (GBA)
Their sound driver supports synthesized instruments and improved reverb, which makes these good targets.

| Sound | Settings | Play |
|---|---|---|
| PWM lead | sq, PWM sweep, vib 5.5/0.2/300, rev .25, E 10/200/0.7/120 | T1 |
| Saw brass | saw, LP 4k>1.5k (250), rev .2, E 30/200/0.8/100 | T4, 400 ms |
| Round bass | tri, E 2/200/0.7/60 | T2 |
| Quest harp | KS 1200, rev .3 | T5 |
| Battle kick | sin A1, drop 30/35, E 1/180/0/180, drive .3 | T7 |
| Magic charge | sin, FM r1.5 i4, rise 24/900, trem 14, E 100/900/0.6/300 | C5 |
| Fire hit | noise, LP 4k>400 (350), drive .5, E 10/450/0/450 | one hit |
| Ice hit | sin, FM r3.5 i4, HP 1k, rev .3, E 1/500/0/500 | E6 B6 G6, 40 ms |
| Earth hit | sin C1 + noise, drop 12/150, LP 350, E 5/900/0/900 | one hit |
| Wind hit | noise, LP 3k>600 (400) Q3, E 200/350/0/250 | one hit |

## 14. Mother 3 (GBA, 2006)
Battles let you chain hits in time with the music.

| Sound | Settings | Play |
|---|---|---|
| Slap bass | sin, FM r1 i3.5, E 1/180/0.2/30 | T2 |
| Ukulele | KS 350, LP 4k | T5 |
| Saloon piano | sin, FM r1 i1.8, st, cho, E 2/700/0/100 | T4, 300 ms |
| Toy brass | sq25, rise 1/40, LP 3k, E 15/100/0.7/60 | T1 |
| Whistle | sin + noise .03, glide 70, vib 6/0.3/150, E 30/50/0.9/100 | T1 at 300 ms |
| Combo 1 | sin, drop 12/30, E 1/100/0/100 | D3 |
| Combo 2 | KS 250, drive .5 | A3 |
| Combo 3 | sin, FM r2 i2, E 1/150/0/100 | D5 |
| Combo finish | saw, st, LP 4k, E 5/350/0/200 | (D4 F#4 A4) |

## 15. Castlevania: Aria of Sorrow (GBA, 2003)

| Sound | Settings | Play |
|---|---|---|
| Harpsichord | KS 700, HP 300 | T5 at 90 ms |
| Gothic organ | sq50 + osc2 +1 oct .6, LP 4k, cho, rev .35, E 15/50/1/200 | T4 |
| Drive guitar | saw, drive .7, LP 3.5k Q1.5, E 5/300/0.7/80. Layer: a fifth up | D3 D3 F3 D3, 150 ms |
| Rock bass | saw, LP 800, drive .3, E 2/150/0.7/30 | T2 |
| Dark choir | as Cold choir in section 6 | T4 |
| Whip | noise, HP 2k, E 40/60/0/40. Layer 90 ms later: noise, HP 4k, E 1/30/0/30 | one hit |
| Spirit absorb | sin, FM r1.5 i2, rise 12/500, dly 150, E 200/600/0/300 | A4 |
| Candle break | noise, HP 3k, E 1/100/0/100. Layer: sin, FM r3.5 i2, E 1/200/0/200 | C6 |

## 16. Metroid Fusion and Zero Mission (GBA)

| Sound | Settings | Play |
|---|---|---|
| Tension pulse | sq12, LP 1.5k, E 2/90/0/90 | D3 every 250 ms |
| Low drone | saw + sub, LP 250 Q4, E 700/500/0.8/1200 | H |
| Heavy step | noise, LP 700. Layer: sin A1, drop 12/40. Layer: sin, FM r1.41 i6, level .3. All rev .3, E 1/250/0/250 | every 600 ms |
| Charge | saw, rise 12/1200, trem 18, LP 3k, E 50/100/1/50 | C4, 1200 ms |
| Power shot | sq25 + noise .3, drop 24/130, E 1/170/0/170 | G3 |
| Computer chatter | sq50, E 1/30/0/10 | E6 B5 G6 A5, 80 ms |
| Elevator | sin + sub, FM r0.5 i2, trem 10, E 200/100/1/300 | A2 |
| Item reveal | sin, FM r2 i1.5, rev .4, E 10/900/0/500 | D4 G4 C#5 F#5, 180 ms |

## 17. Mario & Luigi: Superstar Saga (GBA, 2003)

| Sound | Settings | Play |
|---|---|---|
| Cheerful lead | sq25, E 2/100/0.6/40 | T1 |
| Tuba bass | sin, FM r1 i1.5, LP 700, E 25/150/0.7/70 | T2 at 250 ms |
| Xylophone | sin, FM r3 i1.2, E 1/200/0/200 | T6 |
| Mallet bonk | sin, FM r2.7 i3, drop 12/30, E 1/150/0/150 | D4 |
| Hop | tri, rise 9/120, E 1/140/0/140 | E4 |
| Slide whistle | sin, rise 19/350, E 20/350/0/50 | A5 |
| Cartoon boing | tri, vib 18/3/0, drop 7/200, E 1/400/0/200 | C3 |
| Token | sq50, E 1/200/0/200 | F#5 (50 ms), A#5 (200 ms) |

## 18. The Legend of Zelda: The Minish Cap (GBA, 2004)

| Sound | Settings | Play |
|---|---|---|
| Story flute | tri + noise .05, vib 5/0.2/300, E 50/100/0.85/150 | T1 |
| Harp | KS 1400, rev .25 | T5 |
| Warm horn | sin, FM r1 i1.5, LP 1.8k, E 70/250/0.7/250 | T4 |
| Skipping bass | KS 250, LP 1.5k | T2 |
| Shrinking | sq12, rise 24/500, dly 90, E 10/550/0/100 | C6 |
| Growing | sq25, drop 24/500, dly 90, E 10/550/0/100 | C3 |
| Grass cut | noise, HP 3k, E 1/90/0/90 | one hit |
| Roll | noise, LP 1.2k, trem 16, E 10/250/0/100 | one hit |
| Gem | sin, FM r4 i0.6, E 1/90/0/90 | B5 E6, 45 ms |
| Reward sting | horn + strings | G4 D5 C5 G5, 150 ms |

## 19. Pokémon Ruby and Sapphire (GBA, 2002)
Sampled instruments plus the Game Boy channels. All: crush 8, LP 7k, rev .12.

| Sound | Settings | Play |
|---|---|---|
| Trumpet | sin, FM r1 i2.5, rise 0.5/30, vib 5.5/0.2/250, E 20/150/0.8/80 | T1 |
| Flute | tri + noise .05, E 40/100/0.85/100 | T1 |
| Strings | saw + saw, st, E 70/200/0.8/200 | T4 |
| Pizzicato | KS 250, LP 3k | T5 |
| Glockenspiel | sin, FM r3.5 i1.5, E 1/600/0/600 | T6 |
| Pulse double | sq12, E 1/100/0.5/30, level .4 | T1 |
| Bass | sin, FM r1 i2, LP 2k, E 2/200/0.5/50 | T2 |
| Menu confirm | sq50, E 1/45/0/10 | C6 E6, 50 ms |
| Hit | noise, LP 2.5k. Layer: sin C2, drop 12/40, E 1/120/0/120 | one hit |
| Low health | sq50, E 2/120/0/30 | A5 every 400 ms |
| Small creature | sq25, FM r1.5 i2, rise 5/90, vib 20/1/0, E 2/180/0/60 | E5 C#5 |
| Big creature | saw, FM r0.5 i4, drop 7/400, drive .4, E 20/700/0/200 | A2 |
| Bird-like | sq12, drop 12/70, E 1/90/0/30 | C6 three times, 100 ms |
| Bubble creature | sin, rise 12/60, E 2/80/0/30 | D4 F4 A4, 90 ms |
| Level gain | sq25, E 1/70/0.7/30 | G4 B4 E5 F#5, 70 ms |
| Tall grass | noise, HP 2.5k, E 30/90/0/60 | two hits, 120 ms |

---

## Tuning order

1. Do sections 1 to 3 first. The hardware is simple, so differences
   are easy to hear.
2. Change one value at a time, starting with the envelope, then the
   filter, then FM index.
3. Compare by ear with the original, and save each version that works
   with its noise seed.
