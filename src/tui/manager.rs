use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table, TableState};

use std::path::PathBuf;

use crate::model::Command;
use crate::tui::app::App;
use crate::tui::palette;
use crate::tui::popup::{Confirm, DirPick, ListSelect, Popup, PopupOutcome, PopupValue, TextInput, dir_listing, dir_pick, export_start_dir, wav_file_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ManagerTab {
    #[default]
    Commands,
    Melodies,
}

#[derive(Debug, Clone)]
pub struct MelodyMeta {
    pub tempo: u32,
    pub events: usize,
    pub duration_ms: u64,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct ManagerState {
    pub tab: ManagerTab,
    pub cmd_selected: usize,
    pub mel_selected: usize,
    /// Last rendered scroll offset per tab (0 commands, 1 melodies);
    /// interior mutability because render borrows shared. Clicks map rows
    /// through it.
    pub offset: [std::cell::Cell<usize>; 2],
    pub filter: String,
    pub filtering: bool,
    pub commands_cache: Vec<(String, Command)>,
    pub melodies_cache: Vec<String>,
    pub meta_cache: std::collections::HashMap<String, Option<MelodyMeta>>,
    pub wave_cache: std::collections::HashMap<String, Vec<u64>>,
    pub popup: Option<Popup>,
    pub popup_action: Option<ManagerPopupAction>,
}

#[derive(Debug, Clone)]
pub enum ManagerPopupAction {
    NewCommandName,
    NewCommandMelody { name: String, options: Vec<String> },
    RenameCommand { old: String },
    RemapMelody { command: String, options: Vec<String> },
    OverridesField { command: String },
    OverridesValue { command: String, field: usize },
    DuplicateCommand { from: String },
    DeleteCommand { name: String },
    DuplicateMelody { from: String },
    DeleteMelody { name: String },
    ExportJson { melody: String },
    ExportWavDir { melody: String, dir: PathBuf, dirs: Vec<PathBuf> },
    ExportWavName { melody: String, dir: PathBuf },
    ExportWavConfirm { melody: String, path: PathBuf },
    Import,
}

pub fn visible_commands(app: &App) -> Vec<(String, Command)> {
    app.manager.commands_cache.iter().filter(|(name, _)| app.manager.filter.is_empty() || name.contains(app.manager.filter.as_str())).cloned().collect()
}

pub fn visible_melodies(app: &App) -> Vec<String> {
    app.manager.melodies_cache.iter().filter(|name| app.manager.filter.is_empty() || name.contains(app.manager.filter.as_str())).cloned().collect()
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if app.manager.filtering {
        match key.code {
            KeyCode::Esc => {
                app.manager.filtering = false;
                app.manager.filter.clear();
            }
            KeyCode::Enter => app.manager.filtering = false,
            KeyCode::Backspace => {
                app.manager.filter.pop();
            }
            KeyCode::Char(c) => app.manager.filter.push(c),
            _ => {}
        }
        return;
    }
    if let Some(popup) = app.manager.popup.as_mut() {
        match popup.handle_key(key) {
            PopupOutcome::Pending => {}
            PopupOutcome::Cancelled => {
                app.manager.popup = None;
                app.manager.popup_action = None;
            }
            PopupOutcome::Done(value) => {
                let action = app.manager.popup_action.take();
                app.manager.popup = None;
                if let Some(action) = action {
                    apply_popup(app, action, value);
                }
            }
        }
        return;
    }
    match key.code {
        KeyCode::Tab => {
            app.manager.tab = match app.manager.tab {
                ManagerTab::Commands => ManagerTab::Melodies,
                ManagerTab::Melodies => ManagerTab::Commands,
            };
        }
        KeyCode::Up => move_selection(app, -1),
        KeyCode::Down => move_selection(app, 1),
        KeyCode::Char('/') => app.manager.filtering = true,
        KeyCode::Enter => open_selected(app),
        KeyCode::Char(' ') | KeyCode::Char('p') => preview_selected(app),
        KeyCode::Char('m') => remap_selected(app),
        KeyCode::Char('o') => overrides_selected(app),
        KeyCode::Char('a') => app.manager.popup_actioned(Popup::Text(TextInput::new("New command", "")), ManagerPopupAction::NewCommandName),
        KeyCode::Char('d') => duplicate_selected(app),
        KeyCode::Delete => delete_selected(app),
        KeyCode::Char('e') => export_selected(app, false),
        KeyCode::Char('r') => export_selected(app, true),
        KeyCode::Char('i') => app.manager.popup_actioned(Popup::Text(TextInput::new("Import file", "")), ManagerPopupAction::Import),
        _ => {}
    }
}

trait PopupActioned {
    fn popup_actioned(&mut self, popup: Popup, action: ManagerPopupAction);
}

impl PopupActioned for ManagerState {
    fn popup_actioned(&mut self, popup: Popup, action: ManagerPopupAction) {
        self.popup = Some(popup);
        self.popup_action = Some(action);
    }
}

/// Mouse wheel moves the active tab's selection; the table keeps it visible.
pub fn scroll(app: &mut App, up: bool) {
    const STEP: i32 = 3;
    move_selection(app, if up { -STEP } else { STEP });
}

fn move_selection(app: &mut App, dir: i32) {
    match app.manager.tab {
        ManagerTab::Commands => {
            let len = visible_commands(app).len();
            app.manager.cmd_selected = (app.manager.cmd_selected as i32 + dir).clamp(0, len.saturating_sub(1) as i32) as usize;
        }
        ManagerTab::Melodies => {
            let len = visible_melodies(app).len();
            app.manager.mel_selected = (app.manager.mel_selected as i32 + dir).clamp(0, len.saturating_sub(1) as i32) as usize;
        }
    }
}

fn selected_command(app: &App) -> Option<(String, Command)> {
    visible_commands(app).into_iter().nth(app.manager.cmd_selected)
}

fn selected_melody(app: &App) -> Option<String> {
    match app.manager.tab {
        ManagerTab::Commands => selected_command(app).map(|(_, command)| command.melody),
        ManagerTab::Melodies => visible_melodies(app).into_iter().nth(app.manager.mel_selected),
    }
}

fn open_selected(app: &mut App) {
    let Some(melody) = selected_melody(app) else { return };
    app.open_melody_by_name(&melody);
}

pub fn ensure_waveform(app: &mut App) {
    let Some(melody) = selected_melody(app) else { return };
    if app.manager.wave_cache.contains_key(&melody) {
        return;
    }
    let Some(body) = app.load_melody_body(&melody) else { return };
    let samples = crate::engine::render_melody(&body, app.audio.sample_rate());
    const BUCKETS: usize = 160;
    let mut peaks = vec![0u64; BUCKETS];
    if !samples.is_empty() {
        for (i, frame) in samples.iter().enumerate() {
            let bucket = i * BUCKETS / samples.len();
            let level = ((frame[0].abs() + frame[1].abs()) * 50.0) as u64;
            peaks[bucket] = peaks[bucket].max(level);
        }
    }
    app.manager.wave_cache.insert(melody, peaks);
}

fn preview_selected(app: &mut App) {
    if app.audio.is_playing() {
        app.audio.stop_preview();
        return;
    }
    let Some(melody) = selected_melody(app) else { return };
    match app.load_melody_body(&melody) {
        Some(body) => app.audio.play_melody(&body),
        None => app.status(format!("cannot load '{melody}'")),
    }
}

fn remap_selected(app: &mut App) {
    if app.manager.tab != ManagerTab::Commands {
        return;
    }
    let Some((name, _)) = selected_command(app) else { return };
    let options = app.all_melody_names();
    app.manager.popup_actioned(Popup::List(ListSelect::new("Melody", options.clone())), ManagerPopupAction::RemapMelody { command: name, options });
}

fn overrides_selected(app: &mut App) {
    if app.manager.tab != ManagerTab::Commands {
        return;
    }
    let Some((name, _)) = selected_command(app) else { return };
    let fields = vec!["repeat count".to_string(), "gap ms".to_string(), "volume".to_string(), "clear all".to_string()];
    app.manager.popup_actioned(Popup::List(ListSelect::new("Override", fields)), ManagerPopupAction::OverridesField { command: name });
}

fn duplicate_selected(app: &mut App) {
    match app.manager.tab {
        ManagerTab::Commands => {
            let Some((name, _)) = selected_command(app) else { return };
            app.manager.popup_actioned(Popup::Text(TextInput::new("Duplicate command", "")), ManagerPopupAction::DuplicateCommand { from: name });
        }
        ManagerTab::Melodies => {
            let Some(name) = selected_melody(app) else { return };
            app.manager.popup_actioned(Popup::Text(TextInput::new("Duplicate melody", "")), ManagerPopupAction::DuplicateMelody { from: name });
        }
    }
}

fn delete_selected(app: &mut App) {
    match app.manager.tab {
        ManagerTab::Commands => {
            let Some((name, _)) = selected_command(app) else { return };
            let message = format!("Delete command '{name}'? The melody file stays.");
            app.manager.popup_actioned(Popup::Confirm(crate::tui::popup::Confirm { message }), ManagerPopupAction::DeleteCommand { name });
        }
        ManagerTab::Melodies => {
            let Some(name) = selected_melody(app) else { return };
            let used_by: Vec<String> = app.config.commands.iter().filter(|(_, c)| c.melody == name).map(|(k, _)| k.clone()).collect();
            let message = if used_by.is_empty() { format!("Delete melody '{name}'?") } else { format!("Delete melody '{name}'? Used by: {}.", used_by.join(", ")) };
            app.manager.popup_actioned(Popup::Confirm(crate::tui::popup::Confirm { message }), ManagerPopupAction::DeleteMelody { name });
        }
    }
}

fn export_selected(app: &mut App, wav: bool) {
    let Some(melody) = selected_melody(app) else { return };
    if wav {
        open_wav_dir(app, melody, export_start_dir());
    } else {
        app.manager.popup_actioned(Popup::Text(TextInput::new("Export to", "")), ManagerPopupAction::ExportJson { melody });
    }
}

fn open_wav_dir(app: &mut App, melody: String, dir: PathBuf) {
    let (items, dirs) = dir_listing(&dir);
    app.manager.popup_actioned(Popup::List(ListSelect::new("Export WAV: pick folder", items)), ManagerPopupAction::ExportWavDir { melody, dir, dirs });
    app.status("Enter/click opens a folder, the top row saves here, Esc cancels");
}

fn open_wav_name(app: &mut App, melody: String, dir: PathBuf, initial: String) {
    app.manager.popup_actioned(Popup::Text(TextInput::new("WAV file name", &initial)), ManagerPopupAction::ExportWavName { melody, dir });
}

fn finish_wav_name(app: &mut App, melody: String, dir: PathBuf, input: String) {
    let Some(file) = wav_file_name(&input) else {
        app.status("file name only, no folders — pick the folder first");
        open_wav_name(app, melody, dir, input);
        return;
    };
    let path = dir.join(&file);
    if path.exists() {
        app.manager.popup_actioned(Popup::Confirm(Confirm { message: format!("'{file}' already exists. Overwrite?") }), ManagerPopupAction::ExportWavConfirm { melody, path });
    } else {
        app.export_melody_wav(&melody, &path);
    }
}

fn apply_popup(app: &mut App, action: ManagerPopupAction, value: PopupValue) {
    match (action, value) {
        (ManagerPopupAction::NewCommandName, PopupValue::Text(name)) => {
            if !crate::model::is_valid_name(&name) {
                app.status("invalid name (a-z 0-9 _ -, max 32)");
                return;
            }
            if app.config.commands.contains_key(&name) {
                app.status(format!("command '{name}' already exists"));
                return;
            }
            let options = app.all_melody_names();
            app.manager.popup_actioned(Popup::List(ListSelect::new("Melody", options.clone())), ManagerPopupAction::NewCommandMelody { name, options });
        }
        (ManagerPopupAction::NewCommandMelody { name, options }, PopupValue::Index(i)) => {
            let Some(melody) = options.get(i) else { return };
            app.config.commands.insert(name.clone(), Command { melody: melody.clone(), repeat: None, volume: None });
            app.save_config();
            app.refresh_manager();
            app.status(format!("command '{name}' created"));
        }
        (ManagerPopupAction::RenameCommand { old }, PopupValue::Text(name)) => {
            if !crate::model::is_valid_name(&name) || app.config.commands.contains_key(&name) {
                app.status("invalid or taken name");
                return;
            }
            if let Some(command) = app.config.commands.remove(&old) {
                app.config.commands.insert(name, command);
                app.save_config();
                app.refresh_manager();
            }
        }
        (ManagerPopupAction::RemapMelody { command, options }, PopupValue::Index(i)) => {
            let Some(melody) = options.get(i).cloned() else { return };
            if let Some(entry) = app.config.commands.get_mut(&command) {
                entry.melody = melody.clone();
                app.save_config();
                app.refresh_manager();
                app.status(format!("'{command}' now plays '{melody}'"));
            }
        }
        (ManagerPopupAction::OverridesField { command }, PopupValue::Index(field)) => {
            if field == 3 {
                if let Some(entry) = app.config.commands.get_mut(&command) {
                    entry.repeat = None;
                    entry.volume = None;
                    app.save_config();
                    app.refresh_manager();
                    app.status("overrides cleared");
                }
                return;
            }
            let titles = ["repeat count (1-10)", "gap ms (0-5000)", "volume (0-1)"];
            app.manager.popup_actioned(Popup::Text(TextInput::new(titles[field.min(2)], "")), ManagerPopupAction::OverridesValue { command, field });
        }
        (ManagerPopupAction::OverridesValue { command, field }, PopupValue::Text(text)) => {
            let entry = match app.config.commands.get_mut(&command) {
                Some(entry) => entry,
                None => return,
            };
            let ok = match field {
                0 => text.parse::<u32>().map(|v| v.clamp(1, 10)).map(|v| entry.repeat.get_or_insert(crate::model::Repeat::default()).count = v).is_ok(),
                1 => text.parse::<u32>().map(|v| v.min(5000)).map(|v| entry.repeat.get_or_insert(crate::model::Repeat::default()).gap_ms = v).is_ok(),
                _ => text.parse::<f32>().map(|v| v.clamp(0.0, 1.0)).map(|v| entry.volume = Some(v)).is_ok(),
            };
            if ok {
                app.save_config();
                app.refresh_manager();
                app.status("override saved");
            } else {
                app.status("invalid number");
            }
        }
        (ManagerPopupAction::DuplicateCommand { from }, PopupValue::Text(name)) => {
            if !crate::model::is_valid_name(&name) || app.config.commands.contains_key(&name) {
                app.status("invalid or taken name");
                return;
            }
            if let Some(command) = app.config.commands.get(&from).cloned() {
                app.config.commands.insert(name.clone(), command);
                app.save_config();
                app.refresh_manager();
                app.status(format!("command '{name}' created"));
            }
        }
        (ManagerPopupAction::DeleteCommand { name }, PopupValue::Yes) => {
            app.config.commands.remove(&name);
            app.save_config();
            app.refresh_manager();
            app.status(format!("command '{name}' deleted"));
        }
        (ManagerPopupAction::DuplicateMelody { from }, PopupValue::Text(name)) => {
            if !crate::model::is_valid_name(&name) {
                app.status("invalid name (a-z 0-9 _ -, max 32)");
                return;
            }
            app.duplicate_melody(&from, &name);
            app.refresh_manager();
        }
        (ManagerPopupAction::DeleteMelody { name }, PopupValue::Yes) => {
            app.delete_melody(&name);
            app.refresh_manager();
        }
        (ManagerPopupAction::ExportJson { melody }, PopupValue::Text(path)) => app.export_melody_json(&melody, &path),
        (ManagerPopupAction::ExportWavDir { melody, dir, dirs }, PopupValue::Index(i)) => match dir_pick(&dir, &dirs, i) {
            Some(DirPick::SaveHere) => {
                let initial = format!("{melody}.wav");
                open_wav_name(app, melody, dir, initial);
            }
            Some(DirPick::Parent) => {
                if let Some(parent) = dir.parent().map(|p| p.to_path_buf()) {
                    open_wav_dir(app, melody, parent);
                }
            }
            Some(DirPick::Dir(next)) => open_wav_dir(app, melody, next),
            None => {}
        },
        (ManagerPopupAction::ExportWavName { melody, dir }, PopupValue::Text(input)) => finish_wav_name(app, melody, dir, input),
        (ManagerPopupAction::ExportWavConfirm { melody, path }, PopupValue::Yes) => app.export_melody_wav(&melody, &path),
        (ManagerPopupAction::Import, PopupValue::Text(path)) => {
            app.import_file(&path);
            app.refresh_manager();
        }
        _ => {}
    }
}

pub const MANAGER_TABS: [ManagerTab; 2] = [ManagerTab::Commands, ManagerTab::Melodies];

pub fn tab_title(tab: ManagerTab) -> &'static str {
    match tab {
        ManagerTab::Commands => "Commands",
        ManagerTab::Melodies => "Melodies",
    }
}

/// Tab strip geometry on row `area.y + 1`, shared by render and mouse.
pub fn tab_strip(area: Rect) -> Vec<(ManagerTab, u16, u16)> {
    let mut x = area.x + 2;
    let mut out = Vec::new();
    for tab in MANAGER_TABS {
        let text = format!("[ {} ]", tab_title(tab));
        let x0 = x;
        x += text.len() as u16 + 1;
        out.push((tab, x0, x - 1));
    }
    out
}

pub fn tab_hit(strip: &[(ManagerTab, u16, u16)], y: u16, col: u16, row: u16) -> Option<ManagerTab> {
    if row != y {
        return None;
    }
    strip.iter().find(|(_, x0, x1)| col >= *x0 && col < *x1).map(|(tab, _, _)| *tab)
}

pub fn handle_mouse(app: &mut App, area: Rect, col: u16, row: u16) {
    let strip = tab_strip(Rect { x: area.x, y: area.y, width: area.width, height: 3 });
    if let Some(tab) = tab_hit(&strip, area.y + 1, col, row) {
        app.manager.tab = tab;
        return;
    }
    let footer_len = if area.width < 100 { 2 } else { 7 };
    let content = Rect { x: area.x, y: area.y + 3, width: area.width, height: area.height.saturating_sub(3 + footer_len) };
    let inner = crate::tui::inner_pad(content);
    if row <= inner.y || row >= inner.y + inner.height || col < inner.x || col >= inner.x + inner.width {
        return;
    }
    // Table header takes the first inner row; the offset tracks scrolling.
    let tab_idx = match app.manager.tab {
        ManagerTab::Commands => 0,
        ManagerTab::Melodies => 1,
    };
    let i = app.manager.offset[tab_idx].get() + (row - inner.y - 1) as usize;
    match app.manager.tab {
        ManagerTab::Commands => {
            if i < visible_commands(app).len() {
                app.manager.cmd_selected = i;
            }
        }
        ManagerTab::Melodies => {
            if i < visible_melodies(app).len() {
                app.manager.mel_selected = i;
            }
        }
    }
}

pub(crate) fn popup_scroll(app: &mut App, up: bool) {
    if let Some(popup) = app.manager.popup.as_mut() {
        popup.handle_scroll(up);
    }
}

pub(crate) fn popup_mouse(app: &mut App, area: Rect, col: u16, row: u16) {
    let Some(popup) = app.manager.popup.as_mut() else { return };
    if !matches!(popup, Popup::Palette(_) | Popup::List(_)) {
        return;
    }
    match popup.handle_mouse(area, col, row) {
        PopupOutcome::Pending => {}
        PopupOutcome::Cancelled => {
            app.manager.popup = None;
            app.manager.popup_action = None;
        }
        PopupOutcome::Done(value) => {
            let action = app.manager.popup_action.take();
            app.manager.popup = None;
            if let Some(action) = action {
                apply_popup(app, action, value);
            }
        }
    }
}

pub fn render(app: &App, frame: &mut Frame, area: Rect, compact: bool) {
    let strip = tab_strip(area);
    let mut spans = vec![ratatui::text::Span::raw(" ")];
    for (tab, _, _) in &strip {
        let text = format!("[ {} ]", tab_title(*tab));
        spans.push(if *tab == app.manager.tab { ratatui::text::Span::styled(text, palette::selected()) } else { ratatui::text::Span::styled(text, palette::accent()) });
        spans.push(ratatui::text::Span::raw(" "));
    }
    let footer_len = if compact { 2 } else { 7 };
    let chunks = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Length(3), ratatui::layout::Constraint::Fill(1), ratatui::layout::Constraint::Length(footer_len)]).split(area);
    frame.render_widget(Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::ALL).title(" Manager ")), chunks[0]);
    match app.manager.tab {
        ManagerTab::Commands => render_commands(app, frame, chunks[1], compact),
        ManagerTab::Melodies => render_melodies(app, frame, chunks[1], compact),
    }
    if compact {
        render_footer(app, frame, chunks[2]);
    } else {
        let footer = ratatui::layout::Layout::vertical([ratatui::layout::Constraint::Length(5), ratatui::layout::Constraint::Length(2)]).split(chunks[2]);
        render_waveform(app, frame, footer[0]);
        render_footer(app, frame, footer[1]);
    }
    if let Some(popup) = &app.manager.popup {
        popup.render(frame, area);
    }
}

fn render_waveform(app: &App, frame: &mut Frame, area: Rect) {
    let name = selected_melody(app).unwrap_or_default();
    let empty: &[u64] = &[];
    let widget = match app.manager.wave_cache.get(&name) {
        Some(data) => ratatui::widgets::Sparkline::default().data(data).style(palette::accent()),
        None => ratatui::widgets::Sparkline::default().data(empty),
    };
    frame.render_widget(Block::default().borders(Borders::ALL).title(format!(" Wave: {name} ")), area);
    frame.render_widget(widget, crate::tui::inner_pad(area));
}

fn render_commands(app: &App, frame: &mut Frame, area: Rect, compact: bool) {
    let rows_data = visible_commands(app);
    let header = if compact { vec!["command", "melody", "tempo", "time"] } else { vec!["command", "melody", "tempo", "events", "time", "*"] };
    let rows: Vec<Row> = rows_data
        .iter()
        .map(|(name, command)| {
            let meta = app.manager.meta_cache.get(&command.melody).and_then(|m| m.as_ref());
            let (tempo, events, time) = meta.map(|m| (m.tempo.to_string(), m.events.to_string(), format!("{:.1}s", m.duration_ms as f32 / 1000.0))).unwrap_or(("—".to_string(), "—".to_string(), "—".to_string()));
            let marker = if command.repeat.is_some() || command.volume.is_some() { "*" } else { "" };
            let name_cell = if meta.is_none() { format!("{name} !") } else { name.clone() };
            if compact { Row::new(vec![name_cell, command.melody.clone(), tempo, time]) } else { Row::new(vec![name_cell, command.melody.clone(), tempo, events, time, marker.to_string()]) }
        })
        .collect();
    let widths = if compact { vec![Constraint::Fill(2), Constraint::Fill(2), Constraint::Length(7), Constraint::Length(7)] } else { vec![Constraint::Fill(2), Constraint::Fill(2), Constraint::Length(7), Constraint::Length(7), Constraint::Length(7), Constraint::Length(2)] };
    let table = Table::new(rows, widths).header(Row::new(header).style(palette::dim())).row_highlight_style(palette::selected());
    let mut state = TableState::default();
    state.select(Some(app.manager.cmd_selected));
    *state.offset_mut() = app.manager.offset[0].get();
    frame.render_widget(Block::default().borders(Borders::ALL).title(" Commands "), area);
    frame.render_stateful_widget(table, crate::tui::inner_pad(area), &mut state);
    app.manager.offset[0].set(state.offset());
}

fn render_melodies(app: &App, frame: &mut Frame, area: Rect, compact: bool) {
    let rows_data = visible_melodies(app);
    let rows: Vec<Row> = rows_data
        .iter()
        .map(|name| {
            let meta = app.manager.meta_cache.get(name).and_then(|m| m.as_ref());
            let (tempo, events, time) = meta.map(|m| (m.tempo.to_string(), m.events.to_string(), format!("{:.1}s", m.duration_ms as f32 / 1000.0))).unwrap_or(("—".to_string(), "—".to_string(), "—".to_string()));
            let used_by: Vec<String> = app.config.commands.iter().filter(|(_, c)| &c.melody == name).map(|(k, _)| k.clone()).collect();
            if compact { Row::new(vec![name.clone(), tempo, time]) } else { Row::new(vec![name.clone(), tempo, events, time, used_by.join(",")]) }
        })
        .collect();
    let widths = if compact { vec![Constraint::Fill(1), Constraint::Length(7), Constraint::Length(7)] } else { vec![Constraint::Fill(2), Constraint::Length(7), Constraint::Length(7), Constraint::Length(7), Constraint::Fill(1)] };
    let header = if compact { vec!["melody", "tempo", "time"] } else { vec!["melody", "tempo", "events", "time", "used by"] };
    let table = Table::new(rows, widths).header(Row::new(header).style(palette::dim())).row_highlight_style(palette::selected());
    let mut state = TableState::default();
    state.select(Some(app.manager.mel_selected));
    *state.offset_mut() = app.manager.offset[1].get();
    frame.render_widget(Block::default().borders(Borders::ALL).title(" Melodies "), area);
    frame.render_stateful_widget(table, crate::tui::inner_pad(area), &mut state);
    app.manager.offset[1].set(state.offset());
}

fn render_footer(app: &App, frame: &mut Frame, area: Rect) {
    let mut lines = Vec::new();
    if app.manager.filtering || !app.manager.filter.is_empty() {
        lines.push(Line::from(format!("/{}\u{258C}", app.manager.filter)));
    }
    if let (Some(pos), Some(total)) = (app.audio.position(), app.audio.preview_duration()) {
        let ratio = (pos.as_secs_f32() / total.as_secs_f32().max(0.01)).clamp(0.0, 1.0);
        let filled = (ratio * 20.0) as usize;
        lines.push(Line::from(format!("▶ {:.1}s / {:.1}s {}{}", pos.as_secs_f32(), total.as_secs_f32(), "▓".repeat(filled), "░".repeat(20 - filled))));
    }
    if !lines.is_empty() {
        frame.render_widget(Paragraph::new(lines).style(Style::default()), area);
    }
}
