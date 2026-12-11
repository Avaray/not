use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};

use crate::model::{Event, MelodyBody, Pad, PresetFile, Repeat};
use crate::tui::app::App;
use crate::tui::palette;
use crate::tui::popup::{Popup, PopupOutcome, PopupValue, TextInput};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibrarySection {
    #[default]
    Melodies,
    Presets,
    Sounds,
}

#[derive(Debug, Default)]
pub struct LibraryState {
    pub section: LibrarySection,
    pub selected: [usize; 3],
    pub popup: Option<Popup>,
    pub popup_action: Option<LibraryPopupAction>,
}

#[derive(Debug, Clone)]
pub enum LibraryPopupAction {
    UseMelodyAs { factory: String },
    CopyPreset { factory: String },
    CopySound { factory: String },
}

fn section_index(section: LibrarySection) -> usize {
    match section {
        LibrarySection::Melodies => 0,
        LibrarySection::Presets => 1,
        LibrarySection::Sounds => 2,
    }
}

fn section_names(app: &App) -> Vec<String> {
    match app.library.section {
        LibrarySection::Melodies => app.factory.melodies.keys().cloned().collect(),
        LibrarySection::Presets => app.factory.presets.keys().cloned().collect(),
        LibrarySection::Sounds => app.factory.sounds.keys().cloned().collect(),
    }
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if let Some(popup) = app.library.popup.as_mut() {
        match popup.handle_key(key) {
            PopupOutcome::Pending => {}
            PopupOutcome::Cancelled => {
                app.library.popup = None;
                app.library.popup_action = None;
            }
            PopupOutcome::Done(value) => {
                let action = app.library.popup_action.take();
                app.library.popup = None;
                if let Some(action) = action {
                    apply_popup(app, action, value);
                }
            }
        }
        return;
    }
    match key.code {
        KeyCode::Tab => {
            app.library.section = match app.library.section {
                LibrarySection::Melodies => LibrarySection::Presets,
                LibrarySection::Presets => LibrarySection::Sounds,
                LibrarySection::Sounds => LibrarySection::Melodies,
            };
        }
        KeyCode::Up => {
            let i = section_index(app.library.section);
            app.library.selected[i] = app.library.selected[i].saturating_sub(1);
        }
        KeyCode::Down => {
            let i = section_index(app.library.section);
            let len = section_names(app).len();
            app.library.selected[i] = (app.library.selected[i] + 1).min(len.saturating_sub(1));
        }
        KeyCode::Char('u') => use_as(app),
        KeyCode::Char('a') => apply_preset(app),
        KeyCode::Char('l') => load_sound(app),
        KeyCode::Char(' ') | KeyCode::Char('p') => preview_selected(app),
        KeyCode::Enter => open_selected(app),
        _ => {}
    }
}

fn selected_name(app: &App) -> Option<String> {
    let names = section_names(app);
    names.into_iter().nth(app.library.selected[section_index(app.library.section)])
}

fn use_as(app: &mut App) {
    let Some(name) = selected_name(app) else { return };
    let (title, action) = match app.library.section {
        LibrarySection::Melodies => ("Use melody as", LibraryPopupAction::UseMelodyAs { factory: name }),
        LibrarySection::Presets => ("Copy preset as", LibraryPopupAction::CopyPreset { factory: name }),
        LibrarySection::Sounds => ("Copy sound as", LibraryPopupAction::CopySound { factory: name }),
    };
    app.library.popup = Some(Popup::Text(TextInput::new(title, "")));
    app.library.popup_action = Some(action);
}

fn apply_preset(app: &mut App) {
    if app.library.section != LibrarySection::Presets {
        return;
    }
    let Some(name) = selected_name(app) else { return };
    app.apply_preset_to_open(&name, true);
}

fn load_sound(app: &mut App) {
    if app.library.section != LibrarySection::Sounds {
        return;
    }
    let Some(name) = selected_name(app) else { return };
    app.load_sound_to_selected_pad(&name, true);
}

fn preview_selected(app: &mut App) {
    let Some(name) = selected_name(app) else { return };
    match app.library.section {
        LibrarySection::Melodies => {
            if app.audio.is_playing() {
                app.audio.stop_preview();
                return;
            }
            if let Some(body) = app.factory.melodies.get(&name) {
                app.audio.play_melody(body);
            }
        }
        // Sounds and presets restart on every press so browsing rows with
        // Space always plays the newly selected row.
        LibrarySection::Sounds => {
            app.audio.stop_preview();
            if let Some(sound) = app.factory.sounds.get(&name) {
                let pad = Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks };
                app.audio.play_melody(&sound_body(&pad));
            }
        }
        LibrarySection::Presets => {
            app.audio.stop_preview();
            if let Some(preset) = app.factory.presets.get(&name) {
                app.audio.play_melody(&strum_body(preset));
            }
        }
    }
}

fn open_selected(app: &mut App) {
    let Some(name) = selected_name(app) else { return };
    match app.library.section {
        LibrarySection::Melodies => app.open_melody_by_name(&name),
        LibrarySection::Presets => app.apply_preset_to_open(&name, true),
        LibrarySection::Sounds => app.load_sound_to_selected_pad(&name, true),
    }
}

fn sound_body(pad: &Pad) -> MelodyBody {
    MelodyBody { description: String::new(), tempo: 120, volume: 1.0, repeat: Repeat::default(), kit: crate::model::Kit { grid: [3, 4], pads: vec![*pad] }, events: vec![Event { start: 0, len: 48, pad: 0 }] }
}

fn strum_body(preset: &PresetFile) -> MelodyBody {
    let events = preset.pads.iter().enumerate().map(|(i, _)| Event { start: (i * 24) as u32, len: 12, pad: i }).collect();
    MelodyBody { description: String::new(), tempo: 120, volume: 1.0, repeat: Repeat::default(), kit: crate::model::Kit { grid: preset.grid, pads: preset.pads.clone() }, events }
}

fn apply_popup(app: &mut App, action: LibraryPopupAction, value: PopupValue) {
    let PopupValue::Text(name) = value else { return };
    if !crate::model::is_valid_name(&name) {
        app.status("invalid name (a-z 0-9 _ -, max 32)");
        return;
    }
    match action {
        LibraryPopupAction::UseMelodyAs { factory } => app.copy_factory_melody(&factory, &name),
        LibraryPopupAction::CopyPreset { factory } => app.copy_factory_preset(&factory, &name),
        LibraryPopupAction::CopySound { factory } => app.copy_factory_sound(&factory, &name),
    }
    app.refresh_manager();
}

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let tabs = [" Melodies ", " Presets ", " Sounds "];
    let tabs_widget = ratatui::widgets::Tabs::new(tabs).select(section_index(app.library.section)).style(palette::dim()).highlight_style(palette::accent());
    let chunks = ratatui::layout::Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).split(area);
    frame.render_widget(tabs_widget, chunks[0]);
    let names = section_names(app);
    if names.is_empty() {
        let widget = List::new(vec![ListItem::new("(empty)")]).block(Block::default().borders(Borders::ALL).title(" Library "));
        frame.render_widget(widget, chunks[1]);
    } else {
        let items: Vec<ListItem> = names.iter().map(|name| ListItem::new(name.as_str())).collect();
        let widget = List::new(items).block(Block::default().borders(Borders::ALL).title(" Library (read-only) ")).highlight_style(palette::selected());
        let mut state = ListState::default();
        state.select(Some(app.library.selected[section_index(app.library.section)]));
        frame.render_stateful_widget(widget, chunks[1], &mut state);
    }
    if let Some(popup) = &app.library.popup {
        popup.render(frame, area);
    }
}
