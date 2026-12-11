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

pub struct App {
    pub data_dir: PathBuf,
    pub config: ConfigFile,
    pub factory: Factory,
    pub view: View,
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
    last_area: std::cell::Cell<ratatui::layout::Rect>,
}

impl App {
    pub fn new(data_dir: &Path) -> Result<Self, AppStartError> {
        let (config, _) = load_config(data_dir).map_err(AppStartError::Data)?;
        let audio = TuiAudio::new(config.settings.master_volume).map_err(|e| AppStartError::Audio(e.to_string()))?;
        let mut app =
            Self { data_dir: data_dir.to_path_buf(), config, factory: Factory::embedded(), view: View::Manager, manager: ManagerState::default(), create: CreateState::default(), library: LibraryState::default(), settings: SettingsState::default(), settings_open: false, help_open: false, audio, status_msg: None, should_quit: false, quit_armed: None, last_area: std::cell::Cell::new(ratatui::layout::Rect::default()) };
        app.refresh_manager();
        Ok(app)
    }

    pub fn status(&mut self, message: impl Into<String>) {
        self.status_msg = Some((message.into(), Instant::now()));
    }

    fn modal_open(&self) -> bool {
        self.manager.popup.is_some() || self.manager.filtering || self.create.popup.is_some() || self.create.editor.is_some() || self.library.popup.is_some() || self.settings.capturing.is_some()
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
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
        if self.modal_open() {
            self.route_to_view(key);
            return;
        }
        let quit_key = matches!(key.code, KeyCode::Char('q')) && !(self.view == View::Create && matches!(self.create.focus, crate::tui::create::CreateFocus::Pads | crate::tui::create::CreateFocus::Steps) && self.create.open.is_some());
        match key.code {
            KeyCode::Char('1') => self.switch_view(View::Manager),
            KeyCode::Char('2') => self.switch_view(View::Create),
            KeyCode::Char('3') => self.switch_view(View::Library),
            KeyCode::Char('?') => self.help_open = true,
            KeyCode::F(2) => self.settings_open = true,
            KeyCode::Char('Q') => self.request_quit(),
            KeyCode::Char('c') if key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL) => self.request_quit(),
            KeyCode::Char('q') if quit_key => self.request_quit(),
            _ => self.route_to_view(key),
        }
    }

    fn route_to_view(&mut self, key: KeyEvent) {
        match self.view {
            View::Manager => crate::tui::manager::handle_key(self, key),
            View::Create => crate::tui::create::handle_key(self, key),
            View::Library => crate::tui::library::handle_key(self, key),
        }
    }

    fn switch_view(&mut self, view: View) {
        self.audio.stop_pads();
        self.view = view;
        if view == View::Manager {
            self.refresh_manager();
        }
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
        crate::tui::create::tick_recording(self);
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
        self.last_area.set(area);
        if area.width < 80 || area.height < 24 {
            let text = format!("terminal too small: {}×{} (min 80×24)", area.width, area.height);
            frame.render_widget(Paragraph::new(text).alignment(ratatui::layout::Alignment::Center), area);
            return;
        }
        let compact = area.width < 100;
        let chunks = ratatui::layout::Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).split(area);
        match self.view {
            View::Manager => crate::tui::manager::render(self, frame, chunks[0], compact),
            View::Create => crate::tui::create::render(self, frame, chunks[0], compact),
            View::Library => crate::tui::library::render(self, frame, chunks[0]),
        }
        self.render_status(frame, chunks[1], compact);
        if self.settings_open {
            crate::tui::settings::render(self, frame, area);
        }
        if self.help_open {
            crate::tui::help::render(frame, area, self.view);
        }
    }

    fn render_status(&self, frame: &mut Frame, area: Rect, compact: bool) {
        if let Some((message, _)) = &self.status_msg {
            frame.render_widget(Paragraph::new(Line::from(message.as_str())), area);
            return;
        }
        let hints = match self.view {
            View::Manager if compact => "1/2/3 views · Enter edit · Space play · ? help · q quit",
            View::Manager => "1/2/3 views · Tab tabs · Enter edit · Space play · / filter · m map · o over · a/d/Del · F2 · ? · q",
            View::Create if self.create.open.is_none() => "N new melody · 1 back to manager · ? help · Q quit",
            View::Create if compact => "Tab focus · Space play · ^S save · ? help · Q quit",
            View::Create => match self.create.focus {
                crate::tui::create::CreateFocus::Steps => "a-l write · Shift hear · t tie · m mute · z/x oct · g grid · Tab · Space · ^S · F2 · ? · Q",
                crate::tui::create::CreateFocus::Pads => "letters play · Enter edit · t/T preset · M mood · R rec · D desc · Tab · Space · ^S · F2 · ? · Q",
                crate::tui::create::CreateFocus::Tracker => "Ins add · Del ^D · [ ] move · + - len · , . pad · v multi · g snap · Tab · Space · F2 · ? · Q",
                crate::tui::create::CreateFocus::Transport => "← → field · - + adjust · l loop · Space play · Tab · F2 · ? · Q",
            },
            View::Library if compact => "Tab section · Enter open · Space play · ? help · q quit",
            View::Library => "Tab section · Enter open · u use as · a apply · l load · Space play · F2 · ? · q",
        };
        frame.render_widget(Paragraph::new(hints).style(crate::tui::palette::dim()), area);
    }

    pub fn keymap(&self) -> Vec<String> {
        self.config.settings.keymap.get("3x4").cloned().unwrap_or_default()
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

    pub fn all_preset_names(&self) -> (Vec<String>, Vec<bool>) {
        let (mut names, _) = list_names(&self.data_dir, PRESETS_DIR);
        let mut factory = vec![false; names.len()];
        for key in self.factory.presets.keys() {
            if !names.contains(key) {
                names.push(key.clone());
                factory.push(true);
            }
        }
        (names, factory)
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

    pub fn mouse_wanted(&self) -> bool {
        self.config.settings.mouse
    }

    pub fn handle_mouse(&mut self, col: u16, row: u16) {
        if !self.config.settings.mouse || self.modal_open() || self.settings_open || self.help_open {
            return;
        }
        if self.view != View::Create || self.create.focus != crate::tui::create::CreateFocus::Pads {
            return;
        }
        let Some(open) = &self.create.open else { return };
        let rows = open.body.kit.grid[0].max(1);
        let cols = open.body.kit.grid[1].max(1);
        if let Some(index) = crate::tui::create::pad_at(self.last_area.get(), col, row, rows, cols) {
            self.create.pad_selected = index;
            if let Some(pad) = self.create.open.as_ref().and_then(|o| o.body.kit.pads.get(index)).cloned() {
                self.audio.play_pad(&pad);
            }
        }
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
            }
            None => {
                self.create.steps_res = 4;
                self.create.steps_octave = [4; crate::model::pattern::TRACK_COUNT];
                self.create.focus = crate::tui::create::CreateFocus::Tracker;
                self.status("off-grid timing — Tracker view");
            }
        }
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
        let kit = self.user_starter_kit();
        let body = MelodyBody { description: String::new(), tempo: 120, volume: 1.0, repeat: Repeat::default(), kit, events: Vec::new() };
        self.create.open = Some(OpenMelody { name: name.to_string(), body, dirty: true });
        self.create.undo.clear();
        self.create.focus = crate::tui::create::CreateFocus::Steps;
        self.create.step_track = 0;
        self.create.step_pos = 0;
        self.create.steps_res = 4;
        self.create.steps_mute = [false; crate::model::pattern::TRACK_COUNT];
        self.create.steps_octave = [4; crate::model::pattern::TRACK_COUNT];
        self.status(format!("new melody '{name}' (Ctrl+S to save)"));
    }

    fn user_starter_kit(&self) -> Kit {
        load_preset(&self.data_dir, "starter").map(|(kit, _)| kit).unwrap_or(Kit { grid: [3, 4], pads: vec![default_pad(); 12] })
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

    pub fn export_melody_wav(&mut self, melody: &str, path: &str) {
        match self.load_melody_body(melody) {
            Some(body) => {
                let samples = crate::engine::render_melody(&body, crate::engine::RENDER_RATE);
                match crate::engine::write_wav_16(Path::new(path), &samples, crate::engine::RENDER_RATE) {
                    Ok(()) => self.status(format!("exported to {path}")),
                    Err(error) => self.status(format!("cannot write: {error}")),
                }
            }
            None => self.status(format!("cannot load '{melody}'")),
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
            Ok(FileKind::Preset) => match parse_preset_bytes(&bytes) {
                Ok((kit, _)) => {
                    let name = self.unique_name(PRESETS_DIR, &stem);
                    match save_preset(&self.data_dir, &name, &kit) {
                        Ok(()) => self.status(format!("imported preset '{name}'")),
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

    fn load_kit(&self, name: &str, factory: bool) -> Option<Kit> {
        if factory { self.factory.presets.get(name).map(|preset| Kit { grid: preset.grid, pads: preset.pads.clone() }) } else { load_preset(&self.data_dir, name).map(|(kit, _)| kit).ok() }
    }

    fn load_pad(&self, name: &str, factory: bool) -> Option<Pad> {
        if factory { self.factory.sounds.get(name).map(|sound| Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks }) } else { load_sound(&self.data_dir, name).map(|(pad, _)| pad).ok() }
    }

    pub fn apply_preset_to_open(&mut self, name: &str, factory: bool) {
        let Some(kit) = self.load_kit(name, factory) else {
            self.status(format!("cannot load preset '{name}'"));
            return;
        };
        let Some(open) = self.create.open.as_mut() else {
            self.status("open a melody in Create first (Manager → Enter)");
            return;
        };
        self.create.undo.push(open.body.clone());
        open.body.kit = kit;
        let pads = open.body.kit.pads.len();
        let before = open.body.events.len();
        open.body.events.retain(|e| e.pad < pads);
        open.dirty = true;
        self.audio.clear_cache();
        if before != open.body.events.len() {
            self.status(format!("preset '{name}' applied, some events dropped"));
        } else {
            self.status(format!("preset '{name}' applied"));
        }
    }

    pub fn save_open_kit_as_preset(&mut self, name: &str) {
        let Some(open) = &self.create.open else { return };
        match save_preset(&self.data_dir, name, &open.body.kit) {
            Ok(()) => self.status(format!("preset '{name}' saved")),
            Err(error) => self.status(format!("cannot save: {error}")),
        }
    }

    pub fn load_sound_to_selected_pad(&mut self, name: &str, factory: bool) {
        let Some(pad) = self.load_pad(name, factory) else {
            self.status(format!("cannot load sound '{name}'"));
            return;
        };
        let Some(open) = self.create.open.as_mut() else {
            self.status("open a melody in Create first (Manager → Enter)");
            return;
        };
        let selected = self.create.pad_selected;
        if selected >= open.body.kit.pads.len() {
            return;
        }
        self.create.undo.push(open.body.clone());
        open.body.kit.pads[selected] = pad;
        open.dirty = true;
        self.audio.clear_cache();
        self.audio.play_pad(&pad);
        self.status(format!("sound '{name}' loaded to pad {selected}"));
    }

    pub fn load_sound_into_editor(&mut self, editor: &crate::tui::pads::PadEditor, name: &str, factory: bool) {
        let pad = match self.load_pad(name, factory) {
            Some(pad) => pad,
            None => {
                self.status(format!("cannot load sound '{name}'"));
                self.create.editor = Some(editor.clone());
                return;
            }
        };
        if editor.track.is_none()
            && let Some(open) = self.create.open.as_mut()
            && let Some(slot) = open.body.kit.pads.get_mut(editor.pad)
        {
            *slot = pad;
            open.dirty = true;
        }
        self.audio.clear_cache();
        self.audio.play_pad(&pad);
        self.create.editor = Some(match editor.track {
            Some(track) => crate::tui::pads::PadEditor::open_track(track, &pad),
            None => crate::tui::pads::PadEditor::open(editor.pad, &pad),
        });
        self.status(format!("sound '{name}' loaded"));
    }

    pub fn save_editor_pad_as_sound(&mut self, editor: &crate::tui::pads::PadEditor, name: &str) {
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

    pub fn copy_factory_preset(&mut self, factory: &str, name: &str) {
        let Some(preset) = self.factory.presets.get(factory).cloned() else { return };
        let kit = Kit { grid: preset.grid, pads: preset.pads };
        match save_preset(&self.data_dir, name, &kit) {
            Ok(()) => self.status(format!("preset '{name}' saved")),
            Err(error) => self.status(format!("cannot save: {error}")),
        }
    }

    pub fn copy_factory_sound(&mut self, factory: &str, name: &str) {
        let Some(sound) = self.factory.sounds.get(factory).cloned() else { return };
        let pad = Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks };
        match save_sound(&self.data_dir, name, &pad) {
            Ok(()) => self.status(format!("sound '{name}' saved")),
            Err(error) => self.status(format!("cannot save: {error}")),
        }
    }
}
