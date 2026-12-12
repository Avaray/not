use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Row, Table, TableState};

use crate::model::{Event, MelodyBody};
use crate::tui::app::App;
use crate::tui::palette;
use crate::tui::voice::{ms_per_tick, note_name};

pub const SNAPS: [(&str, u32); 5] = [("1/4", 96), ("1/8", 48), ("1/16", 24), ("1/32", 12), ("off", 1)];

pub fn max_tick(tempo: u32) -> u32 {
    (tempo.max(1) as f32 * 96.0 * crate::engine::render::MELODY_MAX_SEC / 60.0) as u32
}

pub fn fmt_time(ticks: u32, tempo: u32) -> String {
    format!("{:.2}s", ticks as f32 * ms_per_tick(tempo) / 1000.0)
}

pub fn sorted_events(body: &MelodyBody) -> Vec<(usize, &Event)> {
    let mut indexed: Vec<(usize, &Event)> = body.events.iter().enumerate().collect();
    indexed.sort_by_key(|(_, e)| (e.start, e.pad));
    indexed
}

fn overlaps(body: &MelodyBody, ignore: Option<usize>, pad: usize, start: u32, len: u32) -> bool {
    body.events.iter().enumerate().any(|(i, e)| {
        if Some(i) == ignore || e.pad != pad {
            return false;
        }
        start < e.start + e.len && e.start < start + len
    })
}

pub fn quantize(tick: u32, snap: u32) -> u32 {
    if snap <= 1 { tick } else { (tick + snap / 2) / snap * snap }
}

pub fn end_tick(body: &MelodyBody) -> u32 {
    body.events.iter().map(|e| e.start + e.len).max().unwrap_or(0)
}

pub fn add_event(body: &mut MelodyBody, pad: usize, at_tick: u32, snap_idx: usize) -> bool {
    if body.events.len() >= crate::model::EVENTS_MAX || pad >= body.kit.pads.len() {
        return false;
    }
    let step = SNAPS[snap_idx.min(4)].1;
    let start = quantize(at_tick, step);
    let len = step.max(12);
    if start + len > max_tick(body.tempo) || overlaps(body, None, pad, start, len) {
        return false;
    }
    body.events.push(Event { start, len, pad });
    true
}

pub fn move_event(body: &mut MelodyBody, sorted_pos: usize, dticks: i32) -> bool {
    let sorted = sorted_events(body);
    let Some((real, event)) = sorted.get(sorted_pos) else { return false };
    let real = *real;
    let start = (event.start as i32 + dticks).max(0) as u32;
    if start == event.start || start + event.len > max_tick(body.tempo) || overlaps(body, Some(real), event.pad, start, event.len) {
        return false;
    }
    body.events[real].start = start;
    true
}

pub fn resize_event(body: &mut MelodyBody, sorted_pos: usize, dticks: i32) -> bool {
    let sorted = sorted_events(body);
    let Some((real, event)) = sorted.get(sorted_pos) else { return false };
    let real = *real;
    let len = (event.len as i32 + dticks).max(1) as u32;
    if len == event.len || event.start + len > max_tick(body.tempo) || overlaps(body, Some(real), event.pad, event.start, len) {
        return false;
    }
    body.events[real].len = len;
    true
}

pub fn change_event_pad(body: &mut MelodyBody, sorted_pos: usize, dpad: i32) -> bool {
    let sorted = sorted_events(body);
    let Some((real, event)) = sorted.get(sorted_pos) else { return false };
    let real = *real;
    let count = body.kit.pads.len() as i32;
    if count == 0 {
        return false;
    }
    let pad = (event.pad as i32 + dpad).rem_euclid(count) as usize;
    if pad == event.pad || overlaps(body, Some(real), pad, event.start, event.len) {
        return false;
    }
    body.events[real].pad = pad;
    true
}

pub fn delete_sorted(body: &mut MelodyBody, mut positions: Vec<usize>) {
    positions.sort_unstable();
    positions.dedup();
    let sorted = sorted_events(body);
    let mut real: Vec<usize> = positions.into_iter().filter_map(|pos| sorted.get(pos).map(|(real, _)| *real)).collect();
    real.sort_unstable_by(|a, b| b.cmp(a));
    for index in real {
        body.events.remove(index);
    }
}

pub fn duplicate_sorted(body: &mut MelodyBody, positions: &[usize], snap_idx: usize) -> bool {
    let step = SNAPS[snap_idx.min(4)].1.max(12);
    let sorted = sorted_events(body);
    let mut copies: Vec<Event> = Vec::new();
    for pos in positions {
        let Some((_, event)) = sorted.get(*pos) else { continue };
        let mut start = event.start + step;
        let mut tries = 0;
        while overlaps(body, None, event.pad, start, event.len) && tries < 64 {
            start += step;
            tries += 1;
        }
        if start + event.len > max_tick(body.tempo) || body.events.len() + copies.len() >= crate::model::EVENTS_MAX {
            return false;
        }
        copies.push(Event { start, len: event.len, pad: event.pad });
    }
    body.events.extend(copies);
    true
}

#[allow(clippy::too_many_arguments)]
pub fn render(frame: &mut Frame, area: Rect, body: &MelodyBody, selected: usize, multi: &[usize], snap_idx: usize, play_tick: Option<u32>, time_cursor: u32, compact: bool) {
    let sorted = sorted_events(body);
    let header = if compact { vec!["#", "time", "vox", "note", "len"] } else { vec!["#", "time", "vox", "instr", "note", "len"] };
    let rows: Vec<Row> = sorted
        .iter()
        .enumerate()
        .map(|(pos, (_, event))| {
            let pad = body.kit.pads.get(event.pad);
            let (instr, note) = pad.map(|p| (p.instrument.as_str().to_string(), note_name(p.note))).unwrap_or(("—".to_string(), "—".to_string()));
            let marker = if multi.contains(&pos) { "*" } else { " " };
            let mut row = if compact { Row::new(vec![format!("{marker}{}", pos + 1), fmt_time(event.start, body.tempo), event.pad.to_string(), note, fmt_time(event.len, body.tempo)]) } else { Row::new(vec![format!("{marker}{}", pos + 1), fmt_time(event.start, body.tempo), event.pad.to_string(), instr, note, fmt_time(event.len, body.tempo)]) };
            if let Some(tick) = play_tick
                && tick >= event.start
                && tick < event.start + event.len
            {
                row = row.style(palette::accent());
            }
            row
        })
        .collect();
    let widths = if compact {
        vec![ratatui::layout::Constraint::Length(4), ratatui::layout::Constraint::Length(8), ratatui::layout::Constraint::Length(5), ratatui::layout::Constraint::Length(6), ratatui::layout::Constraint::Length(8)]
    } else {
        vec![ratatui::layout::Constraint::Length(4), ratatui::layout::Constraint::Length(8), ratatui::layout::Constraint::Length(5), ratatui::layout::Constraint::Fill(1), ratatui::layout::Constraint::Length(6), ratatui::layout::Constraint::Length(8)]
    };
    let total_ms = end_tick(body) as f32 * ms_per_tick(body.tempo);
    let title = format!(" Tracker [snap {}] cursor {} total {:.1}s/{:.0}s ", SNAPS[snap_idx.min(4)].0, fmt_time(time_cursor, body.tempo), total_ms / 1000.0, crate::engine::render::MELODY_MAX_SEC);
    let table = Table::new(rows, widths).header(Row::new(header).style(palette::dim())).row_highlight_style(palette::selected());
    let mut state = TableState::default();
    if !sorted.is_empty() {
        state.select(Some(selected.min(sorted.len() - 1)));
    }
    frame.render_widget(Block::default().borders(Borders::ALL).title(title), area);
    frame.render_stateful_widget(table, crate::tui::inner_pad(area), &mut state);
    if sorted.is_empty() {
        let hint = Line::from("empty — Ins adds an event at the cursor");
        let y = area.y + area.height / 2;
        frame.render_widget(ratatui::widgets::Paragraph::new(hint).alignment(ratatui::layout::Alignment::Center), Rect::new(area.x, y, area.width, 1));
    }
}

pub fn handle_mouse(app: &mut App, body: &MelodyBody, area: Rect, col: u16, row: u16) {
    let inner = crate::tui::inner_pad(area);
    if row <= inner.y || row >= inner.y + inner.height || col < inner.x || col >= inner.x + inner.width {
        return;
    }
    let i = (row - inner.y - 1) as usize;
    if i < sorted_events(body).len() {
        app.create.track_selected = i;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{InstrumentId, Kit, MelodyBody, Pad, Repeat, Tweaks};

    fn body() -> MelodyBody {
        MelodyBody { description: String::new(), tempo: 120, volume: 1.0, repeat: Repeat::default(), kit: Kit { grid: [3, 4], pads: vec![Pad { instrument: InstrumentId::Blip, note: 84, tweaks: Tweaks::default(), voice: None, sound: None }; 12] }, events: vec![], track_meta: Default::default(), tracks_shown: 0 }
    }

    #[test]
    fn add_move_resize_reject_overlap() {
        let mut body = body();
        assert!(add_event(&mut body, 0, 0, 2));
        assert!(!add_event(&mut body, 0, 0, 2));
        assert!(add_event(&mut body, 1, 0, 2));
        assert!(!move_event(&mut body, 1, -1000));
        assert!(resize_event(&mut body, 0, 24));
        assert!(!change_event_pad(&mut body, 1, -1));
    }

    #[test]
    fn duplicate_offsets_and_delete_removes() {
        let mut body = body();
        add_event(&mut body, 0, 0, 2);
        assert!(duplicate_sorted(&mut body, &[0], 2));
        assert_eq!(body.events.len(), 2);
        delete_sorted(&mut body, vec![0, 1]);
        assert!(body.events.is_empty());
    }
}
