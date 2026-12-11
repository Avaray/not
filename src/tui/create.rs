use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::model::{MelodyBody, is_valid_name};
use crate::tui::app::App;
use crate::tui::pads::{self, PadEditOutcome, PadEditor, ms_per_tick, pad_flash};
use crate::tui::palette;
use crate::tui::popup::{Confirm, ListSelect, Popup, PopupOutcome, PopupValue, TextInput};
use crate::tui::tracker::{self, SNAPS};
use crate::tui::undo::UndoStack;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreateFocus {
    #[default]
    Pads,
    Tracker,
    Transport,
}

#[derive(Debug, Clone)]
pub struct OpenMelody {
    pub name: String,
    pub body: MelodyBody,
    pub dirty: bool,
}

#[derive(Debug)]
pub struct CreateState {
    pub open: Option<OpenMelody>,
    pub focus: CreateFocus,
    pub pad_selected: usize,
    pub track_selected: usize,
    pub track_multi: Vec<usize>,
    pub time_cursor: u32,
    pub snap_idx: usize,
    pub transport_field: usize,
    pub loop_preview: bool,
    pub preview_on: bool,
    pub popup: Option<Popup>,
    pub popup_action: Option<CreatePopupAction>,
    pub editor: Option<PadEditor>,
    pub undo: UndoStack<MelodyBody>,
}

impl Default for UndoStack<MelodyBody> {
    fn default() -> Self {
        UndoStack::new(100)
    }
}

impl Default for CreateState {
    fn default() -> Self {
        Self { open: None, focus: CreateFocus::Pads, pad_selected: 0, track_selected: 0, track_multi: Vec::new(), time_cursor: 0, snap_idx: 2, transport_field: 0, loop_preview: false, preview_on: false, popup: None, popup_action: None, editor: None, undo: UndoStack::new(100) }
    }
}

#[derive(Debug, Clone)]
pub enum CreatePopupAction {
    ApplyPreset { options: Vec<String>, factory: Vec<bool> },
    SavePreset,
    Rename,
    Duplicate,
    DeleteConfirm,
    ExportJson,
    ExportWav,
    Import,
    NewMelody,
    LoadSound { editor: PadEditor, options: Vec<String>, factory: Vec<bool> },
    SaveSound { editor: PadEditor },
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if let Some(mut editor) = app.create.editor.take() {
        match pads::handle_editor_key(app, &mut editor, key) {
            PadEditOutcome::Pending => app.create.editor = Some(editor),
            PadEditOutcome::Closed => {}
            PadEditOutcome::LoadSound => {
                let (options, factory) = app.all_sound_names();
                app.create.popup = Some(Popup::List(ListSelect::new("Load sound", options.clone())));
                app.create.popup_action = Some(CreatePopupAction::LoadSound { editor, options, factory });
            }
            PadEditOutcome::SaveSound => {
                app.create.popup = Some(Popup::Text(TextInput::new("Save sound as", "")));
                app.create.popup_action = Some(CreatePopupAction::SaveSound { editor });
            }
        }
        return;
    }
    if let Some(popup) = app.create.popup.as_mut() {
        match popup.handle_key(key) {
            PopupOutcome::Pending => {}
            PopupOutcome::Cancelled => {
                app.create.popup = None;
                if let Some(CreatePopupAction::LoadSound { editor, .. }) | Some(CreatePopupAction::SaveSound { editor }) = app.create.popup_action.take() {
                    app.create.editor = Some(editor);
                } else {
                    app.create.popup_action = None;
                }
            }
            PopupOutcome::Done(value) => {
                let action = app.create.popup_action.take();
                app.create.popup = None;
                if let Some(action) = action {
                    apply_popup(app, action, value);
                }
            }
        }
        return;
    }
    if app.create.open.is_none() {
        if let KeyCode::Char('N') = key.code {
            app.create.popup = Some(Popup::Text(TextInput::new("New melody", "")));
            app.create.popup_action = Some(CreatePopupAction::NewMelody);
        }
        return;
    }
    match key.code {
        KeyCode::Tab => {
            app.create.focus = match app.create.focus {
                CreateFocus::Pads => CreateFocus::Tracker,
                CreateFocus::Tracker => CreateFocus::Transport,
                CreateFocus::Transport => CreateFocus::Pads,
            };
        }
        KeyCode::Char(' ') => toggle_preview(app),
        KeyCode::Char('l') => {
            app.create.loop_preview = !app.create.loop_preview;
            app.status(if app.create.loop_preview { "loop on" } else { "loop off" });
        }
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => save_open(app),
        KeyCode::Char('z') if key.modifiers.contains(KeyModifiers::CONTROL) => undo(app),
        KeyCode::Char('y') if key.modifiers.contains(KeyModifiers::CONTROL) => redo(app),
        KeyCode::Char('n') => {
            app.create.popup = Some(Popup::Text(TextInput::new("Rename melody", "")));
            app.create.popup_action = Some(CreatePopupAction::Rename);
        }
        KeyCode::Char('N') => {
            app.create.popup = Some(Popup::Text(TextInput::new("New melody", "")));
            app.create.popup_action = Some(CreatePopupAction::NewMelody);
        }
        KeyCode::Char('d') if app.create.focus != CreateFocus::Pads => {
            app.create.popup = Some(Popup::Text(TextInput::new("Duplicate as", "")));
            app.create.popup_action = Some(CreatePopupAction::Duplicate);
        }
        KeyCode::Delete => {
            if app.create.focus == CreateFocus::Tracker {
                tracker_delete(app);
            } else {
                let name = app.create.open.as_ref().map(|o| o.name.clone()).unwrap_or_default();
                app.create.popup = Some(Popup::Confirm(Confirm { message: format!("Delete melody '{name}'?") }));
                app.create.popup_action = Some(CreatePopupAction::DeleteConfirm);
            }
        }
        KeyCode::Char('e') if app.create.focus != CreateFocus::Pads => {
            app.create.popup = Some(Popup::Text(TextInput::new("Export to", "")));
            app.create.popup_action = Some(CreatePopupAction::ExportJson);
        }
        KeyCode::Char('r') if app.create.focus != CreateFocus::Pads => {
            app.create.popup = Some(Popup::Text(TextInput::new("Export to", "")));
            app.create.popup_action = Some(CreatePopupAction::ExportWav);
        }
        KeyCode::Char('i') if app.create.focus != CreateFocus::Pads => {
            app.create.popup = Some(Popup::Text(TextInput::new("Import file", "")));
            app.create.popup_action = Some(CreatePopupAction::Import);
        }
        _ => match app.create.focus {
            CreateFocus::Pads => pads_key(app, key),
            CreateFocus::Tracker => tracker_key(app, key),
            CreateFocus::Transport => transport_key(app, key),
        },
    }
}

fn pads_key(app: &mut App, key: KeyEvent) {
    let cols = app.create.open.as_ref().map(|o| o.body.kit.grid[1].max(1) as usize).unwrap_or(4);
    let count = app.create.open.as_ref().map(|o| o.body.kit.pads.len()).unwrap_or(12);
    match key.code {
        KeyCode::Left => app.create.pad_selected = app.create.pad_selected.saturating_sub(1),
        KeyCode::Right => app.create.pad_selected = (app.create.pad_selected + 1).min(count - 1),
        KeyCode::Up => app.create.pad_selected = app.create.pad_selected.saturating_sub(cols),
        KeyCode::Down => app.create.pad_selected = (app.create.pad_selected + cols).min(count - 1),
        KeyCode::Enter => {
            if let Some(open) = &app.create.open
                && let Some(pad) = open.body.kit.pads.get(app.create.pad_selected).cloned()
            {
                app.create.undo.push(open.body.clone());
                app.create.editor = Some(PadEditor::open(app.create.pad_selected, &pad));
            }
        }
        KeyCode::Char('t') => {
            let (options, factory) = app.all_preset_names();
            app.create.popup = Some(Popup::List(ListSelect::new("Apply preset", options.clone())));
            app.create.popup_action = Some(CreatePopupAction::ApplyPreset { options, factory });
        }
        KeyCode::Char('T') => {
            app.create.popup = Some(Popup::Text(TextInput::new("Save preset as", "")));
            app.create.popup_action = Some(CreatePopupAction::SavePreset);
        }
        KeyCode::Char(c) if key.modifiers.is_empty() => {
            let keymap = app.keymap();
            if let Some(index) = keymap.iter().position(|k| k == &c.to_string()) {
                app.create.pad_selected = index.min(count - 1);
                if let Some(open) = &app.create.open
                    && let Some(pad) = open.body.kit.pads.get(index).cloned()
                {
                    app.audio.play_pad(&pad);
                }
            }
        }
        _ => {}
    }
}

fn tracker_key(app: &mut App, key: KeyEvent) {
    let step = SNAPS[app.create.snap_idx.min(4)].1.max(1) as i32;
    match key.code {
        KeyCode::Up => app.create.track_selected = app.create.track_selected.saturating_sub(1),
        KeyCode::Down => {
            let len = app.create.open.as_ref().map(|o| o.body.events.len()).unwrap_or(0);
            app.create.track_selected = (app.create.track_selected + 1).min(len.saturating_sub(1));
        }
        KeyCode::Left => app.create.time_cursor = app.create.time_cursor.saturating_sub(step as u32),
        KeyCode::Right => app.create.time_cursor += step as u32,
        KeyCode::Insert => {
            mutate(app, |open| {
                let pad = open.pad_selected;
                tracker::add_event(open.body, pad, open.time_cursor, open.snap_idx)
            });
        }
        KeyCode::Delete => tracker_delete(app),
        KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let mut positions = app.create.track_multi.clone();
            positions.push(app.create.track_selected);
            mutate(app, |open| tracker::duplicate_sorted(open.body, &positions, open.snap_idx));
            app.create.track_multi.clear();
        }
        KeyCode::Char('[') => {
            mutate(app, |open| tracker::move_event(open.body, open.track_selected, -step));
        }
        KeyCode::Char(']') => {
            mutate(app, |open| tracker::move_event(open.body, open.track_selected, step));
        }
        KeyCode::Char('+') | KeyCode::Char('=') => {
            mutate(app, |open| tracker::resize_event(open.body, open.track_selected, step));
        }
        KeyCode::Char('-') | KeyCode::Char('_') => {
            mutate(app, |open| tracker::resize_event(open.body, open.track_selected, -step));
        }
        KeyCode::Char(',') => {
            mutate(app, |open| tracker::change_event_pad(open.body, open.track_selected, -1));
        }
        KeyCode::Char('.') => {
            mutate(app, |open| tracker::change_event_pad(open.body, open.track_selected, 1));
        }
        KeyCode::Char('g') => {
            app.create.snap_idx = (app.create.snap_idx + 1) % SNAPS.len();
        }
        KeyCode::Char('v') => {
            let pos = app.create.track_selected;
            if let Some(i) = app.create.track_multi.iter().position(|p| *p == pos) {
                app.create.track_multi.remove(i);
            } else {
                app.create.track_multi.push(pos);
            }
        }
        _ => {}
    }
    let len = app.create.open.as_ref().map(|o| o.body.events.len()).unwrap_or(0);
    app.create.track_selected = app.create.track_selected.min(len.saturating_sub(1));
}

fn tracker_delete(app: &mut App) {
    let mut positions = app.create.track_multi.clone();
    positions.push(app.create.track_selected);
    mutate_always(app, |open| tracker::delete_sorted(open.body, positions));
    app.create.track_multi.clear();
    let len = app.create.open.as_ref().map(|o| o.body.events.len()).unwrap_or(0);
    app.create.track_selected = app.create.track_selected.min(len.saturating_sub(1));
}

fn transport_key(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Left => app.create.transport_field = app.create.transport_field.saturating_sub(1),
        KeyCode::Right => app.create.transport_field = (app.create.transport_field + 1).min(3),
        KeyCode::Char('-') | KeyCode::Char('_') => adjust_field(app, -1),
        KeyCode::Char('+') | KeyCode::Char('=') => adjust_field(app, 1),
        _ => {}
    }
}

fn adjust_field(app: &mut App, dir: i32) {
    let field = app.create.transport_field;
    mutate_always(app, |open| {
        let body = open.body;
        match field {
            0 => body.tempo = (body.tempo as i32 + dir * 5).clamp(60, 200) as u32,
            1 => body.volume = ((body.volume * 100.0) as i32 + dir * 5).clamp(0, 100) as f32 / 100.0,
            2 => body.repeat.count = (body.repeat.count as i32 + dir).clamp(1, 10) as u32,
            _ => body.repeat.gap_ms = (body.repeat.gap_ms as i32 + dir * 50).clamp(0, 5000) as u32,
        }
    });
}

struct OpenMut<'a> {
    body: &'a mut MelodyBody,
    pad_selected: usize,
    time_cursor: u32,
    snap_idx: usize,
    track_selected: usize,
}

fn mutate(app: &mut App, op: impl FnOnce(OpenMut) -> bool) {
    let Some(open) = app.create.open.as_mut() else { return };
    let snapshot = open.body.clone();
    let result = op(OpenMut { body: &mut open.body, pad_selected: app.create.pad_selected, time_cursor: app.create.time_cursor, snap_idx: app.create.snap_idx, track_selected: app.create.track_selected });
    if result {
        app.create.undo.push(snapshot);
        if let Some(open) = app.create.open.as_mut() {
            open.dirty = true;
        }
    } else {
        app.status("cannot do that here (overlap or limit)");
    }
}

fn mutate_always(app: &mut App, op: impl FnOnce(OpenMut)) {
    let Some(open) = app.create.open.as_mut() else { return };
    let snapshot = open.body.clone();
    op(OpenMut { body: &mut open.body, pad_selected: app.create.pad_selected, time_cursor: app.create.time_cursor, snap_idx: app.create.snap_idx, track_selected: app.create.track_selected });
    app.create.undo.push(snapshot);
    if let Some(open) = app.create.open.as_mut() {
        open.dirty = true;
    }
}

fn toggle_preview(app: &mut App) {
    if app.audio.is_playing() {
        app.audio.stop_preview();
        app.create.preview_on = false;
        return;
    }
    if let Some(open) = &app.create.open {
        let body = open.body.clone();
        app.audio.play_melody(&body);
        app.create.preview_on = true;
    }
}

fn save_open(app: &mut App) {
    let Some(open) = app.create.open.as_ref() else { return };
    let (name, body) = (open.name.clone(), open.body.clone());
    match crate::model::save_melody(&app.data_dir, &name, &body) {
        Ok(()) => {
            if let Some(open) = app.create.open.as_mut() {
                open.dirty = false;
            }
            app.refresh_manager();
            app.status(format!("saved '{name}'"));
        }
        Err(error) => app.status(format!("cannot save: {error}")),
    }
}

fn undo(app: &mut App) {
    let Some(open) = app.create.open.as_mut() else { return };
    if let Some(previous) = app.create.undo.undo(open.body.clone()) {
        open.body = previous;
        open.dirty = true;
        app.audio.clear_cache();
    }
}

fn redo(app: &mut App) {
    let Some(open) = app.create.open.as_mut() else { return };
    if let Some(next) = app.create.undo.redo(open.body.clone()) {
        open.body = next;
        open.dirty = true;
        app.audio.clear_cache();
    }
}

fn apply_popup(app: &mut App, action: CreatePopupAction, value: PopupValue) {
    match (action, value) {
        (CreatePopupAction::ApplyPreset { options, factory }, PopupValue::Index(i)) => {
            let (Some(name), Some(is_factory)) = (options.get(i), factory.get(i)) else { return };
            app.apply_preset_to_open(name, *is_factory);
        }
        (CreatePopupAction::SavePreset, PopupValue::Text(name)) => {
            if !is_valid_name(&name) {
                app.status("invalid name (a-z 0-9 _ -, max 32)");
                return;
            }
            app.save_open_kit_as_preset(&name);
        }
        (CreatePopupAction::Rename, PopupValue::Text(name)) => app.rename_open(&name),
        (CreatePopupAction::Duplicate, PopupValue::Text(name)) => app.duplicate_open(&name),
        (CreatePopupAction::DeleteConfirm, PopupValue::Yes) => {
            let name = app.create.open.as_ref().map(|o| o.name.clone()).unwrap_or_default();
            app.delete_melody(&name);
            app.create.open = None;
            app.refresh_manager();
        }
        (CreatePopupAction::ExportJson, PopupValue::Text(path)) => {
            let name = app.create.open.as_ref().map(|o| o.name.clone()).unwrap_or_default();
            app.export_melody_json(&name, &path);
        }
        (CreatePopupAction::ExportWav, PopupValue::Text(path)) => {
            let name = app.create.open.as_ref().map(|o| o.name.clone()).unwrap_or_default();
            app.export_melody_wav(&name, &path);
        }
        (CreatePopupAction::Import, PopupValue::Text(path)) => {
            app.import_file(&path);
            app.refresh_manager();
        }
        (CreatePopupAction::NewMelody, PopupValue::Text(name)) => app.new_melody(&name),
        (CreatePopupAction::LoadSound { editor, options, factory }, PopupValue::Index(i)) => {
            let (Some(name), Some(is_factory)) = (options.get(i), factory.get(i)) else {
                app.create.editor = Some(editor);
                return;
            };
            app.load_sound_into_editor(&editor, name, *is_factory);
        }
        (CreatePopupAction::SaveSound { editor }, PopupValue::Text(name)) => {
            if !is_valid_name(&name) {
                app.status("invalid name (a-z 0-9 _ -, max 32)");
                app.create.editor = Some(editor);
                return;
            }
            app.save_editor_pad_as_sound(&editor, &name);
        }
        _ => {}
    }
}

pub fn render(app: &App, frame: &mut Frame, area: Rect, compact: bool) {
    let Some(open) = &app.create.open else {
        let hint = Paragraph::new("No melody open — pick one in Manager (Enter), or press N for new").alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(hint, area);
        if let Some(popup) = &app.create.popup {
            popup.render(frame, area);
        }
        return;
    };
    let chunks = ratatui::layout::Layout::vertical([Constraint::Length(3), Constraint::Fill(2), Constraint::Fill(3)]).split(area);
    render_transport(app, open, frame, chunks[0]);
    let keymap = app.keymap();
    let flashes = match app.audio.position() {
        Some(pos) => pad_flash(&open.body.events, open.body.tempo, pos.as_millis() as u64),
        None => Default::default(),
    };
    pads::render_pads(frame, chunks[1], &open.body.kit, &keymap, app.create.pad_selected, &flashes, compact);
    let play_tick = app.audio.position().map(|pos| (pos.as_secs_f32() * 1000.0 / ms_per_tick(open.body.tempo)) as u32);
    tracker::render(frame, chunks[2], &open.body, app.create.track_selected, &app.create.track_multi, app.create.snap_idx, play_tick, app.create.time_cursor, compact);
    if let Some(popup) = &app.create.popup {
        popup.render(frame, area);
    }
    if let Some(editor) = &app.create.editor {
        pads::render_editor(frame, area, editor);
    }
}

fn render_transport(app: &App, open: &OpenMelody, frame: &mut Frame, area: Rect) {
    let dirty = if open.dirty { " ●" } else { "" };
    let state = match (app.audio.position(), app.audio.preview_duration()) {
        (Some(pos), Some(total)) => format!("▶ {:.1}s/{:.1}s", pos.as_secs_f32(), total.as_secs_f32()),
        _ => "■ stopped".to_string(),
    };
    let fields = [format!("{}BPM", open.body.tempo), format!("vol {}%", (open.body.volume * 100.0) as i32), format!("rpt {}×", open.body.repeat.count), format!("gap {}", open.body.repeat.gap_ms)];
    let mut spans = vec![ratatui::text::Span::styled(format!("{state}  {}{dirty}  ", open.name), palette::accent())];
    for (i, field) in fields.iter().enumerate() {
        let style = if app.create.focus == CreateFocus::Transport && app.create.transport_field == i { palette::selected() } else { Style::default() };
        spans.push(ratatui::text::Span::styled(format!(" {field} "), style));
    }
    let loop_mark = if app.create.loop_preview { " loop: on" } else { " loop: off" };
    spans.push(ratatui::text::Span::raw(loop_mark));
    let title = match app.create.focus {
        CreateFocus::Pads => " Create: pads ",
        CreateFocus::Tracker => " Create: tracker ",
        CreateFocus::Transport => " Create: transport ",
    };
    let widget = Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(widget, area);
}
