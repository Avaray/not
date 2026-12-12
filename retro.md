# Retro-style sound sets

## What to expect

| Set | Inspiration | Original hardware | How close you get |
|---|---|---|---|
| A. 8-bit | Super Mario, the first Zelda (NES) | 2 pulse channels, triangle, noise, DPCM samples | very close |
| B. Handheld | Pokémon on GBA | 4 Game Boy channels + 2 PCM sample channels | good vibe |
| C. 32-bit JRPG | Final Fantasy VII–IX (PS1) | 24 sampled voices (ADPCM), hardware reverb | vibe, not a copy |
| D. Fantasy adventure | later Zelda entries | mostly samples | vibe, not a copy |

Start with set A, it maps to the engine almost 1:1.

**Notation:** ADSR is A (ms) / D (ms) / S (level) / R (ms). PW is the square pulse width. Levels and reverb are on a 0–1 scale. Values are starting points for tuning by ear. I assume PW can be set fixed (sweep = 0).

A set is three things: **presets**, **shared effect settings** and **arrangement rules**. Presets alone are not enough.

All jingles below are my own, in the spirit of the era. They are not transcribed from games.

---

## A. 8-bit (NES style)

**Shared:** mono, centered pan, no reverb, chorus or stereo detune. LP wide open (at least 12 kHz) unless a recipe says otherwise.

**Trick:** the bitcrusher sits after the envelope, so it quantizes the ring-out too. At 4–5 bits you get stair-stepped loudness like on the console.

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
- Do echo with a second pulse channel: the same melody, later and quieter.

---

## B. Handheld (GBA style)

**Character:** a cheap-sounding "pocket orchestra" plus Game Boy squares.

**Shared (in every preset):** 8-bit crush, downsampling to about 13 kHz (if the crusher can do it), LP at most 7 kHz, short reverb 0.12.

| Preset | Recipe |
|---|---|
| Trumpet | sine, FM ratio 1, index 2.5, ADSR 20/150/0.8/80, rise from −0.5 st over 30 ms, 5.5 Hz vibrato after 250 ms |
| Flute | triangle, noise 0.05, LP 4 kHz, ADSR 40/100/0.85/100, vibrato after 300 ms |
| Strings | 2× saw with stereo detune, LP 4 kHz, ADSR 70/200/0.8/200 |
| Pizzicato | Karplus-Strong, ring-out about 250 ms, LP 3 kHz |
| Bells | sine, FM ratio 3.5, index 1.5, ADSR 1/600/0/600 |
| PSG pulse | square PW 12.5%, ADSR 1/100/0.5/30, doubles the melody at level 0.4 |
| Bass | sine, FM ratio 1, index 2, LP 2 kHz, ADSR 2/200/0.5/50 |
| Drums | 909 kick (D 180 ms), snare (D 130 ms), closed hat (D 40 ms) from `answer.md` |

### Effects

| Effect | Sound | Notes |
|---|---|---|
| Creature cry | PW 25%, FM ratio 1.5, index 3, drop +7 st over 250 ms, 18 Hz vibrato ±1 st, ADSR 5/300/0/100 | C3–C6 |
| Impact hit | noise LP 2.5 kHz (D 120 ms) + sine with drop +12 st | C2 |
| Confirm | PW 50% | C6, E6, 50 ms each |

Creature voices can be generated procedurally: randomize note, ratio, index and drop depth from a fixed seed. Every species then gets its own reproducible voice.

---

## C. 32-bit JRPG (PS1 style)

**Character:** orchestra, lots of space, gentle top end.

**Shared:** LP at most 10 kHz, the same reverb settings in every preset (about 0.3, less on bass and drums), wide panorama, long releases.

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

Resonance with keytrack 0 fakes a formant in the choir: a fixed band boost like in the human voice. Piano and choir will be the weakest approximations.

**Harp arpeggio example** (every 110 ms): D3 A3 C4 F4 A4 C5, then A#2 F3 A3 D4 F4 A4.

---

## D. Fantasy adventure

For the vibe of the first, 8-bit Zelda use set A. This set aims at a warmer, "forest" sound.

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

---

## What to add to the engine for retro

1. **LFSR noise** with long and short (metallic) modes and adjustable clock rate. The biggest win for set A.
2. **Downsampling** in the bitcrusher, if it is not there yet.
3. **Shared per-set effects** (crush, LP, reverb on the bus), so everything sounds like one console.
4. **A short wavetable** (32 samples, 4-bit), like the Game Boy "wave" channel.

Every effect in the tables is just a layer list: preset, time offset, note, length, level. So the layer mechanism from `answer.md` is enough.
