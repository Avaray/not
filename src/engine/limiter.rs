pub fn peak(buf: &[[f32; 2]]) -> f32 {
    buf.iter().fold(0.0, |max, frame| max.max(frame[0].abs()).max(frame[1].abs()))
}

pub fn limit(buf: &mut [[f32; 2]]) {
    for frame in buf.iter_mut() {
        frame[0] = frame[0].tanh();
        frame[1] = frame[1].tanh();
    }
    let peak = peak(buf);
    if peak > 1.0 {
        for frame in buf.iter_mut() {
            frame[0] /= peak;
            frame[1] /= peak;
        }
    }
}
