use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::model::*;
use crate::tui::audio::TuiAudio;
use crate::tui::create::{CreateState, OpenMelody};
use crate::tui::library::LibraryState;
use crate::tui::manager::{ManagerState, MelodyMeta};
use crate::tui::settings::SettingsState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Manager,
    Create,
    Library,
}

#[derive(Debug)]
pub enum AppStartError {
    Data(DataError),
    Audio(String),
}

pub const FOOTER_H: u16 = 3;

pub struct App {
    pub data_dir: PathBuf,
    pub config: ConfigFile,
    pub factory: Factory,
    pub view: View,
    pub term_area: std::cell::Cell<ratatui::layout::Rect>,
    pub manager: ManagerState,
    pub create: CreateState,
    pub library: LibraryState,
    pub settings: SettingsState,
    pub settings_open: bool,
    pub help_open: bool,
    pub audio: TuiAudio,
    pub status_msg: Option<(String, Instant)>,
    pub should_quit: bool,
    quit_armed: Option<Instant>,
}

impl App {
    pub fn new(data_dir: &Path) -> Result<Self, AppStartError> {
        let (config, _) = load_config(data_dir).map_err(AppStartError::Data)?;
        let audio = TuiAudio::new(config.settings.master_volume).map_err(|e| AppStartError::Audio(e.to_string()))?;
        let mut app =
            Self { data_dir: data_dir.to_path_buf(), config, factory: Factory::embedded(), view: View::Manager, term_area: std::cell::Cell::new(ratatui::layout::Rect::default()), manager: ManagerState::default(), create: CreateState::default(), library: LibraryState::default(), settings: SettingsState::default(), settings_open: false, help_open: false, audio, status_msg: None, should_quit: false, quit_armed: None };
        app.refresh_manager();
        Ok(app)
    }

    pub fn status(&mut self, message: impl Into<String>) {
        self.status_msg = Some((message.into(), Instant::now()));
    }

    fn modal_open(&self) -> bool {
        self.manager.popup.is_some() || self.manager.filtering || self.create.popup.is_some() || self.create.editor.is_some() || self.library.popup.is_some()
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        use crossterm::event::KeyModifiers;
        // Emergency exit first: Ctrl+C quits from anywhere, even inside modals.
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            self.request_quit();
            return;
        }
        if self.settings_open {
            crate::tui::settings::handle_key(self, key);
            return;
        }
        if self.help_open {
            match key.code {
                KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') => self.help_open = false,
                _ => {}
            }
            return;
        }
        // Q quits from anywhere except text entry, where it must stay typable.
        if key.code == KeyCode::Char('Q') && !self.text_popup_open() {
            self.request_quit();
            return;
        }
        if self.modal_open() {
            self.route_to_view(key);
            return;
        }
        let quit_key = matches!(key.code, KeyCode::Char('q')) && !(self.view == View::Create && self.create.focus == crate::tui::create::CreateFocus::Steps && self.create.open.is_some());
        match key.code {
            KeyCode::Char('1') => self.switch_view(View::Manager),
            KeyCode::Char('2') => self.switch_view(View::Create),
            KeyCode::Char('3') => self.switch_view(View::Library),
            KeyCode::Char('?') => self.help_open = true,
            KeyCode::F(2) => self.settings_open = true,
            KeyCode::Char('q') if quit_key => self.request_quit(),
            _ => self.route_to_view(key),
        }
    }

    fn text_popup_open(&self) -> bool {
        matches!(self.manager.popup, Some(crate::tui::popup::Popup::Text(_))) || matches!(self.create.popup, Some(crate::tui::popup::Popup::Text(_))) || matches!(self.library.popup, Some(crate::tui::popup::Popup::Text(_)))
    }

    fn route_to_view(&mut self, key: KeyEvent) {
        match self.view {
            View::Manager => crate::tui::manager::handle_key(self, key),
            View::Create if crate::tui::studio::studio_active(self.view_area()) => crate::tui::studio::handle_key(self, key),
            View::Create => crate::tui::create::handle_key(self, key),
            View::Library => crate::tui::library::handle_key(self, key),
        }
    }

    pub fn handle_mouse(&mut self, mouse: crossterm::event::MouseEvent) {
        if self.help_open {
            return;
        }
        if self.settings_open {
            if matches!(mouse.kind, crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left)) {
                crate::tui::settings::handle_mouse(self, self.term_area.get(), mouse.column, mouse.row);
            }
            return;
        }
        if self.modal_open() {
            // Popups react to clicks and the wheel only; hover/drag must never pick.
            match mouse.kind {
                crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left) => match self.view {
                    View::Create => crate::tui::create::popup_mouse(self, self.view_area(), mouse.column, mouse.row),
                    View::Manager => crate::tui::manager::popup_mouse(self, self.view_area(), mouse.column, mouse.row),
                    View::Library => {}
                },
                crossterm::event::MouseEventKind::ScrollUp => match self.view {
                    View::Create => crate::tui::create::popup_scroll(self, true),
                    View::Manager => crate::tui::manager::popup_scroll(self, true),
                    View::Library => {}
                },
                crossterm::event::MouseEventKind::ScrollDown => match self.view {
                    View::Create => crate::tui::create::popup_scroll(self, false),
                    View::Manager => crate::tui::manager::popup_scroll(self, false),
                    View::Library => {}
                },
                _ => {}
            }
            return;
        }
        match mouse.kind {
            crossterm::event::MouseEventKind::ScrollUp => {
                self.scroll_list(true);
                return;
            }
            crossterm::event::MouseEventKind::ScrollDown => {
                self.scroll_list(false);
                return;
            }
            _ => {}
        }
        if !matches!(mouse.kind, crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left)) {
            if self.view == View::Create {
                crate::tui::studio::handle_mouse(self, mouse);
            }
            return;
        }
        match self.view {
            View::Create => crate::tui::studio::handle_mouse(self, mouse),
            View::Manager => crate::tui::manager::handle_mouse(self, self.view_area(), mouse.column, mouse.row),
            View::Library => crate::tui::library::handle_mouse(self, self.view_area(), mouse.column, mouse.row),
        }
    }

    /// Mouse wheel over a main list moves the selection; ratatui keeps it
    /// visible on the next render. The Create grid has nothing to scroll.
    fn scroll_list(&mut self, up: bool) {
        match self.view {
            View::Manager => crate::tui::manager::scroll(self, up),
            View::Library => crate::tui::library::scroll(self, up),
            View::Create => {}
        }
    }

    pub(crate) fn view_area(&self) -> ratatui::layout::Rect {
        let term = self.term_area.get();
        ratatui::layout::Rect { x: term.x, y: term.y, width: term.width, height: term.height.saturating_sub(FOOTER_H) }
    }

    fn switch_view(&mut self, view: View) {
        self.audio.stop_pads();
        self.view = view;
        if view == View::Manager {
            self.refresh_manager();
        }
    }

    pub(crate) fn back_to_manager(&mut self) {
        self.switch_view(View::Manager);
    }

    pub fn request_quit(&mut self) {
        let dirty = self.create.open.as_ref().is_some_and(|open| open.dirty);
        if dirty && self.quit_armed.is_none_or(|at| at.elapsed().as_secs() > 5) {
            self.status("unsaved changes — press q again to quit");
            self.quit_armed = Some(Instant::now());
            return;
        }
        self.audio.stop_preview();
        self.should_quit = true;
    }

    pub fn tick(&mut self) {
        self.audio.poll();
        if self.view == View::Manager {
            crate::tui::manager::ensure_waveform(self);
        }
        if let Some((_, at)) = &self.status_msg
            && at.elapsed().as_secs() > 5
        {
            self.status_msg = None;
        }
        if self.create.loop_preview
            && self.create.preview_on
            && !self.audio.is_playing()
            && let Some(open) = &self.create.open
        {
            let body = open.body.clone();
            self.audio.play_melody(&body);
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        self.term_area.set(area);
        if area.width < 80 || area.height < 24 {
            let text = format!("terminal too small: {}×{} (min 80×24)", area.width, area.height);
            frame.render_widget(Paragraph::new(text).alignment(ratatui::layout::Alignment::Center), area);
            return;
        }
        let compact = area.width < 100;
        let chunks = ratatui::layout::Layout::vertical([Constraint::Fill(1), Constraint::Length(FOOTER_H)]).split(area);
        match self.view {
            View::Manager => crate::tui::manager::render(self, frame, chunks[0], compact),
            View::Create => crate::tui::studio::render(self, frame, chunks[0]),
            View::Library => crate::tui::library::render(self, frame, chunks[0]),
        }
        self.render_status(frame, chunks[1], compact);
        if self.settings_open {
            crate::tui::settings::render(self, frame, area);
        }
        if self.help_open {
            crate::tui::help::render(frame, area, self.view, self.view == View::Create && crate::tui::studio::studio_active(chunks[0]));
        }
    }

    fn render_status(&self, frame: &mut Frame, area: Rect, compact: bool) {
        use ratatui::widgets::{Block, Borders};
        let frame_block = |title| Block::default().borders(Borders::ALL).title(title).border_style(crate::tui::palette::dim()).title_style(crate::tui::palette::dim());
        if let Some((message, _)) = &self.status_msg {
            let widget = Paragraph::new(Line::from(format!(" {message}"))).style(crate::tui::palette::dim()).block(frame_block(" Status "));
            frame.render_widget(widget, area);
            return;
        }
        let hints = match self.view {
            View::Manager if compact => "1/2/3 views · Enter edit · Space play · ? help · q quit",
            View::Manager => "1/2/3 views · Tab tabs · Enter edit · Space play · / filter · m map · o over · a/d/Del · F2 · ? · q",
            View::Create if self.create.open.is_none() => "N new melody · 1 back to manager · ? help · Q quit",
            View::Create if crate::tui::studio::studio_active(self.view_area()) => crate::tui::studio::status_hints(self),
            View::Create if compact => "Tab focus · Space play · ^S save · ? help · Q quit",
            View::Create => match self.create.focus {
                crate::tui::create::CreateFocus::Steps => "a-l write · t tie · m mute · z/x oct · g grid · Enter voice · Tab · Space ^S ^Z ^Y · Esc back · F2 · ? · Q",
                crate::tui::create::CreateFocus::Tracker => "Ins add · Del ^D · [ ] move · + - len · , . voice · v multi · g snap · Tab · Space ^S ^Z ^Y · Esc back · F2 · ? · Q",
                crate::tui::create::CreateFocus::Transport => "← → field · - + adjust · l loop · Space ^S ^Z ^Y · Esc back · Tab · F2 · ? · Q",
            },
            View::Library if compact => "Tab section · Enter open · Space play · ? help · q quit",
            View::Library => "Tab section · Enter open · u use as · a apply · l load · Space play · F2 · ? · q",
        };
        let widget = Paragraph::new(format!(" {hints}")).style(crate::tui::palette::dim()).block(frame_block(" Keys "));
        frame.render_widget(widget, area);
    }

    pub fn save_config(&mut self) {
        if let Err(error) = save_config(&self.data_dir, &self.config) {
            self.status(format!("cannot save config: {error}"));
        }
    }

    pub fn refresh_manager(&mut self) {
        let mut commands: Vec<(String, Command)> = self.config.commands.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        commands.sort_by(|a, b| a.0.cmp(&b.0));
        self.manager.commands_cache = commands;
        let (melodies, _) = list_names(&self.data_dir, MELODIES_DIR);
        self.manager.melodies_cache = melodies;
        let mut metas = std::collections::HashMap::new();
        let names: Vec<String> = self.config.commands.values().map(|c| c.melody.clone()).chain(self.manager.melodies_cache.iter().cloned()).collect();
        for name in names {
            let meta = load_user_or_factory(&self.data_dir, &self.factory, &name).ok().map(|body| {
                let end_sec = body.events.iter().map(|e| (e.start + e.len) as f32 * 60.0 / body.tempo.max(1) as f32 / 96.0).fold(0.0, f32::max);
                MelodyMeta { tempo: body.tempo, events: body.events.len(), duration_ms: ((end_sec + 1.0) * 1000.0) as u64, description: body.description.clone() }
            });
            metas.insert(name, meta);
        }
        self.manager.meta_cache = metas;
        self.manager.wave_cache.clear();
        self.manager.cmd_selected = self.manager.cmd_selected.min(self.manager.commands_cache.len().saturating_sub(1));
        self.manager.mel_selected = self.manager.mel_selected.min(self.manager.melodies_cache.len().saturating_sub(1));
    }

    pub fn load_melody_body(&self, name: &str) -> Option<MelodyBody> {
        load_user_or_factory(&self.data_dir, &self.factory, name).ok()
    }

    pub fn all_melody_names(&self) -> Vec<String> {
        let (melodies, _) = list_names(&self.data_dir, MELODIES_DIR);
        let mut names = melodies;
        for key in self.factory.melodies.keys() {
            if !names.contains(key) {
                names.push(key.clone());
            }
        }
        names.sort();
        names
    }

    pub fn all_sound_names(&self) -> (Vec<String>, Vec<bool>) {
        let (mut names, _) = list_names(&self.data_dir, SOUNDS_DIR);
        let mut factory = vec![false; names.len()];
        for key in self.factory.sounds.keys() {
            if !names.contains(key) {
                names.push(key.clone());
                factory.push(true);
            }
        }
        (names, factory)
    }

    pub fn open_melody_by_name(&mut self, name: &str) {
        match self.load_melody_body(name) {
            Some(body) => self.open_melody(name.to_string(), body),
            None => self.status(format!("cannot open '{name}'")),
        }
    }

    pub fn handle_release(&mut self, key: KeyEvent) {
        crate::tui::create::handle_release(self, key);
    }

    pub fn open_melody(&mut self, name: String, body: MelodyBody) {
        self.audio.prerender(&body.kit.pads);
        // Grid-fitting music opens in Steps, off-grid legacy in Tracker.
        let steps = crate::tui::steps::open_state_for(&body);
        self.create.open = Some(OpenMelody { name, body, dirty: false });
        self.create.undo.clear();
        self.create.track_selected = 0;
        self.create.track_multi.clear();
        self.create.time_cursor = 0;
        self.create.step_track = 0;
        self.create.step_pos = 0;
        self.create.steps_mute = [false; crate::model::pattern::TRACK_COUNT];
        match steps {
            Some((res, octaves)) => {
                self.create.steps_res = res;
                self.create.steps_octave = octaves;
                self.create.focus = crate::tui::create::CreateFocus::Steps;
                self.create.studio.drawer = None;
                let used = self.create.open.as_ref().and_then(|open| crate::model::pattern::decompile_with_spb(&open.body.kit, &open.body.events, res)).map(|pattern| pattern.tracks.iter().filter(|t| t.steps.iter().any(|s| matches!(s, crate::model::pattern::Step::Note(_)))).count()).unwrap_or(0);
                // Files without a saved count (factory, legacy) auto-fit; user
                // files reopen exactly as saved, clamped to the live limits.
                let stored = self.create.open.as_ref().map(|open| open.body.tracks_shown).unwrap_or(0);
                self.create.tracks_visible = if stored == 0 { used.max(1) } else { stored.clamp(used.max(1), crate::model::pattern::TRACK_COUNT) };
                if let Some(open) = self.create.open.as_mut() {
                    open.body.tracks_shown = self.create.tracks_visible;
                }
            }
            None => {
                self.create.steps_res = 4;
                self.create.steps_octave = [4; crate::model::pattern::TRACK_COUNT];
                self.create.focus = crate::tui::create::CreateFocus::Tracker;
                self.create.studio.drawer = Some(crate::tui::studio::DrawerTab::Tracker);
                self.create.tracks_visible = crate::model::pattern::TRACK_COUNT;
                self.status("off-grid timing — Tracker view");
            }
        }
        self.create.pending_voice = std::array::from_fn(|_| None);
        self.create.studio.voice_row = 0;
        self.audio.clear_cache();
        self.view = View::Create;
    }

    pub fn new_melody(&mut self, name: &str) {
        if !is_valid_name(name) {
            self.status("invalid name (a-z 0-9 _ -, max 32)");
            return;
        }
        if self.data_dir.join(MELODIES_DIR).join(format!("{name}.json")).exists() {
            self.status(format!("melody '{name}' already exists"));
            return;
        }
        let kit = Kit { grid: [3, 4], pads: vec![default_pad(); 12] };
        let body = MelodyBody { description: String::new(), tempo: 120, volume: 1.0, repeat: Repeat::default(), kit, events: Vec::new(), track_meta: Default::default(), tracks_shown: 4 };
        self.create.open = Some(OpenMelody { name: name.to_string(), body, dirty: true });
        self.create.undo.clear();
        self.create.focus = crate::tui::create::CreateFocus::Steps;
        self.create.step_track = 0;
        self.create.step_pos = 0;
        self.create.steps_res = 4;
        self.create.steps_mute = [false; crate::model::pattern::TRACK_COUNT];
        self.create.steps_octave = [4; crate::model::pattern::TRACK_COUNT];
        self.create.tracks_visible = 4;
        self.create.pending_voice = std::array::from_fn(|_| None);
        self.create.studio.voice_row = 0;
        self.status(format!("new melody '{name}' (Ctrl+S to save)"));
    }

    /// Mirror the session track count into the open body before it is written.
    pub fn sync_tracks_shown(&mut self) {
        if let Some(open) = self.create.open.as_mut() {
            open.body.tracks_shown = self.create.tracks_visible;
        }
    }

    pub fn rename_open(&mut self, name: &str) {
        if !is_valid_name(name) {
            self.status("invalid name (a-z 0-9 _ -, max 32)");
            return;
        }
        let Some(open) = self.create.open.as_ref() else { return };
        if self.data_dir.join(MELODIES_DIR).join(format!("{name}.json")).exists() {
            self.status(format!("melody '{name}' already exists"));
            return;
        }
        let old = open.name.clone();
        self.sync_tracks_shown();
        let Some(open) = self.create.open.as_ref() else { return };
        let body = open.body.clone();
        if save_melody(&self.data_dir, name, &body).is_err() {
            self.status("cannot save melody");
            return;
        }
        let _ = std::fs::remove_file(self.data_dir.join(MELODIES_DIR).join(format!("{old}.json")));
        for command in self.config.commands.values_mut() {
            if command.melody == old {
                command.melody = name.to_string();
            }
        }
        self.save_config();
        if let Some(open) = self.create.open.as_mut() {
            open.name = name.to_string();
            open.dirty = false;
        }
        self.refresh_manager();
        self.status(format!("renamed to '{name}'"));
    }

    pub fn duplicate_open(&mut self, name: &str) {
        if !is_valid_name(name) {
            self.status("invalid name (a-z 0-9 _ -, max 32)");
            return;
        }
        if self.data_dir.join(MELODIES_DIR).join(format!("{name}.json")).exists() {
            self.status(format!("melody '{name}' already exists"));
            return;
        }
        self.sync_tracks_shown();
        let Some(open) = self.create.open.as_ref() else { return };
        let body = open.body.clone();
        if save_melody(&self.data_dir, name, &body).is_err() {
            self.status("cannot save melody");
            return;
        }
        self.create.open = Some(OpenMelody { name: name.to_string(), body, dirty: false });
        self.refresh_manager();
        self.status(format!("duplicated as '{name}'"));
    }

    pub fn duplicate_melody(&mut self, from: &str, to: &str) {
        if self.data_dir.join(MELODIES_DIR).join(format!("{to}.json")).exists() {
            self.status(format!("melody '{to}' already exists"));
            return;
        }
        match self.load_melody_body(from) {
            Some(body) => match save_melody(&self.data_dir, to, &body) {
                Ok(()) => self.status(format!("duplicated as '{to}'")),
                Err(error) => self.status(format!("cannot save: {error}")),
            },
            None => self.status(format!("cannot load '{from}'")),
        }
    }

    pub fn delete_melody(&mut self, name: &str) {
        let path = self.data_dir.join(MELODIES_DIR).join(format!("{name}.json"));
        match std::fs::remove_file(&path) {
            Ok(()) => self.status(format!("melody '{name}' deleted")),
            Err(error) => self.status(format!("cannot delete: {error}")),
        }
    }

    pub fn export_melody_json(&mut self, melody: &str, path: &str) {
        match self.load_melody_body(melody) {
            Some(body) => {
                let file = MelodyFile { format: FORMAT_MELODY.to_string(), version: FORMAT_VERSION, body };
                match serde_json::to_string_pretty(&file) {
                    Ok(json) => match std::fs::write(path, json) {
                        Ok(()) => self.status(format!("exported to {path}")),
                        Err(error) => self.status(format!("cannot write: {error}")),
                    },
                    Err(error) => self.status(format!("cannot encode: {error}")),
                }
            }
            None => self.status(format!("cannot load '{melody}'")),
        }
    }

    pub fn export_melody_wav(&mut self, melody: &str, path: &Path) {
        match self.load_melody_body(melody) {
            Some(body) => self.export_body_wav(&body, path),
            None => self.status(format!("cannot load '{melody}'")),
        }
    }

    /// Render an in-memory melody (the open, possibly unsaved one) to WAV.
    pub fn export_body_wav(&mut self, body: &MelodyBody, path: &Path) {
        let samples = crate::engine::render_melody(body, crate::engine::RENDER_RATE);
        match crate::engine::write_wav_16(path, &samples, crate::engine::RENDER_RATE) {
            Ok(()) => self.status(format!("exported to {}", path.display())),
            Err(error) => self.status(format!("cannot write: {error}")),
        }
    }

    pub fn import_file(&mut self, path: &str) {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.status(format!("cannot read: {error}"));
                return;
            }
        };
        let stem = Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("imported").to_string();
        match detect_format(&bytes) {
            Ok(FileKind::Melody) => match parse_melody_bytes(&bytes) {
                Ok((body, _)) => {
                    let name = self.unique_melody_name(&stem);
                    match save_melody(&self.data_dir, &name, &body) {
                        Ok(()) => {
                            self.add_free_command(&name);
                            self.status(format!("imported melody '{name}'"));
                        }
                        Err(error) => self.status(format!("cannot save: {error}")),
                    }
                }
                Err(error) => self.status(format!("import rejected: {error}")),
            },
            Ok(FileKind::Sound) => match parse_sound_bytes(&bytes) {
                Ok((pad, _)) => {
                    let name = self.unique_name(SOUNDS_DIR, &stem);
                    match save_sound(&self.data_dir, &name, &pad) {
                        Ok(()) => self.status(format!("imported sound '{name}'")),
                        Err(error) => self.status(format!("cannot save: {error}")),
                    }
                }
                Err(error) => self.status(format!("import rejected: {error}")),
            },
            Ok(FileKind::Bundle) => match parse_bundle_bytes(&bytes) {
                Ok((entries, _)) => {
                    let mut count = 0;
                    for entry in entries {
                        let name = self.unique_melody_name(&entry.name);
                        if save_melody(&self.data_dir, &name, &entry.body).is_ok() {
                            self.add_free_command(&name);
                            count += 1;
                        }
                    }
                    self.status(format!("imported {count} melodies"));
                }
                Err(error) => self.status(format!("import rejected: {error}")),
            },
            Err(error) => self.status(format!("import rejected: {error}")),
        }
    }

    fn unique_name(&self, subdir: &str, base: &str) -> String {
        let base = if is_valid_name(base) { base.to_string() } else { "imported".to_string() };
        if !self.data_dir.join(subdir).join(format!("{base}.json")).exists() {
            return base;
        }
        for i in 2..10000 {
            let candidate = format!("{base}_{i}");
            if !self.data_dir.join(subdir).join(format!("{candidate}.json")).exists() {
                return candidate;
            }
        }
        format!("{base}_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0))
    }

    fn unique_melody_name(&self, base: &str) -> String {
        self.unique_name(MELODIES_DIR, base)
    }

    fn add_free_command(&mut self, melody: &str) {
        if ensure_free_command(&mut self.config, melody) {
            self.save_config();
        }
    }

    pub(crate) fn load_pad(&self, name: &str, factory: bool) -> Option<Pad> {
        if factory { self.factory.sounds.get(name).map(|sound| Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks, voice: sound.voice, sound: Some(name.to_string()) }) } else { load_sound(&self.data_dir, name).map(|(pad, _)| pad).ok() }
    }

    pub fn load_sound_into_editor(&mut self, editor: &crate::tui::voice::VoiceEditor, name: &str, factory: bool) {
        let pad = match self.load_pad(name, factory) {
            Some(pad) => pad,
            None => {
                self.status(format!("cannot load sound '{name}'"));
                self.create.editor = Some(editor.clone());
                return;
            }
        };
        self.audio.clear_cache();
        self.audio.play_pad(&pad);
        let loaded = crate::tui::voice::VoiceEditor::open(editor.track, &pad);
        if crate::tui::steps::apply_track_voice(self, editor.track, &loaded) {
            // Picking a sound is the whole action: apply it and get out of
            // the way instead of leaving the editor open for another Esc.
            self.create.editor = None;
            self.status(format!("TR{} ← sound '{name}'", editor.track + 1));
        } else {
            // Refused (off-grid or out-of-range notes): keep the editor open
            // on the loaded voice so knobs or pitch can fix it; the apply
            // already explained why in the status line.
            self.create.editor = Some(loaded);
        }
    }

    pub fn save_editor_voice_as_sound(&mut self, editor: &crate::tui::voice::VoiceEditor, name: &str) {
        let pad = editor.to_pad();
        match save_sound(&self.data_dir, name, &pad) {
            Ok(()) => self.status(format!("sound '{name}' saved")),
            Err(error) => self.status(format!("cannot save: {error}")),
        }
        self.create.editor = Some(editor.clone());
    }

    pub fn copy_factory_melody(&mut self, factory: &str, name: &str) {
        let Some(body) = self.factory.melodies.get(factory).cloned() else { return };
        if self.data_dir.join(MELODIES_DIR).join(format!("{name}.json")).exists() {
            self.status(format!("melody '{name}' already exists"));
            return;
        }
        match save_melody(&self.data_dir, name, &body) {
            Ok(()) => {
                self.add_free_command(name);
                self.status(format!("melody '{name}' created"));
            }
            Err(error) => self.status(format!("cannot save: {error}")),
        }
    }

    pub fn copy_factory_sound(&mut self, factory: &str, name: &str) {
        let Some(sound) = self.factory.sounds.get(factory).cloned() else { return };
        let pad = Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks, voice: sound.voice, sound: None };
        match save_sound(&self.data_dir, name, &pad) {
            Ok(()) => self.status(format!("sound '{name}' saved")),
            Err(error) => self.status(format!("cannot save: {error}")),
        }
    }
}
