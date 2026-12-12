//! Step-sequencer grid: 6 mono tracks x 16 steps.
//!
//! The grid is a live view over the stored kit + events music, with the last
//! decompiled pattern cached: grid edits mutate the cached rows and compile
//! them back, so track rows never permute. The cache is keyed by the exact
//! music + grid resolution, so tracker edits, resolution switches and file
//! opens transparently fall back to a fresh decompile with no extra sync.

use crate::model::pattern::{self, Pattern, STEP_COUNT, STEPS_MAX_PADS, Step, TRACK_COUNT};
use crate::model::{Event, InstrumentId, Kit, MelodyBody, Pad, Tweaks};
use crate::tui::app::App;
use crate::tui::create::CreateFocus;
use crate::tui::palette;
use crate::tui::voice::{VoiceEditor, ms_per_tick, note_name};
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

/// Piano-key entry: home-row keys to semitone offsets from the track C.
pub fn piano_semitone(key: char) -> Option<u8> {
    match key.to_ascii_lowercase() {
        'a' => Some(0),
        'w' => Some(1),
        's' => Some(2),
        'e' => Some(3),
        'd' => Some(4),
        'f' => Some(5),
        't' => Some(6),
        'g' => Some(7),
        'y' => Some(8),
        'h' => Some(9),
        'u' => Some(10),
        'j' => Some(11),
        'k' => Some(12),
        'o' => Some(13),
        'l' => Some(14),
        _ => None,
    }
}

pub fn is_piano_key(key: char) -> bool {
    piano_semitone(key).is_some()
}

/// Uppercase (Shift + key) piano keys only audition, they never write.
fn audition_only(key: char) -> bool {
    key.is_ascii_uppercase()
}

/// Beats shown by the fixed 16 columns at this resolution.
pub fn grid_beats(steps_per_beat: u32) -> u32 {
    STEP_COUNT as u32 / steps_per_beat.max(1)
}

pub fn resolution_label(steps_per_beat: u32) -> &'static str {
    match steps_per_beat {
        2 => "1/8",
        8 => "1/32",
        _ => "1/16",
    }
}

/// Derive step-editor state for a freshly opened melody: the first grid the
/// music fits plus per-track entry octaves. None means off-grid (tracker only).
pub fn open_state_for(body: &MelodyBody) -> Option<(u32, [i8; TRACK_COUNT])> {
    for steps_per_beat in [4, 8, 2] {
        if let Some(pattern) = pattern::decompile_with_spb(&body.kit, &body.events, steps_per_beat) {
            let mut octaves = [4; TRACK_COUNT];
            for (slot, track) in octaves.iter_mut().zip(pattern.tracks.iter()) {
                *slot = track.octave.clamp(0, 7);
            }
            return Some((steps_per_beat, octaves));
        }
    }
    None
}

/// Cached decompile of the open melody: grid edits mutate these rows instead
/// of re-decompiling, so tracks keep their slots. The cached pattern never
/// carries pending voices (stripped on store); mute and pending voices are
/// re-overlaid from the live editor state on every read.
#[derive(Debug, Clone)]
pub struct StepsCache {
    kit: Kit,
    events: Vec<Event>,
    res: u32,
    pattern: Pattern,
}

/// One undo entry: the music plus the exact grid rows it was shown with, so
/// undo/redo restores row order instead of re-sorting voices.
#[derive(Debug, Clone)]
pub struct UndoEntry {
    pub body: MelodyBody,
    pub pattern: Option<Pattern>,
    pub res: u32,
}

/// Snapshot the open melody for the undo stack, capturing the cached grid
/// rows when they still describe this exact music.
pub(crate) fn snapshot(app: &App) -> Option<UndoEntry> {
    let open = app.create.open.as_ref()?;
    let pattern = match app.create.steps_cache.as_ref() {
        Some(cache) if cache.kit == open.body.kit && cache.events == open.body.events && cache.res == app.create.steps_res => Some(cache.pattern.clone()),
        _ => None,
    };
    Some(UndoEntry { body: open.body.clone(), pattern, res: app.create.steps_res })
}

/// Restore the grid cache from an undo entry. A resolution switch since the
/// snapshot leaves the cache empty, forcing a fresh decompile.
pub(crate) fn restore_cache(app: &mut App, entry: &UndoEntry) {
    if entry.res != app.create.steps_res {
        return;
    }
    if let Some(pattern) = entry.pattern.clone() {
        app.create.steps_cache = Some(StepsCache { kit: entry.body.kit.clone(), events: entry.body.events.clone(), res: entry.res, pattern });
    }
}

/// The open melody at the user-chosen grid: the cached rows when they still
/// describe the music, else a fresh decompile. Mute flags and pending voices
/// are overlaid from the live editor state (kit + events cannot store them).
pub fn steps_pattern(app: &App) -> Option<Pattern> {
    let open = app.create.open.as_ref()?;
    let cached = match app.create.steps_cache.as_ref() {
        Some(cache) if cache.kit == open.body.kit && cache.events == open.body.events && cache.res == app.create.steps_res => Some(cache.pattern.clone()),
        _ => None,
    };
    let mut pattern = match cached {
        Some(pattern) => pattern,
        None => pattern::decompile_with_spb(&open.body.kit, &open.body.events, app.create.steps_res)?,
    };
    for (track, muted) in pattern.tracks.iter_mut().zip(app.create.steps_mute.iter()) {
        track.muted = *muted;
    }
    for (t, track) in pattern.tracks.iter_mut().enumerate() {
        let empty = !track.steps.iter().any(|s| matches!(s, Step::Note(_)));
        if empty && let Some(pending) = app.create.pending_voice[t].clone() {
            track.instrument = pending.instrument;
            track.tweaks = pending.tweaks;
            track.voice = pending.voice;
            track.sound = pending.sound;
        }
    }
    Some(pattern)
}

/// Apply an edited pattern: compile back to kit + events with undo support.
/// Muted tracks stay in the saved music; muting only affects the preview.
pub fn apply_pattern(app: &mut App, pattern: &Pattern) -> bool {
    let (kit, events) = match pattern::compile(pattern, false) {
        Ok(done) => done,
        Err(needed) => {
            app.status(format!("needs {needed} voices (max {STEPS_MAX_PADS}) — use Tracker"));
            return false;
        }
    };
    // Roundtrip guard: same-voice overlaps decompile to None and would strand
    // the grid on the off-grid screen — refuse with guidance instead.
    if pattern::decompile_with_spb(&kit, &events, pattern.steps_per_beat).is_none() {
        if let Some((a, b)) = find_voice_clash(pattern) {
            app.status(format!("TR{} and TR{} share one voice and overlap — change a voice (p) or move the notes", a + 1, b + 1));
        } else {
            app.status("that edit breaks the grid — use Tracker");
        }
        return false;
    }
    let Some(snapshot) = snapshot(app) else { return false };
    let Some(open) = app.create.open.as_mut() else { return false };
    app.create.undo.push(snapshot);
    open.body.kit = kit;
    open.body.events = events;
    open.dirty = true;
    for (t, track) in pattern.tracks.iter().enumerate() {
        if track.steps.iter().any(|s| matches!(s, Step::Note(_))) {
            app.create.pending_voice[t] = None;
            app.create.tracks_visible = app.create.tracks_visible.max(t + 1);
        }
    }
    store_cache(app, pattern);
    true
}

/// Cache the applied pattern as the grid's row order. Pending voices are
/// stripped before storing: they live in the editor state and are overlaid
/// on every read, so a stored overlay would go stale on voice changes.
fn store_cache(app: &mut App, pattern: &Pattern) {
    let Some(open) = app.create.open.as_ref() else { return };
    let mut pattern = pattern.clone();
    let blank = pattern::Track::default();
    for track in pattern.tracks.iter_mut() {
        if !track.steps.iter().any(|s| matches!(s, Step::Note(_))) {
            track.instrument = blank.instrument;
            track.tweaks = blank.tweaks;
            track.voice = blank.voice;
            track.sound = blank.sound.clone();
        }
    }
    app.create.steps_cache = Some(StepsCache { kit: open.body.kit.clone(), events: open.body.events.clone(), res: pattern.steps_per_beat, pattern });
}

/// Sounding runs (start, end-exclusive) of one step row, ties included.
fn track_runs_steps(steps: &[Step; STEP_COUNT]) -> Vec<(usize, usize)> {
    let mut runs = Vec::new();
    let mut s = 0;
    while s < STEP_COUNT {
        if matches!(steps[s], Step::Note(_)) {
            let mut end = s + 1;
            while end < STEP_COUNT && steps[end] == Step::Tie {
                end += 1;
            }
            runs.push((s, end));
            s = end;
        } else {
            s += 1;
        }
    }
    runs
}

/// First track pair sharing one voice with overlapping notes, if any.
fn find_voice_clash(pattern: &Pattern) -> Option<(usize, usize)> {
    for a in 0..TRACK_COUNT {
        for b in (a + 1)..TRACK_COUNT {
            let (ta, tb) = (&pattern.tracks[a], &pattern.tracks[b]);
            if ta.instrument != tb.instrument || ta.tweaks != tb.tweaks || ta.voice != tb.voice {
                continue;
            }
            let (ra, rb) = (track_runs_steps(&ta.steps), track_runs_steps(&tb.steps));
            if ra.iter().any(|&(s1, e1)| rb.iter().any(|&(s2, e2)| s1 < e2 && s2 < e1)) {
                return Some((a, b));
            }
        }
    }
    None
}

/// Raise the visible track count to fit the music (never hides).
pub fn fit_tracks_visible(app: &mut App) {
    if let Some(pattern) = steps_pattern(app) {
        let used = pattern.tracks.iter().filter(|t| t.steps.iter().any(|s| matches!(s, Step::Note(_)))).count();
        app.create.tracks_visible = app.create.tracks_visible.max(used.max(1));
    }
}

pub fn steps_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Up => app.create.step_track = app.create.step_track.saturating_sub(1),
        KeyCode::Down => app.create.step_track = (app.create.step_track + 1).min(app.create.tracks_visible.saturating_sub(1)),
        KeyCode::Left => app.create.step_pos = app.create.step_pos.saturating_sub(1),
        KeyCode::Right => app.create.step_pos = (app.create.step_pos + 1).min(STEP_COUNT - 1),
        KeyCode::Backspace => clear_step(app),
        KeyCode::Enter => open_track_editor(app),
        KeyCode::Char('t') => toggle_tie(app),
        KeyCode::Char('m') => toggle_mute(app),
        KeyCode::Char('z') => shift_octave(app, -1),
        KeyCode::Char('x') => shift_octave(app, 1),
        KeyCode::Char('g') => cycle_resolution(app),
        KeyCode::Char('-') => transpose_all(app, -1),
        KeyCode::Char('=') => transpose_all(app, 1),
        KeyCode::Char('_') => transpose_all(app, -12),
        KeyCode::Char('+') => transpose_all(app, 12),
        KeyCode::Char(c) => piano_press(app, c),
        _ => {}
    }
}

pub fn piano_press(app: &mut App, key: char) {
    let Some(semitone) = piano_semitone(key) else { return };
    if app.create.open.is_none() {
        return;
    }
    // Terminal key repeat: a held key must not rewrite or re-advance, but
    // different keys on the same track always retrigger (mono cut below).
    // Repeats refresh the window, so holding stays silent; terminals that
    // report releases clear it in release_audition for instant re-press.
    let now = std::time::Instant::now();
    if let Some((last, at)) = app.create.last_piano
        && last == key
        && now.duration_since(at) < std::time::Duration::from_millis(400)
    {
        app.create.last_piano = Some((key, now));
        return;
    }
    app.create.last_piano = Some((key, now));
    let track_idx = app.create.step_track;
    let Some(pattern) = steps_pattern(app) else {
        app.status("off-grid content — Tracker only (g tries another grid)");
        return;
    };
    let track = &pattern.tracks[track_idx];
    let pitch = 12 * (app.create.steps_octave[track_idx] as i16 + 1) + semitone as i16;
    let (lo, hi) = track.instrument.note_range();
    if pitch < lo as i16 || pitch > hi as i16 {
        app.status(format!("{} plays {}-{} — z/x octave", track.instrument.as_str(), note_name(lo), note_name(hi)));
        return;
    }
    let pitch = pitch as u8;
    // Audition exactly one step so the preview matches the placed note.
    let gate_ms = app.create.open.as_ref().map(|open| (pattern::step_ticks(app.create.steps_res) as f32 * ms_per_tick(open.body.tempo)) as u32).unwrap_or(120);
    app.audio.release_pad(track_idx);
    app.audio.tap_pad(track_idx, &Pad { instrument: track.instrument, note: pitch, tweaks: track.tweaks, voice: track.voice, sound: track.sound.clone() }, gate_ms);
    if audition_only(key) {
        return;
    }
    let mut edited = pattern.clone();
    edited.tracks[track_idx].steps[app.create.step_pos] = Step::Note(pitch);
    if apply_pattern(app, &edited) {
        let written = app.create.step_pos;
        app.create.step_pos = (written + 1).min(STEP_COUNT - 1);
        // Rows are stable, so the note lands where it was written; follow it
        // defensively in case a future edit path ever moves notes between rows.
        if let Some(landed) = steps_pattern(app)
            && let Some(found) = landed.tracks.iter().position(|t| t.steps[written] == Step::Note(pitch))
        {
            if found != track_idx {
                app.status(format!("same voice as TR{} — merged", found + 1));
            }
            app.create.step_track = found;
        }
    }
}

/// Stop track-audition voices (called on piano-key release).
pub fn release_audition(app: &mut App) {
    for slot in 0..TRACK_COUNT {
        app.audio.release_pad(slot);
    }
    app.create.last_piano = None;
}

pub fn clear_step(app: &mut App) {
    if app.create.open.is_none() {
        return;
    }
    let Some(mut pattern) = steps_pattern(app) else { return };
    let step = &mut pattern.tracks[app.create.step_track].steps[app.create.step_pos];
    if *step == Step::Empty {
        return;
    }
    *step = Step::Empty;
    apply_pattern(app, &pattern);
}

fn toggle_tie(app: &mut App) {
    if app.create.open.is_none() {
        return;
    }
    let Some(mut pattern) = steps_pattern(app) else { return };
    let pos = app.create.step_pos;
    let steps = &mut pattern.tracks[app.create.step_track].steps;
    match steps[pos] {
        Step::Empty => {
            if pos == 0 || !matches!(steps[pos - 1], Step::Note(_) | Step::Tie) {
                app.status("t extends the note on the left");
                return;
            }
            steps[pos] = Step::Tie;
        }
        Step::Tie => steps[pos] = Step::Empty,
        Step::Note(_) => {
            app.status("move right first — t extends the note on the left");
            return;
        }
    }
    apply_pattern(app, &pattern);
}

fn toggle_mute(app: &mut App) {
    if app.create.open.is_none() {
        return;
    }
    let track = app.create.step_track;
    app.create.steps_mute[track] = !app.create.steps_mute[track];
    app.status(format!("TR{} {}", track + 1, if app.create.steps_mute[track] { "muted" } else { "audible" }));
}

fn shift_octave(app: &mut App, delta: i8) {
    if app.create.open.is_none() {
        return;
    }
    let track_idx = app.create.step_track;
    let octave = app.create.steps_octave[track_idx].clamp(0, 7);
    let next = (octave + delta).clamp(0, 7);
    if next == octave {
        app.status("octave limit");
        return;
    }
    let Some(mut pattern) = steps_pattern(app) else { return };
    let track = &mut pattern.tracks[track_idx];
    let (lo, hi) = track.instrument.note_range();
    let shift = (next - octave) as i16 * 12;
    let mut moved = Vec::new();
    for (index, step) in track.steps.iter().enumerate() {
        if let Step::Note(note) = step {
            let pitched = *note as i16 + shift;
            if pitched < lo as i16 || pitched > hi as i16 {
                app.status(format!("TR{} notes would leave the {} range", track_idx + 1, track.instrument.as_str()));
                return;
            }
            moved.push((index, pitched as u8));
        }
    }
    for (index, note) in moved {
        track.steps[index] = Step::Note(note);
    }
    if apply_pattern(app, &pattern) {
        app.create.steps_octave[track_idx] = next;
    }
}

fn cycle_resolution(app: &mut App) {
    let Some(open) = app.create.open.as_ref() else { return };
    let next = match app.create.steps_res {
        4 => 8,
        8 => 2,
        _ => 4,
    };
    if pattern::decompile_with_spb(&open.body.kit, &open.body.events, next).is_some() {
        app.create.steps_res = next;
        app.status(format!("grid {} ({} beats in view)", resolution_label(next), grid_beats(next)));
    } else {
        app.status(format!("music does not fit the {} grid", resolution_label(next)));
    }
}

/// Transpose every grid note, clamping at instrument ranges (custom voices
/// keep their extended 0-127 range). Goes through the cached pattern so rows
/// keep their slots, exactly like any other grid edit.
fn transpose_all(app: &mut App, semitones: i32) {
    let Some(mut pattern) = steps_pattern(app) else { return };
    let mut clamped = 0;
    for track in pattern.tracks.iter_mut() {
        for step in track.steps.iter_mut() {
            if let Step::Note(note) = step {
                let shifted = *note as i32 + semitones;
                let next = if track.voice.is_none() {
                    let (lo, hi) = track.instrument.note_range();
                    shifted.clamp(lo as i32, hi as i32) as u8
                } else {
                    shifted.clamp(0, 127) as u8
                };
                if next as i32 != shifted {
                    clamped += 1;
                }
                *note = next;
            }
        }
    }
    if !apply_pattern(app, &pattern) {
        return;
    }
    app.audio.clear_cache();
    if clamped > 0 {
        app.status(format!("transposed ({clamped} notes hit range edge)"));
    }
}

/// Open the voice editor for the cursor track (Enter on the grid).
pub fn open_track_editor(app: &mut App) {
    if app.create.open.is_none() {
        return;
    }
    let Some(pattern) = steps_pattern(app) else {
        app.status("off-grid content — Tracker only");
        return;
    };
    if pattern::pad_count(&pattern, false) > STEPS_MAX_PADS {
        app.status("too many voices for steps — use Tracker");
        return;
    }
    let track_idx = app.create.step_track;
    let track = &pattern.tracks[track_idx];
    let hear = match track.steps[app.create.step_pos] {
        Step::Note(note) => note,
        _ => (12 * (app.create.steps_octave[track_idx] as i16 + 1)).clamp(0, 127) as u8,
    };
    let source = Pad { instrument: track.instrument, note: hear, tweaks: track.tweaks, voice: track.voice, sound: track.sound.clone() };
    app.create.editor = Some(VoiceEditor::open(track_idx, &source));
}

/// Apply the track voice editor: instrument + knobs to the whole track.
/// The audition pitch is never written to the steps. Returns false (with a
/// status message) to keep the editor open when the voice cannot apply.
pub fn apply_track_voice(app: &mut App, track_idx: usize, editor: &VoiceEditor) -> bool {
    apply_track_pad(app, track_idx, &editor.to_pad())
}

/// Voice a track shows in the UI: a parked pick wins on empty tracks,
/// so a send/load onto a noteless track is visible before the first note.
pub struct DisplayVoice {
    pub instrument: InstrumentId,
    pub sound: Option<String>,
    pub custom: bool,
    pub tweaks: Tweaks,
}

pub fn display_voice(app: &App, track_idx: usize, track: &pattern::Track) -> DisplayVoice {
    let empty = !track.steps.iter().any(|s| matches!(s, Step::Note(_)));
    if empty && let Some(pending) = app.create.pending_voice[track_idx.min(TRACK_COUNT - 1)].as_ref() {
        return DisplayVoice { instrument: pending.instrument, sound: pending.sound.clone(), custom: pending.voice.is_some(), tweaks: pending.tweaks };
    }
    DisplayVoice { instrument: track.instrument, sound: track.sound.clone(), custom: track.voice.is_some(), tweaks: track.tweaks }
}

/// Apply a voice pad to a track (from the editor or the track menu).
/// The audition pitch is never written to the steps. Returns false (with a
/// status message) when the voice cannot apply.
pub fn apply_track_pad(app: &mut App, track_idx: usize, voice: &Pad) -> bool {
    let Some(mut pattern) = steps_pattern(app) else {
        app.status("off-grid content — Tracker only");
        return false;
    };
    let track = &pattern.tracks[track_idx];
    if track.instrument == voice.instrument && track.tweaks == voice.tweaks && track.voice == voice.voice && track.sound == voice.sound {
        return true;
    }
    // Empty tracks have no pads to hold a voice: park it until the first note.
    if !track.steps.iter().any(|s| matches!(s, Step::Note(_))) {
        app.create.pending_voice[track_idx] = Some(voice.clone());
        app.status(format!("TR{} voice set — write a note to use it", track_idx + 1));
        return true;
    }
    // Custom voices render any MIDI note; only baked-in instruments keep a range.
    if voice.voice.is_none() {
        let (lo, hi) = voice.instrument.note_range();
        if track.steps.iter().any(|s| matches!(s, Step::Note(n) if *n < lo || *n > hi)) {
            app.status(format!("track notes out of {} range ({}-{}) — z/x octave first", voice.instrument.as_str(), note_name(lo), note_name(hi)));
            return false;
        }
    }
    let clash = pattern.tracks.iter().enumerate().position(|(i, t)| i != track_idx && t.steps.iter().any(|s| matches!(s, Step::Note(_))) && t.instrument == voice.instrument && t.tweaks == voice.tweaks && t.voice == voice.voice);
    if let Some(other) = clash {
        app.status(format!("TR{} already uses this voice", other + 1));
        return false;
    }
    let track = &mut pattern.tracks[track_idx];
    track.instrument = voice.instrument;
    track.tweaks = voice.tweaks;
    track.voice = voice.voice;
    track.sound = voice.sound.clone();
    app.create.pending_voice[track_idx] = None;
    if apply_pattern(app, &pattern) {
        app.audio.clear_cache();
    }
    // A failed compile (unreachable past the open gate) still closes the
    // editor so Esc can never trap the user; apply_pattern explains why.
    true
}

pub fn render_steps(frame: &mut Frame, app: &App, area: Rect) {
    let Some(open) = app.create.open.as_ref() else {
        let block = Block::default().title(" Steps ").borders(Borders::ALL);
        frame.render_widget(Paragraph::new(" no melody open — pick one in the Manager [1]").block(block), area);
        return;
    };
    let res = resolution_label(app.create.steps_res);
    let focused = app.create.focus == CreateFocus::Steps;
    let Some(pattern) = steps_pattern(app) else {
        let mut block = Block::default().title(format!(" Steps {res} · off-grid ")).borders(Borders::ALL);
        if focused {
            block = block.border_style(palette::accent());
        }
        let lines = vec![Line::from(" this melody needs off-grid timing or more voices than the grid holds,"), Line::from(" edit it in the Tracker below (Tab) — or press g to try another grid.")];
        frame.render_widget(Paragraph::new(lines).block(block), area);
        return;
    };
    let used = pattern::pad_count(&pattern, false);
    let mut block = Block::default().title(format!(" Steps {res} · {} beats · {used}/{STEPS_MAX_PADS} voices ", grid_beats(app.create.steps_res))).borders(Borders::ALL);
    if focused {
        block = block.border_style(palette::accent());
    }
    let play_step: Option<usize> = if app.create.preview_on {
        app.audio.position().and_then(|pos| {
            let tick = (pos.as_secs_f32() * 1000.0 / ms_per_tick(open.body.tempo)) as u32;
            let step = (tick / pattern::step_ticks(app.create.steps_res)) as usize;
            (step < STEP_COUNT).then_some(step)
        })
    } else {
        None
    };
    let mut lines = Vec::new();
    for (t, track) in pattern.tracks.iter().enumerate().take(app.create.tracks_visible.min(TRACK_COUNT)) {
        let selected_track = t == app.create.step_track;
        let marker = if selected_track { "▸" } else { " " };
        let mute = if track.muted { "M" } else { " " };
        let mut spans = vec![Span::raw(" "), Span::styled(format!("{marker}TR{} ", t + 1), if selected_track { palette::accent() } else { Style::default() }), Span::styled(format!("{:<6.6}", track.instrument.as_str()), palette::instrument_style(track.instrument)), Span::raw(format!(" o{} {mute} ", app.create.steps_octave[t]))];
        for (s, step) in track.steps.iter().enumerate() {
            let text = match step {
                Step::Note(note) => format!("{:<3}", note_name(*note)),
                Step::Tie => "───".to_string(),
                Step::Empty => "···".to_string(),
            };
            let mut style = if track.muted { palette::dim() } else { Style::default() };
            if Some(s) == play_step {
                style = palette::accent();
            }
            if selected_track && s == app.create.step_pos {
                style = palette::selected();
            }
            spans.push(Span::styled(text, style));
        }
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(Span::styled(" piano a-l write · Shift+key hear only · t tie · m mute · z/x octave · g grid · BKSP clear", palette::dim())));
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piano_map_is_chromatic() {
        let keys = ['a', 'w', 's', 'e', 'd', 'f', 't', 'g', 'y', 'h', 'u', 'j', 'k', 'o', 'l'];
        for (index, key) in keys.iter().enumerate() {
            assert_eq!(piano_semitone(*key), Some(index as u8));
            assert_eq!(piano_semitone(key.to_ascii_uppercase()), Some(index as u8));
        }
        assert_eq!(piano_semitone('q'), None);
        assert_eq!(piano_semitone(' '), None);
    }

    #[test]
    fn uppercase_means_audition_only() {
        assert!(audition_only('A'));
        assert!(!audition_only('a'));
    }
}
