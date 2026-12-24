use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::model::pattern::TRACK_COUNT;
use crate::model::{MelodyBody, is_valid_name};
use crate::tui::app::App;
use crate::tui::palette;
use crate::tui::popup::{Confirm, DirPick, ListSelect, PaletteSelect, Popup, PopupOutcome, PopupValue, TextInput, dir_listing, dir_pick, export_start_dir, wav_file_name};
use crate::tui::steps;
use crate::tui::tracker::{self, SNAPS};
use crate::tui::undo::UndoStack;
use crate::tui::voice::{self, VoiceEditOutcome, VoiceEditor, ms_per_tick};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreateFocus {
    #[default]
    Steps,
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
    pub voice_selected: usize,
    pub track_selected: usize,
    pub track_multi: Vec<usize>,
    pub time_cursor: u32,
    pub snap_idx: usize,
    pub transport_field: usize,
    pub loop_preview: bool,
    pub preview_on: bool,
    pub popup: Option<Popup>,
    pub popup_action: Option<CreatePopupAction>,
    pub editor: Option<VoiceEditor>,
    pub undo: UndoStack<steps::UndoEntry>,
    pub step_track: usize,
    pub step_pos: usize,
    pub steps_res: u32,
    pub steps_mute: [bool; TRACK_COUNT],
    pub steps_octave: [i8; TRACK_COUNT],
    pub studio: super::studio::StudioState,
    pub last_piano: Option<(char, std::time::Instant)>,
    pub tracks_visible: usize,
    /// Voice picked for an empty track, until its first note lands in the kit.
    pub pending_voice: [Option<crate::model::Pad>; TRACK_COUNT],
    /// Cached grid rows for the open melody (see steps::StepsCache).
    pub steps_cache: Option<steps::StepsCache>,
}

impl Default for UndoStack<steps::UndoEntry> {
    fn default() -> Self {
        UndoStack::new(100)
    }
}

impl Default for CreateState {
    fn default() -> Self {
        Self {
            open: None,
            focus: CreateFocus::Steps,
            voice_selected: 0,
            track_selected: 0,
            track_multi: Vec::new(),
            time_cursor: 0,
            snap_idx: 2,
            transport_field: 0,
            loop_preview: false,
            preview_on: false,
            popup: None,
            popup_action: None,
            editor: None,
            undo: UndoStack::new(100),
            step_track: 0,
            step_pos: 0,
            steps_res: 4,
            steps_mute: [false; TRACK_COUNT],
            steps_octave: [4; TRACK_COUNT],
            studio: super::studio::StudioState::default(),
            last_piano: None,
            tracks_visible: TRACK_COUNT,
            pending_voice: std::array::from_fn(|_| None),
            steps_cache: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum CreatePopupAction {
    Rename,
    Description,
    Duplicate,
    DeleteConfirm,
    ExportJson,
    ExportWavDir { dir: PathBuf, dirs: Vec<PathBuf> },
    ExportWavName { dir: PathBuf },
    ExportWavConfirm { path: PathBuf },
    Import,
    NewMelody,
    LoadSound { editor: VoiceEditor, options: Vec<String>, factory: Vec<bool> },
    SaveSound { editor: VoiceEditor },
    TrackMenu { track: usize },
    TrackSound { track: usize, options: Vec<String>, factory: Vec<bool> },
    TrackName { track: usize },
    TrackColor { track: usize },
    TrackRemoveConfirm { track: usize },
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if let Some(mut editor) = app.create.editor.take() {
        match voice::handle_editor_key(app, &mut editor, key) {
            VoiceEditOutcome::Pending => app.create.editor = Some(editor),
            VoiceEditOutcome::Closed => {
                if !steps::apply_track_voice(app, editor.track, &editor) {
                    app.create.editor = Some(editor);
                }
            }
            // Escape hatch: a refused apply must never trap the editor open.
            VoiceEditOutcome::Discard => {}
            VoiceEditOutcome::LoadSound => {
                let (options, factory) = app.all_sound_names();
                app.create.popup = Some(Popup::List(ListSelect::new("Load sound", options.clone())));
                app.create.popup_action = Some(CreatePopupAction::LoadSound { editor, options, factory });
            }
            VoiceEditOutcome::SaveSound => {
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
        KeyCode::Esc => app.back_to_manager(),
        KeyCode::Tab => {
            app.create.focus = match app.create.focus {
                CreateFocus::Steps => CreateFocus::Tracker,
                CreateFocus::Tracker => CreateFocus::Transport,
                CreateFocus::Transport => CreateFocus::Steps,
            };
        }
        KeyCode::Char(' ') => toggle_preview(app),
        KeyCode::Char('l') if app.create.focus != CreateFocus::Steps => {
            app.create.loop_preview = !app.create.loop_preview;
            app.status(if app.create.loop_preview { "loop on" } else { "loop off" });
        }
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => save_open(app),
        KeyCode::Char('z') if key.modifiers.contains(KeyModifiers::CONTROL) => undo(app),
        KeyCode::Char('y') if key.modifiers.contains(KeyModifiers::CONTROL) => redo(app),
        KeyCode::Char('c') => clear_melody(app),
        KeyCode::Char('p') => open_track_menu(app, app.create.step_track),
        KeyCode::Char('n') => {
            app.create.popup = Some(Popup::Text(TextInput::new("Rename melody", "")));
            app.create.popup_action = Some(CreatePopupAction::Rename);
        }
        KeyCode::Char('N') => {
            app.create.popup = Some(Popup::Text(TextInput::new("New melody", "")));
            app.create.popup_action = Some(CreatePopupAction::NewMelody);
        }
        KeyCode::Char('D') if app.create.focus != CreateFocus::Steps => {
            let current = app.create.open.as_ref().map(|o| o.body.description.clone()).unwrap_or_default();
            app.create.popup = Some(Popup::Text(TextInput::new("Description", &current)));
            app.create.popup_action = Some(CreatePopupAction::Description);
        }
        KeyCode::Char('d') if app.create.focus != CreateFocus::Steps => {
            app.create.popup = Some(Popup::Text(TextInput::new("Duplicate as", "")));
            app.create.popup_action = Some(CreatePopupAction::Duplicate);
        }
        KeyCode::Delete => {
            if app.create.focus == CreateFocus::Tracker {
                tracker_delete(app);
            } else if app.create.focus == CreateFocus::Steps {
                steps::clear_step(app);
            } else {
                let name = app.create.open.as_ref().map(|o| o.name.clone()).unwrap_or_default();
                app.create.popup = Some(Popup::Confirm(Confirm { message: format!("Delete melody '{name}'?") }));
                app.create.popup_action = Some(CreatePopupAction::DeleteConfirm);
            }
        }
        KeyCode::Char('e') if app.create.focus != CreateFocus::Steps => {
            app.create.popup = Some(Popup::Text(TextInput::new("Export to", "")));
            app.create.popup_action = Some(CreatePopupAction::ExportJson);
        }
        KeyCode::Char('r') => open_wav_dir(app, export_start_dir()),
        KeyCode::Char('i') => {
            app.create.popup = Some(Popup::Text(TextInput::new("Import file", "")));
            app.create.popup_action = Some(CreatePopupAction::Import);
        }
        _ => match app.create.focus {
            CreateFocus::Steps => steps::steps_key(app, key),
            CreateFocus::Tracker => tracker_key(app, key),
            CreateFocus::Transport => transport_key(app, key),
        },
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
                let pad = open.voice_selected;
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

pub(crate) fn popup_scroll(app: &mut App, up: bool) {
    if let Some(popup) = app.create.popup.as_mut() {
        popup.handle_scroll(up);
    }
}

pub(crate) fn popup_mouse(app: &mut App, area: ratatui::layout::Rect, col: u16, row: u16) {
    let Some(popup) = app.create.popup.as_mut() else { return };
    if !matches!(popup, Popup::Palette(_) | Popup::List(_)) {
        return;
    }
    match popup.handle_mouse(area, col, row) {
        PopupOutcome::Pending => {}
        PopupOutcome::Cancelled => {
            app.create.popup = None;
            app.create.popup_action = None;
        }
        PopupOutcome::Done(value) => {
            let action = app.create.popup_action.take();
            app.create.popup = None;
            if let Some(action) = action {
                apply_popup(app, action, value);
            }
        }
    }
}

pub fn handle_release(app: &mut App, key: KeyEvent) {
    if app.view != crate::tui::app::View::Create {
        return;
    }
    if let KeyCode::Char(c) = key.code
        && steps::is_piano_key(c)
    {
        steps::release_audition(app);
    }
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
    voice_selected: usize,
    time_cursor: u32,
    snap_idx: usize,
    track_selected: usize,
}

fn mutate(app: &mut App, op: impl FnOnce(OpenMut) -> bool) {
    let Some(snapshot) = steps::snapshot(app) else { return };
    let Some(open) = app.create.open.as_mut() else { return };
    let result = op(OpenMut { body: &mut open.body, voice_selected: app.create.voice_selected, time_cursor: app.create.time_cursor, snap_idx: app.create.snap_idx, track_selected: app.create.track_selected });
    if result {
        app.create.undo.push(snapshot);
        if let Some(open) = app.create.open.as_mut() {
            open.dirty = true;
        }
        steps::fit_tracks_visible(app);
    } else {
        app.status("cannot do that here (overlap or limit)");
    }
}

fn mutate_always(app: &mut App, op: impl FnOnce(OpenMut)) {
    let Some(snapshot) = steps::snapshot(app) else { return };
    let Some(open) = app.create.open.as_mut() else { return };
    op(OpenMut { body: &mut open.body, voice_selected: app.create.voice_selected, time_cursor: app.create.time_cursor, snap_idx: app.create.snap_idx, track_selected: app.create.track_selected });
    app.create.undo.push(snapshot);
    if let Some(open) = app.create.open.as_mut() {
        open.dirty = true;
    }
    steps::fit_tracks_visible(app);
}

fn toggle_preview(app: &mut App) {
    if app.audio.is_playing() {
        app.audio.stop_preview();
        app.create.preview_on = false;
        return;
    }
    if let Some(open) = &app.create.open {
        // Muted step tracks stay out of the preview (they stay in the saved music).
        let body = match steps::steps_pattern(app) {
            Some(pattern) => match crate::model::pattern::compile(&pattern, true) {
                Ok((kit, events)) => MelodyBody { kit, events, ..open.body.clone() },
                Err(_) => open.body.clone(),
            },
            None => open.body.clone(),
        };
        app.audio.play_melody(&body);
        app.create.preview_on = true;
    }
}

fn save_open(app: &mut App) {
    app.sync_tracks_shown();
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
    let Some(current) = steps::snapshot(app) else { return };
    let Some(previous) = app.create.undo.undo(current) else {
        app.status("nothing to undo");
        return;
    };
    steps::restore_cache(app, &previous);
    let Some(open) = app.create.open.as_mut() else { return };
    open.body = previous.body;
    open.dirty = true;
    app.audio.clear_cache();
    steps::fit_tracks_visible(app);
}

fn redo(app: &mut App) {
    let Some(current) = steps::snapshot(app) else { return };
    let Some(next) = app.create.undo.redo(current) else {
        app.status("nothing to redo");
        return;
    };
    steps::restore_cache(app, &next);
    let Some(open) = app.create.open.as_mut() else { return };
    open.body = next.body;
    open.dirty = true;
    app.audio.clear_cache();
    steps::fit_tracks_visible(app);
}

pub(crate) fn open_track_menu(app: &mut App, track: usize) {
    let track = track.min(TRACK_COUNT - 1);
    let Some(open) = app.create.open.as_ref() else { return };
    let pattern = steps::steps_pattern(app);
    let (instrument, sound) = pattern
        .as_ref()
        .map(|p| {
            let dv = steps::display_voice(app, track, &p.tracks[track]);
            (dv.instrument.as_str().to_string(), dv.sound.unwrap_or_else(|| "—".to_string()))
        })
        .unwrap_or_else(|| ("-".to_string(), "—".to_string()));
    let meta = &open.body.track_meta[track];
    let name = meta.label.clone().unwrap_or_else(|| "auto".to_string());
    let color = if meta.color.is_some() { "custom" } else { "auto" };
    let visible = app.create.tracks_visible;
    let items = vec![
        format!("Instrument: {instrument}"),
        format!("Sound: {sound}"),
        format!("Name: {name}"),
        format!("Color: {color}"),
        format!("Octave down (now {})", app.create.steps_octave[track]),
        format!("Octave up (now {})", app.create.steps_octave[track]),
        if app.create.steps_mute[track] { "Unmute track".to_string() } else { "Mute track".to_string() },
        "Clear track notes".to_string(),
        if visible >= TRACK_COUNT { format!("Add track (max {TRACK_COUNT})") } else { "Add track".to_string() },
        remove_track_label(&pattern, visible),
    ];
    app.create.popup = Some(Popup::List(ListSelect::new(&format!("TR{} options", track + 1), items)));
    app.create.popup_action = Some(CreatePopupAction::TrackMenu { track });
}

fn set_track_label(app: &mut App, track: usize, label: Option<String>) {
    let label = label.map(|l| l.trim().chars().take(16).collect::<String>()).filter(|l| !l.is_empty());
    let Some(snapshot) = steps::snapshot(app) else { return };
    if snapshot.body.track_meta[track].label == label {
        return;
    }
    app.create.undo.push(snapshot);
    if let Some(open) = app.create.open.as_mut() {
        open.body.track_meta[track].label = label;
        open.dirty = true;
    }
    app.status(format!("TR{} renamed (Ctrl+S to save)", track + 1));
}

fn set_track_color(app: &mut App, track: usize, color: Option<u8>) {
    let Some(snapshot) = steps::snapshot(app) else { return };
    if snapshot.body.track_meta[track].color == color {
        return;
    }
    app.create.undo.push(snapshot);
    if let Some(open) = app.create.open.as_mut() {
        open.body.track_meta[track].color = color;
        open.dirty = true;
    }
}

fn clear_track_notes(app: &mut App, track: usize) {
    let Some(mut pattern) = steps::steps_pattern(app) else {
        app.status("off-grid content — clear notes in the Tracker");
        return;
    };
    if pattern.tracks[track].steps.iter().all(|s| matches!(s, crate::model::pattern::Step::Empty)) {
        app.status(format!("TR{} is already empty", track + 1));
        return;
    }
    pattern.tracks[track].steps = [crate::model::pattern::Step::Empty; crate::model::pattern::STEP_COUNT];
    if steps::apply_pattern(app, &pattern) {
        app.status(format!("TR{} cleared (^Z to undo)", track + 1));
    }
}

fn remove_track_label(pattern: &Option<crate::model::pattern::Pattern>, visible: usize) -> String {
    let notes = pattern.as_ref().map(|p| p.tracks[visible.saturating_sub(1)].steps.iter().filter(|s| matches!(s, crate::model::pattern::Step::Note(_))).count()).unwrap_or(0);
    if notes == 0 {
        format!("Remove TR{visible}")
    } else if notes == 1 {
        format!("Remove TR{visible} (1 note)")
    } else {
        format!("Remove TR{visible} ({notes} notes)")
    }
}

pub(crate) fn add_track(app: &mut App) {
    if app.create.tracks_visible >= TRACK_COUNT {
        app.status(format!("already {TRACK_COUNT} tracks (max)"));
    } else {
        app.create.tracks_visible += 1;
        app.status(format!("TR{} added — pick a voice (p), then write", app.create.tracks_visible));
    }
}

fn remove_track(app: &mut App) {
    let visible = app.create.tracks_visible;
    if visible <= 1 {
        app.status("a melody needs at least 1 track");
        return;
    }
    let Some(pattern) = steps::steps_pattern(app) else {
        app.status("off-grid content — Tracker only");
        return;
    };
    let notes = pattern.tracks[visible - 1].steps.iter().filter(|s| matches!(s, crate::model::pattern::Step::Note(_))).count();
    if notes > 0 {
        let plural = if notes == 1 { "note" } else { "notes" };
        app.create.popup = Some(Popup::Confirm(Confirm { message: format!("Remove TR{visible} with its {notes} {plural}?") }));
        app.create.popup_action = Some(CreatePopupAction::TrackRemoveConfirm { track: visible - 1 });
        return;
    }
    finish_remove_track(app, visible - 1);
}

fn finish_remove_track(app: &mut App, track: usize) {
    let visible = app.create.tracks_visible;
    if visible <= 1 || track != visible - 1 {
        return;
    }
    let Some(mut pattern) = steps::steps_pattern(app) else { return };
    let had_notes = pattern.tracks[track].steps.iter().any(|s| matches!(s, crate::model::pattern::Step::Note(_)));
    if had_notes {
        pattern.tracks[track].steps = [crate::model::pattern::Step::Empty; crate::model::pattern::STEP_COUNT];
        if !steps::apply_pattern(app, &pattern) {
            return;
        }
    }
    app.create.tracks_visible = visible - 1;
    app.create.pending_voice[track] = None;
    app.create.step_track = app.create.step_track.min(visible - 2);
    app.create.studio.voice_row = app.create.studio.voice_row.min(visible - 2);
    app.status(if had_notes { format!("TR{visible} removed with its notes (^Z to undo)") } else { format!("TR{visible} removed") });
}

pub(crate) fn clear_melody(app: &mut App) {
    let Some(snapshot) = steps::snapshot(app) else { return };
    let Some(open) = app.create.open.as_mut() else { return };
    if open.body.events.is_empty() {
        app.status("melody is already empty");
        return;
    }
    let dropped = open.body.events.len();
    app.create.undo.push(snapshot);
    open.body.events.clear();
    open.dirty = true;
    app.audio.clear_cache();
    app.status(format!("cleared {dropped} notes (^Z to undo)"));
}

fn open_wav_dir(app: &mut App, dir: PathBuf) {
    let (items, dirs) = dir_listing(&dir);
    app.create.popup = Some(Popup::List(ListSelect::new("Export WAV: pick folder", items)));
    app.create.popup_action = Some(CreatePopupAction::ExportWavDir { dir, dirs });
    app.status("Enter/click opens a folder, the top row saves here, Esc cancels");
}

fn open_wav_name(app: &mut App, dir: PathBuf, initial: String) {
    app.create.popup = Some(Popup::Text(TextInput::new("WAV file name", &initial)));
    app.create.popup_action = Some(CreatePopupAction::ExportWavName { dir });
}

fn finish_wav_name(app: &mut App, dir: PathBuf, input: String) {
    let Some(file) = wav_file_name(&input) else {
        app.status("file name only, no folders — pick the folder first");
        open_wav_name(app, dir, input);
        return;
    };
    let path = dir.join(&file);
    if path.exists() {
        app.create.popup = Some(Popup::Confirm(Confirm { message: format!("'{file}' already exists. Overwrite?") }));
        app.create.popup_action = Some(CreatePopupAction::ExportWavConfirm { path });
    } else {
        export_open_wav(app, &path);
    }
}

fn export_open_wav(app: &mut App, path: &std::path::Path) {
    let Some(body) = app.create.open.as_ref().map(|open| open.body.clone()) else { return };
    app.export_body_wav(&body, path);
}

fn apply_popup(app: &mut App, action: CreatePopupAction, value: PopupValue) {
    match (action, value) {
        (CreatePopupAction::Rename, PopupValue::Text(name)) => app.rename_open(&name),
        (CreatePopupAction::Description, PopupValue::Text(description)) => {
            if let Some(open) = app.create.open.as_mut() {
                open.body.description = description;
                open.dirty = true;
            }
            app.status("description set (Ctrl+S to save)");
        }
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
        (CreatePopupAction::ExportWavDir { dir, dirs }, PopupValue::Index(i)) => match dir_pick(&dir, &dirs, i) {
            Some(DirPick::SaveHere) => {
                let initial = format!("{}.wav", app.create.open.as_ref().map(|o| o.name.clone()).unwrap_or_default());
                open_wav_name(app, dir, initial);
            }
            Some(DirPick::Parent) => {
                if let Some(parent) = dir.parent().map(|p| p.to_path_buf()) {
                    open_wav_dir(app, parent);
                }
            }
            Some(DirPick::Dir(next)) => open_wav_dir(app, next),
            None => {}
        },
        (CreatePopupAction::ExportWavName { dir }, PopupValue::Text(input)) => finish_wav_name(app, dir, input),
        (CreatePopupAction::ExportWavConfirm { path }, PopupValue::Yes) => export_open_wav(app, &path),
        (CreatePopupAction::Import, PopupValue::Text(path)) => {
            app.import_file(&path);
            app.refresh_manager();
        }
        (CreatePopupAction::NewMelody, PopupValue::Text(name)) => app.new_melody(&name),
        (CreatePopupAction::TrackMenu { track }, PopupValue::Index(i)) => {
            let track = track.min(TRACK_COUNT - 1);
            match i {
                0 => {
                    app.create.step_track = track;
                    steps::open_track_editor(app);
                }
                1 => {
                    let (options, factory) = app.all_sound_names();
                    app.create.popup = Some(Popup::List(ListSelect::new("Load sound", options.clone())));
                    app.create.popup_action = Some(CreatePopupAction::TrackSound { track, options, factory });
                }
                2 => {
                    let current = app.create.open.as_ref().and_then(|open| open.body.track_meta[track].label.clone()).unwrap_or_default();
                    app.create.popup = Some(Popup::Text(TextInput::new("Track name (empty = auto)", &current)));
                    app.create.popup_action = Some(CreatePopupAction::TrackName { track });
                }
                3 => {
                    let current = app.create.open.as_ref().and_then(|open| open.body.track_meta[track].color).map(|i| i as usize + 1).unwrap_or(0);
                    app.create.popup = Some(Popup::Palette(PaletteSelect::new("Track color", current)));
                    app.create.popup_action = Some(CreatePopupAction::TrackColor { track });
                }
                4 => {
                    app.create.step_track = track;
                    steps::steps_key(app, KeyEvent::new(KeyCode::Char('z'), KeyModifiers::empty()));
                }
                5 => {
                    app.create.step_track = track;
                    steps::steps_key(app, KeyEvent::new(KeyCode::Char('x'), KeyModifiers::empty()));
                }
                6 => {
                    app.create.steps_mute[track] = !app.create.steps_mute[track];
                    app.status(if app.create.steps_mute[track] { format!("TR{} muted (preview only)", track + 1) } else { format!("TR{} unmuted", track + 1) });
                }
                7 => clear_track_notes(app, track),
                8 => add_track(app),
                9 => remove_track(app),
                _ => {}
            }
        }
        (CreatePopupAction::TrackName { track }, PopupValue::Text(name)) => set_track_label(app, track.min(TRACK_COUNT - 1), Some(name)),
        (CreatePopupAction::TrackColor { track }, PopupValue::Index(i)) => {
            let color = if i == 0 { None } else { u8::try_from(i - 1).ok() };
            set_track_color(app, track.min(TRACK_COUNT - 1), color);
        }
        (CreatePopupAction::TrackRemoveConfirm { track }, PopupValue::Yes) => finish_remove_track(app, track.min(TRACK_COUNT - 1)),
        (CreatePopupAction::LoadSound { editor, options, factory }, PopupValue::Index(i)) => {
            let (Some(name), Some(is_factory)) = (options.get(i), factory.get(i)) else {
                app.create.editor = Some(editor);
                return;
            };
            app.load_sound_into_editor(&editor, name, *is_factory);
        }
        (CreatePopupAction::TrackSound { track, options, factory }, PopupValue::Index(i)) => {
            let track = track.min(TRACK_COUNT - 1);
            let (Some(name), Some(is_factory)) = (options.get(i), factory.get(i)) else { return };
            let Some(pad) = app.load_pad(name, *is_factory) else {
                app.status(format!("cannot load sound '{name}'"));
                return;
            };
            app.audio.clear_cache();
            app.audio.play_pad(&pad);
            if steps::apply_track_pad(app, track, &pad) {
                app.status(format!("TR{} ← sound '{name}'", track + 1));
            }
        }
        (CreatePopupAction::SaveSound { editor }, PopupValue::Text(name)) => {
            if !is_valid_name(&name) {
                app.status("invalid name (a-z 0-9 _ -, max 32)");
                app.create.editor = Some(editor);
                return;
            }
            app.save_editor_voice_as_sound(&editor, &name);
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
    steps::render_steps(frame, app, chunks[1]);
    let play_tick = app.audio.position().map(|pos| (pos.as_secs_f32() * 1000.0 / ms_per_tick(open.body.tempo)) as u32);
    tracker::render(frame, chunks[2], &open.body, app.create.track_selected, &app.create.track_multi, app.create.snap_idx, play_tick, app.create.time_cursor, compact);
    if let Some(popup) = &app.create.popup {
        popup.render(frame, area);
    }
    if let Some(editor) = &app.create.editor {
        voice::render_editor(frame, area, editor);
    }
}

fn render_transport(app: &App, open: &OpenMelody, frame: &mut Frame, area: Rect) {
    let dirty = if open.dirty { " ●" } else { "" };
    let state = match (app.audio.position(), app.audio.preview_duration()) {
        (Some(pos), Some(total)) => format!("▶ {:.1}s/{:.1}s", pos.as_secs_f32(), total.as_secs_f32()),
        _ => "■ stopped".to_string(),
    };
    let fields = [format!("{}BPM", open.body.tempo), format!("vol {}%", (open.body.volume * 100.0) as i32), format!("rpt {}×", open.body.repeat.count), format!("gap {}", open.body.repeat.gap_ms)];
    let mut spans = vec![ratatui::text::Span::raw(" "), ratatui::text::Span::styled(format!("{state}  {}{dirty}  ", open.name), palette::accent())];
    for (i, field) in fields.iter().enumerate() {
        let style = if app.create.focus == CreateFocus::Transport && app.create.transport_field == i { palette::selected() } else { Style::default() };
        spans.push(ratatui::text::Span::styled(format!(" {field} "), style));
    }
    let loop_mark = if app.create.loop_preview { " loop: on" } else { " loop: off" };
    spans.push(ratatui::text::Span::raw(loop_mark));
    let title = match app.create.focus {
        CreateFocus::Steps => " Create: steps ",
        CreateFocus::Tracker => " Create: tracker ",
        CreateFocus::Transport => " Create: transport ",
    };
    let widget = Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(widget, area);
}
