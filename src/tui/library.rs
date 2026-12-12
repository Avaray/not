use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};

use crate::model::{Event, MelodyBody, Pad, Repeat};
use crate::tui::app::App;
use crate::tui::palette;
use crate::tui::popup::{ListSelect, Popup, PopupOutcome, PopupValue, TextInput};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibrarySection {
    #[default]
    Melodies,
    Sounds,
}

#[derive(Debug, Default)]
pub struct LibraryState {
    pub section: LibrarySection,
    pub selected: [usize; 2],
    /// Last rendered scroll offset per section; interior mutability because
    /// render borrows shared. Clicks map rows through it.
    pub offset: [std::cell::Cell<usize>; 2],
    pub popup: Option<Popup>,
    pub popup_action: Option<LibraryPopupAction>,
}

#[derive(Debug, Clone)]
pub enum LibraryPopupAction {
    UseMelodyAs { factory: String },
    CopySound { factory: String },
    SendToTrack { tracks: Vec<usize>, name: String },
}

fn section_index(section: LibrarySection) -> usize {
    match section {
        LibrarySection::Melodies => 0,
        LibrarySection::Sounds => 1,
    }
}

fn section_names(app: &App) -> Vec<String> {
    match app.library.section {
        LibrarySection::Melodies => app.factory.melodies.keys().cloned().collect(),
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
                LibrarySection::Melodies => LibrarySection::Sounds,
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
        KeyCode::Char(' ') | KeyCode::Char('p') => preview_selected(app),
        KeyCode::Enter => open_selected(app),
        KeyCode::Char('t') => send_to_track(app),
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
        LibrarySection::Sounds => ("Copy sound as", LibraryPopupAction::CopySound { factory: name }),
    };
    app.library.popup = Some(Popup::Text(TextInput::new(title, "")));
    app.library.popup_action = Some(action);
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
        // Sounds restart on every press so browsing rows with
        // Space always plays the newly selected row.
        LibrarySection::Sounds => {
            app.audio.stop_preview();
            if let Some(sound) = app.factory.sounds.get(&name) {
                let pad = Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks, voice: sound.voice, sound: Some(name.clone()) };
                app.audio.play_melody(&sound_body(&pad));
            }
        }
    }
}

fn open_selected(app: &mut App) {
    let Some(name) = selected_name(app) else { return };
    match app.library.section {
        LibrarySection::Melodies => app.open_melody_by_name(&name),
        LibrarySection::Sounds => preview_selected(app),
    }
}

fn sound_body(pad: &Pad) -> MelodyBody {
    MelodyBody { description: String::new(), tempo: 120, volume: 1.0, repeat: Repeat::default(), kit: crate::model::Kit { grid: [3, 4], pads: vec![pad.clone()] }, events: vec![Event { start: 0, len: 48, pad: 0 }], track_meta: Default::default(), tracks_shown: 0 }
}

fn apply_popup(app: &mut App, action: LibraryPopupAction, value: PopupValue) {
    match (action, value) {
        (LibraryPopupAction::SendToTrack { tracks, name }, PopupValue::Index(i)) => {
            let track = tracks.get(i).copied().unwrap_or(0);
            send_sound_to_track(app, track, &name);
        }
        (action, PopupValue::Text(name)) => {
            if !crate::model::is_valid_name(&name) {
                app.status("invalid name (a-z 0-9 _ -, max 32)");
                return;
            }
            match action {
                LibraryPopupAction::UseMelodyAs { factory } => app.copy_factory_melody(&factory, &name),
                LibraryPopupAction::CopySound { factory } => app.copy_factory_sound(&factory, &name),
                LibraryPopupAction::SendToTrack { .. } => {}
            }
            app.refresh_manager();
        }
        _ => {}
    }
}

/// Send the selected factory sound to a track of the open melody.
/// One visible track loads at once; more tracks ask which one (the
/// dialog shows each track's voice and note count).
fn send_to_track(app: &mut App) {
    if app.library.section != LibrarySection::Sounds {
        app.status("switch to the Sounds tab first");
        return;
    }
    let Some(name) = selected_name(app) else { return };
    let Some(open) = app.create.open.as_ref() else {
        app.status("open a melody in Create first (2 to switch)");
        return;
    };
    let Some(pattern) = crate::tui::steps::steps_pattern(app) else {
        app.status("off-grid content — Tracker only");
        return;
    };
    let visible = app.create.tracks_visible.max(1);
    if visible == 1 {
        send_sound_to_track(app, app.create.step_track.min(visible - 1), &name);
        return;
    }
    let mut tracks = Vec::new();
    let mut items = Vec::new();
    for track in 0..visible {
        let t = &pattern.tracks[track];
        let notes = t.steps.iter().filter(|s| matches!(s, crate::model::Step::Note(_))).count();
        let content = match notes {
            0 => "empty".to_string(),
            1 => "1 note".to_string(),
            n => format!("{n} notes"),
        };
        let dv = crate::tui::steps::display_voice(app, track, t);
        let voice = match (&dv.sound, dv.custom) {
            (Some(sound), _) => sound.clone(),
            (None, true) => format!("{}*", dv.instrument.as_str()),
            (None, false) => dv.instrument.as_str().to_string(),
        };
        let label = open.body.track_meta[track].label.clone().map(|l| format!(" {l}")).unwrap_or_default();
        let muted = if app.create.steps_mute[track] { " [M]" } else { "" };
        tracks.push(track);
        items.push(format!("TR{}{label} · {voice} · {content}{muted}", track + 1));
    }
    app.library.popup = Some(Popup::List(ListSelect::new("Send sound to track", items)));
    app.library.popup_action = Some(LibraryPopupAction::SendToTrack { tracks, name });
}

fn send_sound_to_track(app: &mut App, track: usize, name: &str) {
    let track = track.min(crate::model::pattern::TRACK_COUNT - 1);
    let Some(pad) = app.load_pad(name, true) else {
        app.status(format!("cannot load sound '{name}'"));
        return;
    };
    app.audio.clear_cache();
    app.audio.play_pad(&pad);
    if crate::tui::steps::apply_track_pad(app, track, &pad) {
        app.status(format!("TR{} ← sound '{name}'", track + 1));
    }
}

pub const LIBRARY_SECTIONS: [LibrarySection; 2] = [LibrarySection::Melodies, LibrarySection::Sounds];

pub fn section_title(section: LibrarySection) -> &'static str {
    match section {
        LibrarySection::Melodies => "Melodies",
        LibrarySection::Sounds => "Sounds",
    }
}

/// Tab strip geometry on row `area.y + 1`, shared by render and mouse.
pub fn tab_strip(area: Rect) -> Vec<(LibrarySection, u16, u16)> {
    let mut x = area.x + 2;
    let mut out = Vec::new();
    for section in LIBRARY_SECTIONS {
        let text = format!("[ {} ]", section_title(section));
        let x0 = x;
        x += text.len() as u16 + 1;
        out.push((section, x0, x - 1));
    }
    out
}

pub fn tab_hit(strip: &[(LibrarySection, u16, u16)], y: u16, col: u16, row: u16) -> Option<LibrarySection> {
    if row != y {
        return None;
    }
    strip.iter().find(|(_, x0, x1)| col >= *x0 && col < *x1).map(|(section, _, _)| *section)
}

/// Mouse wheel moves the selection; the list keeps it visible.
pub fn scroll(app: &mut App, up: bool) {
    let len = section_names(app).len();
    if len == 0 {
        return;
    }
    const STEP: usize = 3;
    let idx = section_index(app.library.section);
    let sel = app.library.selected[idx];
    app.library.selected[idx] = if up { sel.saturating_sub(STEP) } else { (sel + STEP).min(len - 1) };
}

pub fn handle_mouse(app: &mut App, area: Rect, col: u16, row: u16) {
    let strip = tab_strip(Rect { x: area.x, y: area.y, width: area.width, height: 3 });
    if let Some(section) = tab_hit(&strip, area.y + 1, col, row) {
        app.library.section = section;
        return;
    }
    let content = Rect { x: area.x, y: area.y + 3, width: area.width, height: area.height.saturating_sub(3) };
    let inner = crate::tui::inner_pad(content);
    if row < inner.y || row >= inner.y + inner.height || col < inner.x || col >= inner.x + inner.width {
        return;
    }
    let idx = section_index(app.library.section);
    let i = app.library.offset[idx].get() + (row - inner.y) as usize;
    if i < section_names(app).len() {
        app.library.selected[idx] = i;
    }
}

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    let strip = tab_strip(area);
    let mut spans = vec![ratatui::text::Span::raw(" ")];
    for (section, _, _) in &strip {
        let text = format!("[ {} ]", section_title(*section));
        spans.push(if *section == app.library.section { ratatui::text::Span::styled(text, palette::selected()) } else { ratatui::text::Span::styled(text, palette::accent()) });
        spans.push(ratatui::text::Span::raw(" "));
    }
    let chunks = ratatui::layout::Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).split(area);
    frame.render_widget(ratatui::widgets::Paragraph::new(ratatui::text::Line::from(spans)).block(Block::default().borders(Borders::ALL).title(" Sections ")), chunks[0]);
    let names = section_names(app);
    if names.is_empty() {
        let widget = List::new(vec![ListItem::new("(empty)")]);
        frame.render_widget(Block::default().borders(Borders::ALL).title(" Library "), chunks[1]);
        frame.render_widget(widget, crate::tui::inner_pad(chunks[1]));
    } else {
        let items: Vec<ListItem> = names.iter().map(|name| ListItem::new(name.as_str())).collect();
        let widget = List::new(items).highlight_style(palette::selected());
        let idx = section_index(app.library.section);
        let mut state = ListState::default();
        state.select(Some(app.library.selected[idx]));
        *state.offset_mut() = app.library.offset[idx].get();
        frame.render_widget(Block::default().borders(Borders::ALL).title(" Library (read-only) "), chunks[1]);
        frame.render_stateful_widget(widget, crate::tui::inner_pad(chunks[1]), &mut state);
        app.library.offset[idx].set(state.offset());
    }
    if let Some(popup) = &app.library.popup {
        popup.render(frame, area);
    }
}
