use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};
use std::collections::HashMap;

use crate::model::{Event, InstrumentId, Kit, Pad};
use crate::tui::app::App;
use crate::tui::palette;
use crate::tui::popup::centered;
use ratatui::widgets::Clear;

const NOTE_NAMES: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

pub fn note_name(note: u8) -> String {
    format!("{}{}", NOTE_NAMES[(note % 12) as usize], (note / 12) as i16 - 1)
}

pub fn parse_note(text: &str) -> Option<u8> {
    let text = text.trim();
    if let Ok(number) = text.parse::<u8>() {
        return Some(number);
    }
    let upper = text.to_ascii_uppercase();
    let mut chars = upper.chars();
    let base = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest: String = chars.collect();
    let (accidental, octave_text) = if let Some(octave) = rest.strip_prefix('#') {
        (1i16, octave)
    } else if let Some(octave) = rest.strip_prefix('B') {
        (-1i16, octave)
    } else {
        (0i16, rest.as_str())
    };
    if octave_text.is_empty() {
        return None;
    }
    let octave: i16 = octave_text.parse().ok()?;
    let midi = (octave + 1) * 12 + base + accidental;
    u8::try_from(midi).ok()
}

pub fn ms_per_tick(tempo: u32) -> f32 {
    60_000.0 / 96.0 / tempo.max(1) as f32
}

pub fn pad_flash(events: &[Event], tempo: u32, position_ms: u64) -> HashMap<usize, f32> {
    let mut flashes = HashMap::new();
    let mpt = ms_per_tick(tempo);
    for event in events {
        let start = event.start as f32 * mpt;
        let end = (event.start + event.len) as f32 * mpt + 200.0;
        let pos = position_ms as f32;
        if pos >= start && pos < end {
            let intensity = 1.0 - (pos - start) / (end - start).max(1.0);
            flashes.entry(event.pad).and_modify(|v: &mut f32| *v = v.max(intensity)).or_insert(intensity);
        }
    }
    flashes
}

pub fn render_pads(frame: &mut Frame, area: Rect, kit: &Kit, keymap: &[String], selected: usize, flashes: &HashMap<usize, f32>, compact: bool) {
    let rows = kit.grid[0].max(1) as usize;
    let cols = kit.grid[1].max(1) as usize;
    let row_layout = ratatui::layout::Layout::vertical(vec![Constraint::Fill(1); rows]).split(area);
    for row in 0..rows {
        let cells = ratatui::layout::Layout::horizontal(vec![Constraint::Fill(1); cols]).split(row_layout[row]);
        for col in 0..cols {
            let index = row * cols + col;
            let Some(pad) = kit.pads.get(index) else { continue };
            let flash = flashes.get(&index).cloned().unwrap_or(0.0);
            let key_hint = keymap.get(index).map(String::as_str).unwrap_or("?");
            let title = format!(" {} ", note_name(pad.note));
            let mut block = Block::default().borders(Borders::ALL).title(title);
            if index == selected {
                block = block.border_style(palette::accent());
            } else if flash > 0.05 {
                block = block.border_style(palette::instrument_style(pad.instrument));
            }
            let label = if compact { pad.instrument.as_str().to_string() } else { format!("{}\n[{}]", pad.instrument.as_str(), key_hint) };
            let mut style = palette::instrument_style(pad.instrument);
            if flash > 0.05 {
                style = style.bg(ratatui::style::Color::Rgb((flash * 60.0) as u8, (flash * 40.0) as u8, (flash * 20.0) as u8));
            }
            let inner = block.inner(cells[col]);
            frame.render_widget(block, cells[col]);
            frame.render_widget(Paragraph::new(label).style(style).alignment(ratatui::layout::Alignment::Center), inner);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorRow {
    Instrument(usize),
    Note,
    Knob(usize),
}

pub const KNOB_NAMES: [&str; 7] = ["level", "brightness", "decay", "detune", "grit", "pan", "reso"];
pub const KNOB_DEFAULTS: [u8; 7] = [100, 50, 50, 50, 50, 50, 0];

#[derive(Debug, Clone)]
pub struct PadEditor {
    pub pad: usize,
    /// Step-track voice mode: edits apply to the whole track on close,
    /// and the note row only sets the audition pitch.
    pub track: Option<usize>,
    pub instrument: InstrumentId,
    pub note: u8,
    pub note_text: String,
    pub knobs: [u8; 7],
    pub row: usize,
    pub knobs_open: bool,
}

impl PadEditor {
    pub fn open(pad: usize, source: &Pad) -> Self {
        Self { pad, track: None, instrument: source.instrument, note: source.note, note_text: note_name(source.note), knobs: [source.tweaks.level, source.tweaks.brightness, source.tweaks.decay, source.tweaks.detune, source.tweaks.grit, source.tweaks.pan, source.tweaks.reso], row: 0, knobs_open: false }
    }

    pub fn open_track(track: usize, source: &Pad) -> Self {
        let mut editor = Self::open(0, source);
        editor.track = Some(track);
        editor
    }

    fn rows(&self) -> Vec<EditorRow> {
        let mut rows: Vec<EditorRow> = (0..InstrumentId::ALL.len()).map(EditorRow::Instrument).collect();
        rows.push(EditorRow::Note);
        if self.knobs_open {
            rows.extend((0..KNOB_NAMES.len()).map(EditorRow::Knob));
        }
        rows
    }

    fn current_row(&self) -> EditorRow {
        self.rows()[self.row.min(self.rows().len() - 1)]
    }

    pub fn to_pad(&self) -> Pad {
        Pad { instrument: self.instrument, note: self.note, tweaks: crate::model::Tweaks { level: self.knobs[0], brightness: self.knobs[1], decay: self.knobs[2], detune: self.knobs[3], grit: self.knobs[4], pan: self.knobs[5], reso: self.knobs[6] } }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PadEditOutcome {
    Pending,
    Closed,
    LoadSound,
    SaveSound,
}

pub fn handle_editor_key(app: &mut App, editor: &mut PadEditor, key: KeyEvent) -> PadEditOutcome {
    match key.code {
        KeyCode::Esc | KeyCode::Enter => return PadEditOutcome::Closed,
        KeyCode::Up => editor.row = editor.row.saturating_sub(1),
        KeyCode::Down => editor.row = (editor.row + 1).min(editor.rows().len() - 1),
        KeyCode::Char('k') => {
            editor.knobs_open = !editor.knobs_open;
            if editor.knobs_open {
                editor.row = crate::model::InstrumentId::ALL.len() + 1;
            }
            editor.row = editor.row.min(editor.rows().len() - 1);
        }
        KeyCode::Char('l') => return PadEditOutcome::LoadSound,
        KeyCode::Char('s') => return PadEditOutcome::SaveSound,
        KeyCode::Char('-') | KeyCode::Char('_') => nudge(app, editor, -1),
        KeyCode::Char('+') | KeyCode::Char('=') => nudge(app, editor, 1),
        KeyCode::PageUp => shift_octave(app, editor, 1),
        KeyCode::PageDown => shift_octave(app, editor, -1),
        KeyCode::Char('0') => reset_knob(app, editor),
        KeyCode::Backspace => {
            if matches!(editor.current_row(), EditorRow::Note) {
                editor.note_text.pop();
                apply_note_text(app, editor);
            }
        }
        KeyCode::Char(c) if matches!(editor.current_row(), EditorRow::Note) && editor.note_text.len() < 5 => {
            editor.note_text.push(c);
            apply_note_text(app, editor);
        }
        _ => {}
    }
    if let EditorRow::Instrument(i) = editor.current_row() {
        let id = InstrumentId::ALL[i.min(InstrumentId::ALL.len().saturating_sub(1))];
        if id != editor.instrument {
            editor.instrument = id;
            apply_live(app, editor);
        }
    }
    PadEditOutcome::Pending
}

fn nudge(app: &mut App, editor: &mut PadEditor, dir: i32) {
    match editor.current_row() {
        EditorRow::Note => {
            editor.note = (editor.note as i32 + dir).clamp(0, 127) as u8;
            editor.note_text = note_name(editor.note);
            apply_live(app, editor);
        }
        EditorRow::Knob(k) => {
            editor.knobs[k] = (editor.knobs[k] as i32 + dir * 5).clamp(0, 100) as u8;
            apply_live(app, editor);
        }
        EditorRow::Instrument(_) => {}
    }
}

fn shift_octave(app: &mut App, editor: &mut PadEditor, dir: i32) {
    if matches!(editor.current_row(), EditorRow::Note) {
        editor.note = (editor.note as i32 + dir * 12).clamp(0, 127) as u8;
        editor.note_text = note_name(editor.note);
        apply_live(app, editor);
    }
}

fn reset_knob(app: &mut App, editor: &mut PadEditor) {
    if let EditorRow::Knob(k) = editor.current_row() {
        editor.knobs[k] = KNOB_DEFAULTS[k];
        apply_live(app, editor);
    }
}

fn apply_note_text(app: &mut App, editor: &mut PadEditor) {
    if let Some(note) = parse_note(&editor.note_text) {
        editor.note = note;
        apply_live(app, editor);
    }
}

fn apply_live(app: &mut App, editor: &PadEditor) {
    let pad = editor.to_pad();
    app.audio.clear_cache();
    app.audio.play_pad(&pad);
    if editor.track.is_some() {
        return;
    }
    if let Some(open) = app.create.open.as_mut()
        && let Some(slot) = open.body.kit.pads.get_mut(editor.pad)
    {
        *slot = pad;
        open.dirty = true;
    }
}

pub fn render_editor(frame: &mut Frame, area: Rect, editor: &PadEditor) {
    let rows = editor.rows();
    let popup = centered(area, 44, (rows.len() + 6).min(22) as u16);
    frame.render_widget(Clear, popup);
    let visible = (popup.height as usize).saturating_sub(3);
    let start = editor.row.saturating_sub(visible.saturating_sub(1)).min(rows.len().saturating_sub(visible));
    let more_above = start > 0;
    let more_below = start + visible < rows.len();
    let target = match editor.track {
        Some(t) => format!("Track TR{} voice", t + 1),
        None => format!("Pad {}", editor.pad),
    };
    let mut lines = vec![Line::from(format!("{target}  (l load, s save, k knobs){}{}", if more_above { " ↑" } else { "" }, if more_below { " ↓" } else { "" }))];
    for (i, row) in rows.iter().enumerate().skip(start).take(visible) {
        let style: Style = if i == editor.row { palette::selected() } else { Style::default() };
        let line = match row {
            EditorRow::Instrument(idx) => {
                let id = InstrumentId::ALL[(*idx).min(InstrumentId::ALL.len().saturating_sub(1))];
                let mark = if id == editor.instrument { "●" } else { "○" };
                Line::from(format!("{mark} {}", id.as_str())).style(style)
            }
            EditorRow::Note => {
                let label = if editor.track.is_some() { "hear (audition only)" } else { "note" };
                Line::from(format!("{label}: {}▌", editor.note_text)).style(style)
            }
            EditorRow::Knob(k) => {
                let value = editor.knobs[*k];
                let changed = if value == KNOB_DEFAULTS[*k] { " " } else { "*" };
                let filled = (value as usize * 10) / 100;
                Line::from(format!("{}{}: {:<10} {:>3}", changed, KNOB_NAMES[*k], "▓".repeat(filled) + &"░".repeat(10 - filled), value)).style(style)
            }
        };
        lines.push(line);
    }
    let title = if editor.track.is_some() { "Edit track voice" } else { "Edit pad" };
    let widget = Paragraph::new(lines).block(Block::default().title(title).borders(Borders::ALL));
    frame.render_widget(widget, popup);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_names_round_trip() {
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(69), "A4");
        assert_eq!(parse_note("C4"), Some(60));
        assert_eq!(parse_note("c#4"), Some(61));
        assert_eq!(parse_note("Db4"), Some(61));
        assert_eq!(parse_note("60"), Some(60));
        assert_eq!(parse_note("xyz"), None);
    }
}
