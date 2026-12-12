use crate::model::{Event, InstrumentId, Kit, Pad, Tweaks};

pub const TRACK_COUNT: usize = 6;
pub const STEP_COUNT: usize = 16;
pub const STEPS_MAX_PADS: usize = 12;
const TICKS_PER_BEAT: u32 = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Empty,
    Note(u8),
    Tie,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub instrument: InstrumentId,
    pub tweaks: Tweaks,
    pub voice: Option<crate::engine::LayeredVoice>,
    pub sound: Option<String>,
    pub octave: i8,
    pub muted: bool,
    pub steps: [Step; STEP_COUNT],
}

impl Default for Track {
    fn default() -> Self {
        Self { instrument: InstrumentId::Blip, tweaks: Tweaks::default(), voice: None, sound: None, octave: 4, muted: false, steps: [Step::Empty; STEP_COUNT] }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pattern {
    pub tracks: [Track; TRACK_COUNT],
    pub steps_per_beat: u32,
}

impl Default for Pattern {
    fn default() -> Self {
        Self { tracks: std::array::from_fn(|_| Track::default()), steps_per_beat: 4 }
    }
}

pub fn step_ticks(steps_per_beat: u32) -> u32 {
    TICKS_PER_BEAT / steps_per_beat.max(1)
}

type VoiceKey = (InstrumentId, Tweaks, Option<crate::engine::LayeredVoice>);
type VoiceNote = (u32, u32, u8);

fn track_runs(track: &Track) -> Vec<(usize, usize, u8)> {
    let mut runs = Vec::new();
    let mut i = 0;
    while i < STEP_COUNT {
        match track.steps[i] {
            Step::Note(note) => {
                let mut len = 1;
                while i + len < STEP_COUNT && track.steps[i + len] == Step::Tie {
                    len += 1;
                }
                runs.push((i, len, note));
                i += len;
            }
            _ => i += 1,
        }
    }
    runs
}

fn collect_combos(pattern: &Pattern, skip_muted: bool) -> Vec<(InstrumentId, Tweaks, Option<crate::engine::LayeredVoice>, u8)> {
    let mut combos = Vec::new();
    for track in pattern.tracks.iter().filter(|t| !skip_muted || !t.muted) {
        for (_, _, note) in track_runs(track) {
            let combo = (track.instrument, track.tweaks, track.voice, note);
            if !combos.contains(&combo) {
                combos.push(combo);
            }
        }
    }
    combos
}

/// Distinct (instrument, tweaks, note) combos = pads the compiled kit needs.
pub fn pad_count(pattern: &Pattern, skip_muted: bool) -> usize {
    collect_combos(pattern, skip_muted).len()
}

/// Compile a pattern to kit + events. Fails with the needed pad count when the
/// 12-pad kit budget is exceeded. Muted tracks are included unless skipped.
pub fn compile(pattern: &Pattern, skip_muted: bool) -> Result<(Kit, Vec<Event>), usize> {
    let combos = collect_combos(pattern, skip_muted);
    if combos.len() > STEPS_MAX_PADS {
        return Err(combos.len());
    }
    let mut pads: Vec<Pad> = combos.into_iter().map(|(instrument, tweaks, voice, note)| Pad { instrument, note, tweaks, voice, sound: None }).collect();
    let filler = pads.last().cloned().unwrap_or(Pad { instrument: InstrumentId::Blip, note: 60, tweaks: Tweaks::default(), voice: None, sound: None });
    while pads.len() < STEPS_MAX_PADS {
        pads.push(filler.clone());
    }
    let ticks = step_ticks(pattern.steps_per_beat);
    let mut events = Vec::new();
    for track in pattern.tracks.iter().filter(|t| !skip_muted || !t.muted) {
        for (step, len, note) in track_runs(track) {
            let pad = pads.iter().position(|p| p.instrument == track.instrument && p.tweaks == track.tweaks && p.voice == track.voice && p.note == note).unwrap_or(0);
            // Display name rides along; first writer wins on shared combos.
            if pads[pad].sound.is_none() {
                pads[pad].sound = track.sound.clone();
            }
            events.push(Event { start: step as u32 * ticks, len: len as u32 * ticks, pad });
        }
    }
    events.sort_by_key(|e| (e.start, e.pad));
    Ok((Kit { grid: [3, 4], pads }, events))
}

/// Decompile kit + events back to a pattern. Succeeds only when the music is
/// exactly representable: on-grid timing within 16 steps, at most 6 voices,
/// no overlaps inside a voice. Returns None for legacy off-grid content.
pub fn decompile(kit: &Kit, events: &[Event]) -> Option<Pattern> {
    [4, 8, 2].into_iter().find_map(|spb| decompile_with_spb(kit, events, spb))
}

/// Decompile at one explicit grid resolution (steps per beat).
/// The step editor uses this so the user-chosen grid stays stable
/// across decompiles instead of snapping back to the first fit.
pub fn decompile_with_spb(kit: &Kit, events: &[Event], steps_per_beat: u32) -> Option<Pattern> {
    let ticks = step_ticks(steps_per_beat);
    let horizon = STEP_COUNT as u32 * ticks;
    if events.iter().any(|e| e.start % ticks != 0 || (e.start + e.len) % ticks != 0 || e.len < ticks || e.start + e.len > horizon) {
        return None;
    }
    let mut groups: Vec<(VoiceKey, Vec<VoiceNote>)> = Vec::new();
    for event in events {
        let pad = kit.pads.get(event.pad)?;
        let key = (pad.instrument, pad.tweaks, pad.voice);
        let slot = match groups.iter().position(|(k, _)| k == &key) {
            Some(i) => i,
            None => {
                groups.push((key, Vec::new()));
                groups.len() - 1
            }
        };
        groups[slot].1.push((event.start, event.len, pad.note));
    }
    if groups.len() > TRACK_COUNT {
        return None;
    }
    groups.sort_by_key(|(_, notes)| (notes.iter().map(|n| n.0).min().unwrap_or(u32::MAX), notes.len()));
    let mut pattern = Pattern { tracks: std::array::from_fn(|_| Track::default()), steps_per_beat };
    for (track, ((instrument, tweaks, voice), mut notes)) in pattern.tracks.iter_mut().zip(groups) {
        notes.sort_by_key(|n| n.0);
        for pair in notes.windows(2) {
            if pair[1].0 < pair[0].0 + pair[0].1 {
                return None;
            }
        }
        track.instrument = instrument;
        track.tweaks = tweaks;
        track.voice = voice;
        track.sound = kit.pads.iter().find(|p| p.instrument == instrument && p.tweaks == tweaks && p.voice == voice).and_then(|p| p.sound.clone());
        track.octave = (notes[0].2 / 12) as i8 - 1;
        for (start, len, note) in notes {
            let step = (start / ticks) as usize;
            let count = (len / ticks) as usize;
            track.steps[step] = Step::Note(note);
            for i in 1..count {
                track.steps[step + i] = Step::Tie;
            }
        }
    }
    Some(pattern)
}

#[cfg(test)]
mod tests {
    use super::*;

    type MusicEvent = (u32, u32, InstrumentId, u8, Tweaks, Option<crate::engine::LayeredVoice>, Option<String>);

    fn music(kit: &Kit, events: &[Event]) -> Vec<MusicEvent> {
        let mut out: Vec<_> = events
            .iter()
            .map(|e| {
                let pad = &kit.pads[e.pad];
                (e.start, e.len, pad.instrument, pad.note, pad.tweaks, pad.voice, pad.sound.clone())
            })
            .collect();
        out.sort_by_key(|m| (m.0, m.2 as u8, m.3, m.1));
        out
    }

    fn demo_pattern() -> Pattern {
        let mut pattern = Pattern::default();
        pattern.tracks[0].instrument = InstrumentId::Square;
        pattern.tracks[0].octave = 5;
        pattern.tracks[0].steps[0] = Step::Note(72);
        pattern.tracks[0].steps[1] = Step::Tie;
        pattern.tracks[0].steps[4] = Step::Note(76);
        pattern.tracks[1].instrument = InstrumentId::Kick;
        pattern.tracks[1].octave = 2;
        pattern.tracks[1].steps[0] = Step::Note(36);
        pattern.tracks[1].steps[8] = Step::Note(36);
        pattern
    }

    #[test]
    fn round_trip_preserves_music() {
        let pattern = demo_pattern();
        let (kit, events) = compile(&pattern, false).unwrap();
        assert_eq!(events.len(), 4);
        assert_eq!(kit.pads.len(), 12);
        let back = decompile(&kit, &events).unwrap();
        assert_eq!(back.steps_per_beat, 4);
        let (kit2, events2) = compile(&back, false).unwrap();
        assert_eq!(music(&kit, &events), music(&kit2, &events2));
        assert_eq!(back, pattern);
    }

    #[test]
    fn muted_tracks_compile_only_when_included() {
        let mut pattern = demo_pattern();
        pattern.tracks[1].muted = true;
        let (_, events) = compile(&pattern, false).unwrap();
        assert_eq!(events.len(), 4);
        let (_, events) = compile(&pattern, true).unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(pad_count(&pattern, true), 2);
    }

    #[test]
    fn compile_enforces_pad_budget() {
        let mut pattern = Pattern::default();
        for i in 0..13 {
            pattern.tracks[i % TRACK_COUNT].steps[i / TRACK_COUNT] = Step::Note(60 + i as u8);
        }
        assert_eq!(pad_count(&pattern, false), 13);
        assert_eq!(compile(&pattern, false), Err(13));
    }

    #[test]
    fn decompile_rejects_off_grid_overlap_and_overflow() {
        let kit = Kit { grid: [3, 4], pads: vec![Pad { instrument: InstrumentId::Blip, note: 80, tweaks: Tweaks::default(), voice: None, sound: None }; 12] };
        assert!(decompile(&kit, &[Event { start: 10, len: 24, pad: 0 }]).is_none());
        assert_eq!(decompile(&kit, &[Event { start: 0, len: 12, pad: 0 }]).unwrap().steps_per_beat, 8);
        assert!(decompile(&kit, &[Event { start: 0, len: 24, pad: 0 }, Event { start: 12, len: 24, pad: 0 }]).is_none());
        assert!(decompile(&kit, &[Event { start: 96, len: 24, pad: 99 }]).is_none());
        let far = STEP_COUNT as u32 * 24;
        assert!(decompile(&kit, &[Event { start: far, len: 24, pad: 0 }]).is_none());
        let mut pads = Vec::new();
        for i in 0..TRACK_COUNT + 1 {
            pads.push(Pad { instrument: InstrumentId::ALL[i], note: 60, tweaks: Tweaks::default(), voice: None, sound: None });
        }
        while pads.len() < 12 {
            pads.push(pads[0].clone());
        }
        let kit_overflow = Kit { grid: [3, 4], pads };
        let events: Vec<Event> = (0..TRACK_COUNT as u32 + 1).map(|i| Event { start: i * 24, len: 24, pad: i as usize }).collect();
        assert!(decompile(&kit_overflow, &events).is_none());
    }

    #[test]
    fn custom_voices_survive_compile_round_trip() {
        use crate::engine::{LayeredVoice, VoiceParams};
        let mut pattern = Pattern::default();
        let custom_a = LayeredVoice { main: VoiceParams { fm_ratio: 1.0, fm_index: 2.0, ..VoiceParams::default() }, sub: None };
        let custom_b = LayeredVoice { main: VoiceParams { fm_ratio: 2.0, fm_index: 3.0, ..VoiceParams::default() }, sub: None };
        // Same instrument + tweaks on both tracks: only the custom voice differs.
        pattern.tracks[0].instrument = InstrumentId::Square;
        pattern.tracks[0].voice = Some(custom_a);
        pattern.tracks[0].steps[0] = Step::Note(72);
        pattern.tracks[1].instrument = InstrumentId::Square;
        pattern.tracks[1].voice = Some(custom_b);
        pattern.tracks[1].steps[4] = Step::Note(76);
        let (kit, events) = compile(&pattern, false).unwrap();
        assert_eq!(pad_count(&pattern, false), 2, "distinct customs must not merge");
        let back = decompile(&kit, &events).unwrap();
        let (kit2, events2) = compile(&back, false).unwrap();
        assert_eq!(music(&kit, &events), music(&kit2, &events2));
        let voices: Vec<_> = back.tracks.iter().filter(|t| t.steps.iter().any(|s| matches!(s, Step::Note(_)))).map(|t| t.voice).collect();
        assert_eq!(voices.len(), 2);
        assert!(voices.contains(&Some(custom_a)) && voices.contains(&Some(custom_b)));
    }

    #[test]
    fn empty_melody_decompiles_to_default_pattern() {
        let kit = Kit { grid: [3, 4], pads: vec![Pad { instrument: InstrumentId::Blip, note: 60, tweaks: Tweaks::default(), voice: None, sound: None }; 12] };
        let pattern = decompile(&kit, &[]).unwrap();
        assert_eq!(pattern.steps_per_beat, 4);
        assert!(pattern.tracks.iter().all(|t| t.steps.iter().all(|s| *s == Step::Empty)));
        let (_, events) = compile(&pattern, false).unwrap();
        assert!(events.is_empty());
    }
}
