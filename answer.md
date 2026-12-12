# Silnik i presety instrumentów

## Jak nazwać silnik

Parametryczny, w pełni syntezowany syntezator programowy bez sampli. Najkrócej: **hybrydowy syntezator VA + FM** (VA = virtual analog). Z Karplusem-Strongiem dochodzi modelowanie fizyczne.

## Zasady ogólne

Trzy rzeczy dadzą więcej niż same wartości parametrów:

1. **Warstwy.** Jeśli dwa eventy mogą zabrzmieć naraz, zdefiniujcie instrument jako listę: preset + offset czasu + nuta + poziom. Bez zmian w DSP obchodzi to większość ograniczeń.
2. **Obwiednia szumu mnoży się z główną** (tak wynika z toru), więc szum może być krótszy niż ton, ale nie dłuższy. Dlatego porządny snare wymaga dwóch warstw.
3. **W perkusji S = 0 i R ≈ D**, żeby długość eventu nie zmieniała brzmienia.

Poniższe wartości to punkty startowe do strojenia uchem.

**Oznaczenia:** odcięcie w Hz, rezonans jako Q, index FM w radianach, ADSR jako A (ms) / D (ms) / S (poziom) / R (ms).

## Perkusja

### Kick 808
- Sinus, G1 (49 Hz).
- Pitch drop +12 st w 15 ms.
- D 700 ms, LP 500 Hz, drive 0,15.

### Kick 909
- Sinus lub trójkąt, A1 (55 Hz).
- Drop +30 st w 40 ms, D 300 ms.
- Klik z szumu (decay 5 ms, poziom 0,15) przy LP co najmniej 8 kHz.
- Drive 0,4, który przy okazji subiektywnie wydłuża ogon.

### Snare (ton : szum ≈ 40 : 60)
- Ton: trójkąt F#3 (185 Hz), drop +6 st w 20 ms, D 110 ms.
- Szum: HP 1,8 kHz, LP 9 kHz, D 180 ms.
- „Gated snare” z lat 80.: dodatkowa warstwa szumu z wysokim sustainem, event 250 ms, R 10 ms. Reverb tego nie da, bo jego ogon wybrzmi dalej.

### Clap
- Sam szum, HP 900 Hz, LP 3 kHz.
- Eventy w 0/10/20/30 ms: trzy z D 8 ms, ostatni z D 180 ms.
- Jeśli zabrzmi „grzebieniowo”, dajcie każdemu inny seed.

### Hat prosty
- Szum, HP 8 kHz, LP rezonansowy 11 kHz z Q 2.
- Closed D 45 ms, open D 400 ms.
- Open ucinajcie przy następnym closed.

### Hat 808
- Sześć warstw kwadratu: 205, 304, 370, 523, 540 i 800 Hz, potem HP ok. 7 kHz.
- Filtry są liniowe, więc filtrowanie warstw osobno daje to samo co filtrowanie sumy.
- HP musi mieć co najmniej 12 dB/okt. Przy jednobiegunowym wyjdzie brzęczący akord, wtedy spróbujcie całość 3 oktawy wyżej.

### Cowbell 808
- Kwadraty 540 i 800 Hz (C#5 −45 centów, G5 +35).
- HP 500 Hz, LP 2,5 kHz, D 300 ms.

## Bas

### Moog
- Piła + sub (0,35).
- LP 200 Hz z obwiednią do 2 kHz, decay 200 ms, Q 2.
- ADSR 2/200/0,7/60, keytrack 0,4, drive 0,2.

### 303
- Jedna piła lub kwadrat.
- LP 300 Hz → 3 kHz, decay 200 ms, Q 8.
- ADSR 1/300/0,5/15, drive 0,5, glide 60 ms.

### FM (styl DX)
- Sinus, ratio 1, index 3.
- ADSR 1/350/0,35/50. Sustain ustawia tu też jasność podtrzymania.

## Lead i brass

### Lead mono
- Piła + piła −1 okt.
- LP 2,5 kHz, Q 1,5, keytrack 0,5.
- Glide 60 ms, vibrato 5,5 Hz (±0,2 st) po 300 ms, lekki delay.

### Lead chip
- Kwadrat ze sweepem PWM, otwarty filtr, lekki bitcrusher.
- Arpeggia z nut po 20 ms od razu dają klimat C64.

### Brass FM
- Tu ograniczenie silnika jest zaletą, bo klasyczny brass Chowninga to właśnie ratio 1:1 z indexem idącym za głośnością.
- Index 4, ADSR 60/150/0,75/120, pitch rise od −1 st w 50 ms.

### Brass analogowy (stab)
- Dwie piły z rozstrojeniem stereo.
- LP 1,2 → 6 kHz, decay 350 ms.
- Attack 15 ms, S 0,8, lekki chorus.

## Dzwonki, klawisze, pady

### Dzwon
- Sinus, ratio 1,4, index 6–10.
- D = R = 2,5 s, reverb 0,25. To też przepis Chowninga.

### E-piano DX
- Korpus: ratio 1, index 1,2, D 1,8 s.
- „Tine”: ratio 14, index 0,8, D 120 ms, poziom 0,25.

### Marimba i wibrafon
- Marimba: ratio 4, index 1, D 350 ms.
- Wibrafon: to samo z D 2 s i tremolem 5 Hz.

### Stringi
- Piła z PWM, A 300 ms, R 800 ms.
- LP 3,5 kHz, HP 200 Hz, mocny chorus.

### Gitara, harfa, klawesyn, clavinet
- Tu warto użyć Karplusa-Stronga.
- Clavinet: KS + HP 300 Hz + drive.

## Co dołożyć w silniku

Najbardziej opłacą się:

- dowolny interwał osc2 (nie tylko oktawy),
- stromszy HP z osobnym filtrem szumu,
- osobny decay dla indexu FM.

## Automatyczne dopasowanie parametrów

Skoro render jest deterministyczny, możecie **dopasowywać parametry automatycznie**: optymalizator (np. CMA-ES) minimalizuje różnicę widmową (multi-resolution STFT) względem nagrania wzorcowego, które służy tylko do strojenia.

Sprawdźcie też, czy ogony delaya i reverbu nie są ucinane po release, zanim zaczniecie ich używać w presetach.
