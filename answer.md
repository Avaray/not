# Engine and instrument presets

## What to call the engine

A parametric, fully synthesized, sample-free software synthesizer. In short: a **hybrid VA + FM synthesizer** (VA = virtual analog). Karplus-Strong adds physical modeling.

## General rules

Three things will buy you more than parameter values alone:

1. **Layers.** If two events can sound at once, define an instrument as a list: preset + time offset + note + level. That works around most limitations with no DSP changes.
2. **The noise envelope multiplies the main one** (that is what the signal path implies), so noise can be shorter than the tone but never longer. That is why a proper snare needs two layers.
3. **In drums use S = 0 and R ≈ D**, so event length never changes the sound.

The values below are starting points for tuning by ear.

**Notation:** cutoff in Hz, resonance as Q, FM index in radians, ADSR as A (ms) / D (ms) / S (level) / R (ms).

## Drums

### 808 kick
- Sine, G1 (49 Hz).
- Pitch drop +12 st over 15 ms.
- D 700 ms, LP 500 Hz, drive 0.15.

### 909 kick
- Sine or triangle, A1 (55 Hz).
- Drop +30 st over 40 ms, D 300 ms.
- Noise click (5 ms decay, level 0.15) with LP at 8 kHz or higher.
- Drive 0.4, which also subjectively lengthens the tail.

### Snare (tone : noise ≈ 40 : 60)
- Tone: triangle F#3 (185 Hz), drop +6 st over 20 ms, D 110 ms.
- Noise: HP 1.8 kHz, LP 9 kHz, D 180 ms.
- 80s "gated snare": an extra noise layer with high sustain, 250 ms event, R 10 ms. Reverb cannot do this, because its tail keeps ringing.

### Clap
- Noise only, HP 900 Hz, LP 3 kHz.
- Events at 0/10/20/30 ms: three with D 8 ms, the last with D 180 ms.
- If it sounds comb-filtered, give each hit a different seed.

### Plain hat
- Noise, HP 8 kHz, resonant LP 11 kHz with Q 2.
- Closed D 45 ms, open D 400 ms.
- Choke the open hat on the next closed hit.

### 808 hat
- Six square layers: 205, 304, 370, 523, 540 and 800 Hz, then HP around 7 kHz.
- Filters are linear, so filtering the layers separately equals filtering the sum.
- The HP needs at least 12 dB/oct. A one-pole HP gives a buzzing chord; then try everything 3 octaves up.

### 808 cowbell
- Squares at 540 and 800 Hz (C#5 −45 cents, G5 +35).
- HP 500 Hz, LP 2.5 kHz, D 300 ms.

## Bass

### Moog
- Saw + sub (0.35).
- LP 200 Hz with envelope up to 2 kHz, 200 ms decay, Q 2.
- ADSR 2/200/0.7/60, keytrack 0.4, drive 0.2.

### 303
- A single saw or square.
- LP 300 Hz → 3 kHz, 200 ms decay, Q 8.
- ADSR 1/300/0.5/15, drive 0.5, 60 ms glide.

### FM (DX style)
- Sine, ratio 1, index 3.
- ADSR 1/350/0.35/50. Here sustain also sets the held brightness.

## Leads and brass

### Mono lead
- Saw + saw −1 oct.
- LP 2.5 kHz, Q 1.5, keytrack 0.5.
- 60 ms glide, 5.5 Hz vibrato (±0.2 st) after 300 ms, light delay.

### Chip lead
- Square with PWM sweep, open filter, light bitcrusher.
- Arpeggios with 20 ms notes instantly give a C64 vibe.

### FM brass
- Here the engine limitation is a feature, because classic Chowning brass is exactly ratio 1:1 with the index tracking loudness.
- Index 4, ADSR 60/150/0.75/120, pitch rise from −1 st over 50 ms.

### Analog brass (stab)
- Two saws with stereo detune.
- LP 1.2 → 6 kHz, 350 ms decay.
- 15 ms attack, S 0.8, light chorus.

## Bells, keys, pads

### Bell
- Sine, ratio 1.4, index 6–10.
- D = R = 2.5 s, reverb 0.25. This is Chowning's recipe too.

### DX e-piano
- Body: ratio 1, index 1.2, D 1.8 s.
- "Tine": ratio 14, index 0.8, D 120 ms, level 0.25.

### Marimba and vibraphone
- Marimba: ratio 4, index 1, D 350 ms.
- Vibraphone: same with D 2 s and 5 Hz tremolo.

### Strings
- Saw with PWM, A 300 ms, R 800 ms.
- LP 3.5 kHz, HP 200 Hz, heavy chorus.

### Guitar, harp, harpsichord, clavinet
- This is where Karplus-Strong pays off.
- Clavinet: KS + HP 300 Hz + drive.

## What to add to the engine

The most worthwhile additions:

- any osc2 interval (not just octaves),
- a steeper HP with a separate noise filter,
- a separate decay for the FM index.

## Automatic parameter fitting

Since rendering is deterministic, you can **fit parameters automatically**: an optimizer (e.g. CMA-ES) minimizes the spectral difference (multi-resolution STFT) against a reference recording, which is only used for tuning.

Also check that delay and reverb tails are not cut after release before you start using them in presets.
