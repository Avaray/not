# Sound recipes: classic game styles

## Read this first

- **Factual:** the short hardware notes under the game titles.
- **My estimates:** every preset value. Nothing was extracted from game data, and I have not rendered or listened to any of these. Treat them as starting points.
- **Original:** every note sequence. No melodies, jingles or signature effects from these games are transcribed. Sound names describe a role in that style.

## Notation

| Code | Meaning |
|---|---|
| `sq12 sq25 sq50` | square wave with that pulse width |
| `tri saw sin noise` | oscillator or noise only |
| `KS 900` | Karplus-Strong, ring time about 900 ms |
| `FM r1 i3` | modulator ratio 1, index 3 |
| `E 1/120/0.6/20` | attack ms / decay ms / sustain level / release ms |
| `LP 3k>300 (200)` | low-pass starts at 3 kHz and decays to 300 Hz in 200 ms |
| `drop 12/40` | starts 12 semitones above, falls to the note in 40 ms |
| `rise 12/150` | starts 12 semitones below, climbs to the note in 150 ms |
| `vib 6/0.2/200` | vibrato 6 Hz, ±0.2 semitone, starts after 200 ms |
| `crush 4` | bitcrusher at 4 bits |
| `rev .3` `cho` `dly 230` `trem 5` | reverb mix, chorus, delay in ms, tremolo in Hz |
| `st` | stereo detune |

`+` means mix in the same voice. `Layer:` means a second simultaneous event.

## Original test phrases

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
Source: https://gist.github.com/loveemu/5475a80e9fba4e71affbf9ca7a939ae5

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

1. Do sections 1 to 3 first. The hardware is simple, so differences are easy to hear.
2. Change one value at a time, starting with the envelope, then the filter, then FM index.
3. Compare by ear with the original, and save each version that works with its noise seed.
