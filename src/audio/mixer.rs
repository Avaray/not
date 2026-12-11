use crate::audio::spsc::{Receiver, Sender};
use crate::queue::SharedBuffer;

const MAX_VOICES: usize = 128;

#[derive(Debug)]
pub enum MixerCommand {
    Play { id: u64, buffer: SharedBuffer, volume: f32 },
    Stop { id: u64, fade_ms: u32 },
    StopAll { fade_ms: u32 },
    SetMasterVolume(f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixerEvent {
    Finished { id: u64 },
}

struct Voice {
    id: u64,
    buffer: SharedBuffer,
    pos: usize,
    volume: f32,
    fade_pos: usize,
    fade_len: usize,
}

pub struct CallbackState {
    commands: Receiver<MixerCommand>,
    events: Sender<MixerEvent>,
    voices: Vec<Voice>,
    master: f32,
}

impl CallbackState {
    pub fn new(commands: Receiver<MixerCommand>, events: Sender<MixerEvent>, master: f32) -> Self {
        Self { commands, events, voices: Vec::with_capacity(MAX_VOICES), master: master.clamp(0.0, 1.0) }
    }

    pub fn process(&mut self, data: &mut [f32], channels: u16, sample_rate: u32) {
        while let Some(command) = self.commands.pop() {
            match command {
                MixerCommand::Play { id, buffer, volume } => {
                    if self.voices.len() < MAX_VOICES {
                        self.voices.push(Voice { id, buffer, pos: 0, volume, fade_pos: 0, fade_len: 0 });
                    } else {
                        let _ = self.events.push(MixerEvent::Finished { id });
                    }
                }
                MixerCommand::Stop { id, fade_ms } => {
                    let len = ((fade_ms as u64 * sample_rate as u64 / 1000) as usize).max(1);
                    for voice in &mut self.voices {
                        if voice.id == id {
                            voice.fade_len = len;
                            voice.fade_pos = 0;
                        }
                    }
                }
                MixerCommand::StopAll { fade_ms } => {
                    let len = ((fade_ms as u64 * sample_rate as u64 / 1000) as usize).max(1);
                    for voice in &mut self.voices {
                        voice.fade_len = len;
                        voice.fade_pos = 0;
                    }
                }
                MixerCommand::SetMasterVolume(volume) => {
                    self.master = volume.clamp(0.0, 1.0);
                }
            }
        }
        for sample in data.iter_mut() {
            *sample = 0.0;
        }
        let frames = data.len() / channels.max(1) as usize;
        for index in (0..self.voices.len()).rev() {
            let mut finished = false;
            {
                let voice = &mut self.voices[index];
                for frame in 0..frames {
                    if voice.pos >= voice.buffer.len() {
                        finished = true;
                        break;
                    }
                    let mut k = 1.0;
                    if voice.fade_len > 0 {
                        if voice.fade_pos >= voice.fade_len {
                            finished = true;
                            break;
                        }
                        k = 1.0 - voice.fade_pos as f32 / voice.fade_len as f32;
                        voice.fade_pos += 1;
                    }
                    let stereo = voice.buffer[voice.pos];
                    voice.pos += 1;
                    let gain = voice.volume * k;
                    if channels == 1 {
                        data[frame] += (stereo[0] + stereo[1]) * 0.5 * gain;
                    } else {
                        data[frame * 2] += stereo[0] * gain;
                        data[frame * 2 + 1] += stereo[1] * gain;
                    }
                }
                if voice.pos >= voice.buffer.len() {
                    finished = true;
                }
            }
            if finished {
                let voice = self.voices.swap_remove(index);
                let _ = self.events.push(MixerEvent::Finished { id: voice.id });
            }
        }
        for sample in data.iter_mut() {
            *sample = (*sample * self.master).tanh();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::spsc;

    fn state() -> (CallbackState, spsc::Sender<MixerCommand>, spsc::Receiver<MixerEvent>) {
        let (cmd_tx, cmd_rx) = spsc::channel();
        let (ev_tx, ev_rx) = spsc::channel();
        (CallbackState::new(cmd_rx, ev_tx, 1.0), cmd_tx, ev_rx)
    }

    #[test]
    fn mixes_voice_and_reports_finished() {
        let (mut state, cmd, events) = state();
        let buffer: SharedBuffer = std::sync::Arc::new(vec![[0.5, -0.5]; 64]);
        cmd.push(MixerCommand::Play { id: 7, buffer, volume: 1.0 }).unwrap();
        let mut data = vec![0.0; 128];
        state.process(&mut data, 2, 44_100);
        assert!(data.iter().any(|s| s.abs() > 0.1));
        assert!(data[0] > 0.0 && data[1] < 0.0);
        assert_eq!(events.pop(), Some(MixerEvent::Finished { id: 7 }));
    }

    #[test]
    fn stop_all_fades_and_finishes() {
        let (mut state, cmd, events) = state();
        let buffer: SharedBuffer = std::sync::Arc::new(vec![[0.5, 0.5]; 44_100]);
        cmd.push(MixerCommand::Play { id: 3, buffer, volume: 1.0 }).unwrap();
        cmd.push(MixerCommand::StopAll { fade_ms: 20 }).unwrap();
        let mut data = vec![0.0; 2048];
        for _ in 0..100 {
            state.process(&mut data, 2, 44_100);
            if events.pop().is_some() {
                return;
            }
        }
        panic!("voice never finished after stop");
    }

    #[test]
    fn stop_fades_only_matching_voice() {
        let (mut state, cmd, events) = state();
        let buffer: SharedBuffer = std::sync::Arc::new(vec![[0.5, 0.5]; 44_100]);
        cmd.push(MixerCommand::Play { id: 1, buffer: buffer.clone(), volume: 1.0 }).unwrap();
        cmd.push(MixerCommand::Play { id: 2, buffer, volume: 1.0 }).unwrap();
        cmd.push(MixerCommand::Stop { id: 1, fade_ms: 10 }).unwrap();
        let mut data = vec![0.0; 2048];
        let mut finished = Vec::new();
        for _ in 0..100 {
            state.process(&mut data, 2, 44_100);
            while let Some(event) = events.pop() {
                finished.push(event);
            }
            if !finished.is_empty() {
                break;
            }
        }
        assert_eq!(finished, vec![MixerEvent::Finished { id: 1 }]);
        state.process(&mut data, 2, 44_100);
        assert!(data.iter().any(|s| s.abs() > 0.1));
        assert!(events.pop().is_none());
    }

    #[test]
    fn mono_downmixes() {
        let (mut state, cmd, _) = state();
        let buffer: SharedBuffer = std::sync::Arc::new(vec![[0.6, 0.2]; 32]);
        cmd.push(MixerCommand::Play { id: 1, buffer, volume: 1.0 }).unwrap();
        let mut data = vec![0.0; 32];
        state.process(&mut data, 1, 44_100);
        assert!((data[0] - 0.4_f32.tanh()).abs() < 1e-5);
    }
}
