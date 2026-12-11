pub fn peak(buf: &[[f32; 2]]) -> f32 {
    buf.iter().fold(0.0, |max, frame| max.max(frame[0].abs()).max(frame[1].abs()))
}

pub fn limit(buf: &mut [[f32; 2]], sample_rate: u32) {
    // Gentle bus compression (instant attack, ~120 ms release, -14 dBFS
    // threshold, 2.5:1 ratio, +4 dB makeup), then a tanh safety clip and a
    // normalize pass so the peak never exceeds 1.0.
    let sr = sample_rate.max(8000) as f32;
    let release = (-1.0 / (0.12 * sr)).exp();
    let thresh = 10.0_f32.powf(-14.0 / 20.0);
    let makeup = 10.0_f32.powf(4.0 / 20.0);
    let mut env = 0.0;
    for frame in buf.iter_mut() {
        let peak_in = frame[0].abs().max(frame[1].abs());
        env = peak_in.max(env * release);
        let over = (env / thresh).max(1.0);
        let gain = over.powf(1.0 / 2.5 - 1.0);
        frame[0] = (frame[0] * gain * makeup).tanh();
        frame[1] = (frame[1] * gain * makeup).tanh();
    }
    let peak = peak(buf);
    if peak > 1.0 {
        for frame in buf.iter_mut() {
            frame[0] /= peak;
            frame[1] /= peak;
        }
    }
}
