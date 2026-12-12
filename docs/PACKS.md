# Sound packs

Packs are themed preset sets (one game/style each) plus playable melodies.
Files live flat in `assets/factory/sounds` and `assets/factory/melodies`;
the pack is the filename prefix (`mario-`, `zelda-`, `megaman-`, ...).

## Authoring rules

- Sounds carry the preset (`voice` with full params + `notes` citing the
  recipe). Melodies are self-contained copies for notification use and
  exact-timing audition — commands can only play melodies.
- All chip-pack voices are `mono: true`, no reverb/chorus/detune.
- Hats use short (metallic) LFSR, snares/booms long LFSR, both clocked
  per-sample (`noise_rate_hz: 0`) until auditioned otherwise.
- Echo voices are second pads in the same melody: same voice, `level`
  24–28 (≈0.3–0.35×), events offset by the echo time.
- Single-note effects still get a melody file (exact gate length), so every
  preset is playable as a notification.
- Guesses (values the recipe omits) go in the sound `notes` and are listed
  in the pack report for the audition.

## Recipe value translation (measured, sample rate 44100)

FM index: recipes state radians; the engine applies index × 0.1 cycle
(0.628 rad/unit), so recipe values are scaled ×1.59 at authoring time.
Pending ear decision — see `cal-fm-bell-low` / `cal-fm-bell-high`.

One-pole filter cutoffs warp upward; recipe (true Hz) values translate to
these nominals (actual −3dB in parentheses):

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

Nominal HP above ~4.5k never reaches −3dB (passes only a Nyquist sliver),
so high recipe HP values MUST be translated, never used raw.
LP filter sweeps (`3k>500 (150)`): base = translated end, `cutoff_env_st` =
12·log2(start/end) from true values, `cutoff_env_ms` = recipe time.

Karplus-Strong ring time to −40dB vs damping (measured at 220 Hz; scales
roughly 1/f, so higher notes ring shorter — physical, keep it):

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

No exact fit → tracker melody with exact tick timing (e.g. 33 ms arp at
tempo 170 = 9 ticks), noted in the description. With S=0 and decay shorter
than the step, gating a hit to the full step sounds identical.
