use std::f32::consts::PI;

pub fn midi_to_freq(note: u8) -> f32 {
    440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
}

pub fn sine(phase: f32) -> f32 {
    (phase * 2.0 * PI).sin()
}

pub fn tri(phase: f32) -> f32 {
    (4.0 * (phase - (phase + 0.25).floor()).abs() - 1.0).clamp(-1.0, 1.0)
}

fn poly_blep(phase: f32, dt: f32) -> f32 {
    if phase < dt {
        let t = phase / dt;
        2.0 * t - t * t - 1.0
    } else if phase > 1.0 - dt {
        let t = (phase - 1.0) / dt;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

pub fn saw_blep(phase: f32, dt: f32) -> f32 {
    2.0 * phase - 1.0 - poly_blep(phase, dt)
}

pub fn square_blep(phase: f32, dt: f32, width: f32) -> f32 {
    let mut y = if phase < width { 1.0 } else { -1.0 };
    y += poly_blep(phase, dt);
    let phase2 = (phase + 1.0 - width) % 1.0;
    y -= poly_blep(phase2, dt);
    y
}

#[derive(Debug, Clone)]
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_add(0x9E3779B97F4A7C15))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    pub fn next_bipolar(&mut self) -> f32 {
        ((self.next_u64() >> 11) as f32) / ((1u64 << 53) as f32) * 2.0 - 1.0
    }
}

pub fn fnv_seed(parts: &[u64]) -> u64 {
    let mut hash: u64 = 0xCBF29CE484222325;
    for part in parts {
        for byte in part.to_le_bytes() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(0x100000001B3);
        }
    }
    hash
}
