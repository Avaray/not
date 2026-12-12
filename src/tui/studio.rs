//! DAW-style Create view (the default on terminals 100x28 and larger).
//!
//! Same music model and key bindings as the classic view: this module only
//! redraws Create as transport bar + clip grid + bottom drawer, and adds
//! mouse control. Small terminals fall back to the classic renderer.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::model::pattern::{self, STEP_COUNT, STEPS_MAX_PADS, Step, TRACK_COUNT, step_ticks};
use crate::tui::app::{App, FOOTER_H};
use crate::tui::create::{CreateFocus, OpenMelody};
use crate::tui::palette;
use crate::tui::steps;
use crate::tui::tracker;
use crate::tui::voice::{self, ms_per_tick, note_name};

pub const STUDIO_MIN_W: u16 = 100;
/// Minimum height of the Create pane (full terminal minus the footer bar),
/// so a 100x28 terminal just qualifies for the studio view.
pub const STUDIO_MIN_H: u16 = 25;
const TRANSPORT_H: u16 = 3;
const DRAWER_H: u16 = 11;
const HEADER_W: u16 = 17;
const ROW_H: u16 = 2;
const MIN_CELL_W: u16 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerTab {
    #[default]
    Piano,
    Voice,
    Song,
    Tracker,
}

impl DrawerTab {
    pub const ALL: [DrawerTab; 4] = [DrawerTab::Piano, DrawerTab::Voice, DrawerTab::Song, DrawerTab::Tracker];

    pub fn title(self) -> &'static str {
        match self {
            DrawerTab::Piano => "Piano",
            DrawerTab::Voice => "Voice",
            DrawerTab::Song => "Song",
            DrawerTab::Tracker => "Tracker",
        }
    }

    fn next(self) -> DrawerTab {
        match self {
            DrawerTab::Piano => DrawerTab::Voice,
            DrawerTab::Voice => DrawerTab::Song,
            DrawerTab::Song => DrawerTab::Tracker,
            DrawerTab::Tracker => DrawerTab::Piano,
        }
    }

    fn prev(self) -> DrawerTab {
        match self {
            DrawerTab::Piano => DrawerTab::Tracker,
            DrawerTab::Voice => DrawerTab::Piano,
            DrawerTab::Song => DrawerTab::Voice,
            DrawerTab::Tracker => DrawerTab::Song,
        }
    }
}

#[derive(Debug, Default)]
pub struct StudioState {
    /// Open drawer tab; None means the grid has focus.
    pub drawer: Option<DrawerTab>,
    pub last_tab: DrawerTab,
    pub voice_row: usize,
    /// Active drag paint: true paints notes, false erases.
    pub paint: Option<bool>,
    /// Drag anchor, erased once the pointer leaves it (click alone selects).
    pub paint_anchor: Option<(usize, usize)>,
}

/// Studio needs room for transport + 2-line clip rows + drawer.
pub fn studio_active(area: Rect) -> bool {
    area.width >= STUDIO_MIN_W && area.height >= STUDIO_MIN_H
}

pub struct StudioLayout {
    pub transport: Rect,
    pub grid: Rect,
    pub drawer: Option<Rect>,
}

pub fn studio_layout(area: Rect, drawer_open: bool) -> StudioLayout {
    let drawer_h = if drawer_open { DRAWER_H } else { 0 };
    let grid_h = area.height.saturating_sub(TRANSPORT_H + drawer_h);
    let transport = Rect { x: area.x, y: area.y, width: area.width, height: TRANSPORT_H.min(area.height) };
    let grid = Rect { x: area.x, y: area.y + transport.height, width: area.width, height: grid_h };
    let drawer = drawer_open.then(|| Rect { x: area.x, y: area.y + transport.height + grid_h, width: area.width, height: area.height.saturating_sub(transport.height + grid_h) });
    StudioLayout { transport, grid, drawer }
}

// --- Grid geometry (shared by render and mouse hit-testing) ---

pub struct GridGeom {
    pub inner: Rect,
    pub cell_w: u16,
    pub pad_x: u16,
}

pub fn grid_geom(grid: Rect, visible: usize) -> Option<GridGeom> {
    let inner = Rect { x: grid.x + 1, y: grid.y + 1, width: grid.width.saturating_sub(2), height: grid.height.saturating_sub(2) };
    if inner.width < HEADER_W + MIN_CELL_W * STEP_COUNT as u16 || inner.height < 1 + ROW_H * visible.min(TRACK_COUNT) as u16 {
        return None;
    }
    let cell_w = (inner.width - HEADER_W) / STEP_COUNT as u16;
    let pad_x = (inner.width - HEADER_W - cell_w * STEP_COUNT as u16) / 2;
    Some(GridGeom { inner, cell_w, pad_x })
}

pub enum GridHit {
    Header { track: usize, mute: bool },
    Cell { track: usize, step: usize },
}

pub fn grid_hit(geom: &GridGeom, col: u16, row: u16) -> Option<GridHit> {
    let inner = geom.inner;
    let left = inner.x + geom.pad_x;
    if col < left || row <= inner.y {
        return None;
    }
    let track = (row - inner.y - 1) / ROW_H;
    if track >= TRACK_COUNT as u16 {
        return None;
    }
    let track = track as usize;
    let dx = col - left;
    if dx < HEADER_W {
        return Some(GridHit::Header { track, mute: dx >= HEADER_W - 2 });
    }
    let step = (dx - HEADER_W) / geom.cell_w;
    if step >= STEP_COUNT as u16 || dx >= HEADER_W + geom.cell_w * STEP_COUNT as u16 {
        return None;
    }
    Some(GridHit::Cell { track, step: step as usize })
}

// --- Transport bar buttons (shared by render and mouse) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportAction {
    PlayStop,
    Loop,
    Rename,
    Tempo(i32),
    Grid,
    Vol(i32),
    Save,
    Undo,
    Redo,
}

pub enum BarItem {
    Button { x0: u16, x1: u16, action: TransportAction, label: String },
    Label { x0: u16, x1: u16, text: String },
}

pub struct TransportBar {
    pub y: u16,
    pub items: Vec<BarItem>,
}

pub fn transport_bar(app: &App, open: &OpenMelody, area: Rect) -> TransportBar {
    let y = area.y + 1;
    let mut x = area.x + 2;
    let mut items = Vec::new();
    // Display width, not byte length: ▶/■ occupy two cells.
    let button = |x: &mut u16, items: &mut Vec<BarItem>, label: String, action: TransportAction| {
        let text = format!("[ {label} ]");
        let x0 = *x;
        *x += Line::from(text.as_str()).width() as u16 + 1;
        items.push(BarItem::Button { x0, x1: *x - 1, action, label: text });
    };
    let label = |x: &mut u16, items: &mut Vec<BarItem>, text: String| {
        let x0 = *x;
        *x += Line::from(text.as_str()).width() as u16 + 1;
        items.push(BarItem::Label { x0, x1: *x - 1, text });
    };
    let state = match (app.audio.position(), app.audio.preview_duration()) {
        (Some(pos), Some(total)) => format!("▶ {:.1}/{:.1}s", pos.as_secs_f32(), total.as_secs_f32()),
        _ => "▶ play".to_string(),
    };
    button(&mut x, &mut items, state, TransportAction::PlayStop);
    button(&mut x, &mut items, format!("loop {}", if app.create.loop_preview { "on" } else { "off" }), TransportAction::Loop);
    let dirty = if open.dirty { "*" } else { "" };
    label(&mut x, &mut items, format!("{}{dirty}", open.name));
    button(&mut x, &mut items, "-".to_string(), TransportAction::Tempo(-1));
    label(&mut x, &mut items, format!("{}BPM", open.body.tempo));
    button(&mut x, &mut items, "+".to_string(), TransportAction::Tempo(1));
    button(&mut x, &mut items, steps::resolution_label(app.create.steps_res).to_string(), TransportAction::Grid);
    button(&mut x, &mut items, "-".to_string(), TransportAction::Vol(-1));
    label(&mut x, &mut items, format!("vol{}%", (open.body.volume * 100.0) as i32));
    button(&mut x, &mut items, "+".to_string(), TransportAction::Vol(1));
    if open.dirty {
        button(&mut x, &mut items, "save".to_string(), TransportAction::Save);
    }
    button(&mut x, &mut items, "undo".to_string(), TransportAction::Undo);
    button(&mut x, &mut items, "redo".to_string(), TransportAction::Redo);
    TransportBar { y, items }
}

pub fn transport_hit(bar: &TransportBar, col: u16, row: u16) -> Option<TransportAction> {
    if row != bar.y {
        return None;
    }
    // The melody-name label (the first label) opens the rename dialog.
    if let Some(BarItem::Label { x0, x1, .. }) = bar.items.iter().find(|item| matches!(item, BarItem::Label { .. }))
        && col >= *x0
        && col < *x1
    {
        return Some(TransportAction::Rename);
    }
    bar.items.iter().find_map(|item| match item {
        BarItem::Button { x0, x1, action, .. } if col >= *x0 && col < *x1 => Some(*action),
        _ => None,
    })
}

// --- Drawer tabs (shared by render and mouse) ---

pub struct DrawerStrip {
    pub y: u16,
    pub tabs: Vec<(DrawerTab, u16, u16)>,
}

pub fn drawer_strip(drawer: Rect) -> DrawerStrip {
    let y = drawer.y + 1;
    let mut x = drawer.x + 2;
    let mut tabs = Vec::new();
    for tab in DrawerTab::ALL {
        let text = format!("[ {} ]", tab.title());
        let x0 = x;
        x += text.len() as u16 + 1;
        tabs.push((tab, x0, x - 1));
    }
    DrawerStrip { y, tabs }
}

pub fn drawer_tab_hit(strip: &DrawerStrip, col: u16, row: u16) -> Option<DrawerTab> {
    if row != strip.y {
        return None;
    }
    strip.tabs.iter().find(|(_, x0, x1)| col >= *x0 && col < *x1).map(|(tab, _, _)| *tab)
}

/// White piano keys in left-to-right order: (key, semitone).
pub const PIANO_WHITES: [(char, u8); 9] = [('a', 0), ('s', 2), ('d', 4), ('f', 5), ('g', 7), ('h', 9), ('j', 11), ('k', 12), ('l', 14)];
/// Black keys: (key, white index they follow).
pub const PIANO_BLACKS: [(char, usize); 6] = [('w', 0), ('e', 1), ('t', 3), ('y', 4), ('u', 5), ('o', 7)];
pub const PIANO_PITCH: u16 = 5;

pub struct PianoGeom {
    pub start_x: u16,
    pub black_y: u16,
    pub white_y: u16,
    pub oct_dec: (u16, u16),
    pub oct_inc: (u16, u16),
}

pub fn piano_geom(content: Rect) -> PianoGeom {
    let start_x = content.x + 2;
    let oct_x = content.x + 14;
    PianoGeom { start_x, black_y: content.y + 2, white_y: content.y + 3, oct_dec: (oct_x, oct_x + 4), oct_inc: (oct_x + 5, oct_x + 9) }
}

pub fn piano_key_hit(geom: &PianoGeom, col: u16, row: u16) -> Option<char> {
    if row == geom.black_y {
        for (key, after) in PIANO_BLACKS {
            let x0 = geom.start_x + (after as u16 + 1) * PIANO_PITCH - 2;
            if col >= x0 && col < x0 + 4 {
                return Some(key);
            }
        }
        return None;
    }
    if row == geom.white_y {
        for (i, (key, _)) in PIANO_WHITES.iter().enumerate() {
            let x0 = geom.start_x + i as u16 * PIANO_PITCH;
            if col >= x0 && col < x0 + 4 {
                return Some(*key);
            }
        }
    }
    None
}

pub fn piano_oct_hit(geom: &PianoGeom, content: Rect, col: u16, row: u16) -> Option<i32> {
    if row != content.y {
        return None;
    }
    if col >= geom.oct_dec.0 && col < geom.oct_dec.1 {
        Some(-1)
    } else if col >= geom.oct_inc.0 && col < geom.oct_inc.1 {
        Some(1)
    } else {
        None
    }
}

// --- Song tab fields (shared by render and mouse) ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SongAction {
    Select(usize),
    Adjust(usize, i32),
}

pub struct SongField {
    pub x0: u16,
    pub x1: u16,
    pub dec: (u16, u16),
    pub inc: (u16, u16),
    pub index: usize,
}

pub fn song_fields(content: Rect) -> Vec<SongField> {
    let mut x = content.x + 2;
    let mut fields = Vec::new();
    for index in 0..4 {
        // "[ - label value + ]" — label/value widths vary, recomputed in render.
        let x0 = x;
        x += 24;
        fields.push(SongField { x0, x1: x, dec: (x0 + 2, x0 + 5), inc: (x - 5, x - 2), index });
    }
    fields
}

pub fn song_hit(fields: &[SongField], content: Rect, col: u16, row: u16) -> Option<SongAction> {
    if row != content.y + 1 {
        return None;
    }
    fields.iter().find(|f| col >= f.x0 && col < f.x1).map(|f| {
        if col >= f.dec.0 && col < f.dec.1 {
            SongAction::Adjust(f.index, -1)
        } else if col >= f.inc.0 && col < f.inc.1 {
            SongAction::Adjust(f.index, 1)
        } else {
            SongAction::Select(f.index)
        }
    })
}

// --- Voice tab rows (shared by render and mouse) ---

pub struct VoiceGeom {
    pub first_y: u16,
    pub mute_x0: u16,
    pub row_x0: u16,
    pub row_x1: u16,
}

pub fn voice_geom(content: Rect) -> VoiceGeom {
    // Row layout: 8 (track) + 12 (name) + 1 + 14 (voice) + 2, then [M].
    VoiceGeom { first_y: content.y + 1, mute_x0: content.x + 37, row_x0: content.x + 2, row_x1: content.x + content.width.saturating_sub(2) }
}

pub struct VoiceHit {
    pub row: usize,
    pub mute: bool,
}

pub fn voice_hit(geom: &VoiceGeom, col: u16, row: u16) -> Option<VoiceHit> {
    if row < geom.first_y || col < geom.row_x0 || col >= geom.row_x1 {
        return None;
    }
    let track = (row - geom.first_y) as usize;
    if track >= TRACK_COUNT {
        return None;
    }
    Some(VoiceHit { row: track, mute: col >= geom.mute_x0 && col < geom.mute_x0 + 3 })
}

// --- Render ---

pub fn status_hints(app: &App) -> &'static str {
    match app.create.studio.drawer {
        None => "a-l write · t tie · m mute · z/x · g grid · Enter · Tab · p options · Space ^S ^Z ^Y · Esc back · ?",
        Some(DrawerTab::Piano) => "click/keys play+write · z/x octave · Tab next · Esc grid · Space ^Z ^Y",
        Some(DrawerTab::Voice) => "Up/Down track · Enter edit · p options · Tab next · Esc grid · ^Z ^Y",
        Some(DrawerTab::Song) => "← → field · - + adjust · D text · Tab next · Esc grid · ^Z ^Y",
        Some(DrawerTab::Tracker) => "Ins add · Del · [ ] move · + - len · Tab next · Esc grid · ^Z ^Y",
    }
}

pub fn render(app: &App, frame: &mut Frame, area: Rect) {
    if !studio_active(area) {
        crate::tui::create::render(app, frame, area, area.width < 100);
        return;
    }
    let Some(open) = app.create.open.as_ref() else {
        let hint = Paragraph::new("No melody open — pick one in Manager (Enter), or press N for new").alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(hint, area);
        if let Some(popup) = &app.create.popup {
            popup.render(frame, area);
        }
        return;
    };
    let layout = studio_layout(area, app.create.studio.drawer.is_some());
    render_transport(app, open, frame, layout.transport);
    render_grid(app, open, frame, layout.grid);
    if let (Some(tab), Some(drawer)) = (app.create.studio.drawer, layout.drawer) {
        render_drawer(app, open, frame, drawer, tab);
    }
    if let Some(popup) = &app.create.popup {
        popup.render(frame, area);
    }
    if let Some(editor) = &app.create.editor {
        voice::render_editor(frame, area, editor);
    }
}

fn render_transport(app: &App, open: &OpenMelody, frame: &mut Frame, area: Rect) {
    let bar = transport_bar(app, open, area);
    let name_x0 = bar.items.iter().find_map(|item| match item {
        BarItem::Label { x0, .. } => Some(*x0),
        _ => None,
    });
    let mut spans = vec![Span::raw(" ")];
    for item in &bar.items {
        match item {
            BarItem::Button { action, label, .. } => {
                let style = match action {
                    TransportAction::PlayStop if app.audio.position().is_some() => palette::ok(),
                    TransportAction::Loop if app.create.loop_preview => palette::ok(),
                    TransportAction::Save => palette::warn(),
                    _ => palette::accent(),
                };
                spans.push(Span::styled(format!("{label} "), style));
            }
            BarItem::Label { x0, text, .. } => {
                // The melody name is clickable (rename); other labels are not.
                let style = if Some(*x0) == name_x0 { palette::accent().add_modifier(Modifier::BOLD) } else { Style::default().add_modifier(Modifier::BOLD) };
                spans.push(Span::styled(format!("{text} "), style));
            }
        }
    }
    let widget = Paragraph::new(Line::from(spans)).block(Block::default().borders(Borders::ALL).title(" Transport "));
    frame.render_widget(widget, area);
}

fn play_step(app: &App, open: &OpenMelody) -> Option<usize> {
    let pos = app.audio.position()?;
    let tick = (pos.as_secs_f32() * 1000.0 / ms_per_tick(open.body.tempo)) as u32;
    let step = tick / step_ticks(app.create.steps_res);
    (step < STEP_COUNT as u32).then_some(step as usize)
}

/// Truncate to `width` chars (never splitting UTF-8) and pad with spaces.
fn fit_label(text: &str, width: usize) -> String {
    let taken: String = text.chars().take(width).collect();
    let wide = Line::from(taken.as_str()).width();
    format!("{taken}{}", " ".repeat(width.saturating_sub(wide)))
}

fn center_text(text: &str, width: usize) -> String {
    let wide = Line::from(text).width();
    if wide >= width {
        return text.chars().take(width).collect();
    }
    let pad = width - wide;
    format!("{}{}{}", " ".repeat(pad / 2), text, " ".repeat(pad - pad / 2))
}

const PLAY_BG: Color = Color::Rgb(0x33, 0x33, 0x46);
const ALT_BG: Color = Color::Rgb(0x12, 0x12, 0x1A);
const BEAT_BG: Color = Color::Rgb(0x1C, 0x1C, 0x28);
const ALT_BEAT_BG: Color = Color::Rgb(0x22, 0x22, 0x32);

fn empty_bg(track: usize, step: usize, playing: bool) -> Option<Color> {
    if playing {
        return Some(PLAY_BG);
    }
    match (track % 2 == 1, step.is_multiple_of(4)) {
        (false, false) => None,
        (true, false) => Some(ALT_BG),
        (false, true) => Some(BEAT_BG),
        (true, true) => Some(ALT_BEAT_BG),
    }
}

fn render_grid(app: &App, open: &OpenMelody, frame: &mut Frame, area: Rect) {
    let res = steps::resolution_label(app.create.steps_res);
    let focused = app.create.studio.drawer.is_none();
    let Some(pattern) = steps::steps_pattern(app) else {
        let mut block = Block::default().title(format!(" Steps {res} · off-grid ")).borders(Borders::ALL);
        if focused {
            block = block.border_style(palette::accent());
        }
        let lines = vec![Line::from(" this melody needs off-grid timing or more voices than the grid holds,"), Line::from(" open the Tracker panel (v) — or press g to try another grid.")];
        frame.render_widget(Paragraph::new(lines).block(block), area);
        return;
    };
    let Some(geom) = grid_geom(area, app.create.tracks_visible) else {
        let block = Block::default().title(" Steps ").borders(Borders::ALL);
        frame.render_widget(Paragraph::new(" too narrow for clips").block(block), area);
        return;
    };
    let used = pattern::pad_count(&pattern, false);
    let mut block = Block::default().title(format!(" Steps {res} · {} beats · {used}/{STEPS_MAX_PADS} voices ", steps::grid_beats(app.create.steps_res))).borders(Borders::ALL);
    if focused {
        block = block.border_style(palette::accent());
    }
    let cell = geom.cell_w as usize;
    let playing = play_step(app, open);
    let mut lines: Vec<Line> = Vec::new();
    let pad = " ".repeat(geom.pad_x as usize);
    // Step-number header.
    let mut header = vec![Span::raw(format!("{pad}{}", " ".repeat(HEADER_W as usize)))];
    for s in 0..STEP_COUNT {
        let num = format!("{}", s + 1);
        let mut style = palette::dim();
        if s % 4 == 0 {
            style = Style::default().add_modifier(Modifier::BOLD);
        }
        if playing == Some(s) {
            style = Style::default().bg(PLAY_BG).add_modifier(Modifier::BOLD | Modifier::REVERSED);
        }
        header.push(Span::styled(center_text(&num, cell), style));
    }
    lines.push(Line::from(header));
    let visible = app.create.tracks_visible.min(TRACK_COUNT);
    for t in 0..visible {
        let track = &pattern.tracks[t];
        let muted = app.create.steps_mute[t];
        let selected = app.create.step_track == t;
        let meta = &open.body.track_meta[t];
        let color = meta.color.map(palette::track_color).unwrap_or_else(|| palette::instrument_color(track.instrument));
        let name = meta.label.clone().unwrap_or_else(|| track.instrument.as_str().to_string());
        for line in 0..ROW_H {
            let mut spans = vec![Span::raw(pad.clone())];
            if line == 0 {
                let marker = if selected { ">" } else { " " };
                let prefix = format!("{marker}TR{} ", t + 1);
                spans.push(Span::styled(prefix, if selected { palette::accent() } else { Style::default() }));
                spans.push(Span::styled(fit_label(&name, 9), if muted { palette::dim() } else { Style::default().fg(color).add_modifier(Modifier::BOLD) }));
                if muted {
                    spans.push(Span::styled(" M ", palette::error()));
                } else {
                    spans.push(Span::styled("   ", palette::dim()));
                }
            } else {
                spans.push(Span::raw(" ".repeat(HEADER_W as usize)));
            }
            for (s, cell_step) in track.steps.iter().enumerate() {
                let cursor = focused && app.create.step_track == t && app.create.step_pos == s;
                let continues = s + 1 < STEP_COUNT && track.steps[s + 1] == Step::Tie;
                // Blocks breathe: a gap column after every block end, while
                // ties stay connected to their head.
                let gap = !matches!(*cell_step, Step::Empty) && !continues;
                let main_w = cell - usize::from(gap);
                let mut style = Style::default();
                let text = match *cell_step {
                    Step::Note(note) => {
                        style = Style::default().bg(color).fg(Color::Black).add_modifier(Modifier::BOLD);
                        if line == 0 { center_text(&note_name(note), main_w) } else { " ".repeat(main_w) }
                    }
                    Step::Tie => {
                        style = Style::default().bg(color);
                        " ".repeat(main_w)
                    }
                    Step::Empty => {
                        if let Some(bg) = empty_bg(t, s, playing == Some(s)) {
                            style = style.bg(bg);
                        }
                        if s % 4 == 0 {
                            style = style.add_modifier(Modifier::DIM);
                            center_text("·", cell)
                        } else {
                            " ".repeat(cell)
                        }
                    }
                };
                if muted {
                    style = style.add_modifier(Modifier::DIM);
                }
                if cursor {
                    style = style.add_modifier(Modifier::REVERSED);
                }
                spans.push(Span::styled(text, style));
                if gap {
                    let mut gap_style = Style::default();
                    if let Some(bg) = empty_bg(t, s, playing == Some(s)) {
                        gap_style = gap_style.bg(bg);
                    }
                    if muted {
                        gap_style = gap_style.add_modifier(Modifier::DIM);
                    }
                    if cursor {
                        gap_style = gap_style.add_modifier(Modifier::REVERSED);
                    }
                    spans.push(Span::styled(" ", gap_style));
                }
            }
            lines.push(Line::from(spans));
        }
    }
    if visible < TRACK_COUNT {
        // Clickable add-track row in the header column, under the last track.
        let mut spans = vec![Span::raw(pad.clone())];
        spans.push(Span::styled(" [+] ", palette::accent().add_modifier(Modifier::BOLD)));
        spans.push(Span::styled(fit_label("add track", 9), palette::dim()));
        spans.push(Span::raw("   "));
        lines.push(Line::from(spans));
        lines.push(Line::from(Span::raw(" ".repeat(geom.pad_x as usize + HEADER_W as usize))));
    }
    lines.push(Line::from(Span::styled(" piano a-l write · t tie · m mute · z/x octave · g grid · Enter voice · click paints, drag draws/erases", palette::dim())));
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn drawer_content(drawer: Rect) -> Rect {
    Rect { x: drawer.x + 1, y: drawer.y + 2, width: drawer.width.saturating_sub(2), height: drawer.height.saturating_sub(3) }
}

fn render_drawer(app: &App, open: &OpenMelody, frame: &mut Frame, area: Rect, tab: DrawerTab) {
    let strip = drawer_strip(area);
    let mut first: Vec<Span> = vec![Span::raw(" ")];
    for (t, _, _) in &strip.tabs {
        let text = format!("[ {} ]", t.title());
        first.push(if *t == tab { Span::styled(text, palette::selected()) } else { Span::styled(text, palette::accent()) });
        first.push(Span::raw(" "));
    }
    let content = drawer_content(area);
    let mut lines = vec![Line::from(first)];
    match tab {
        DrawerTab::Piano => render_piano(app, &mut lines, content),
        DrawerTab::Voice => render_voice(app, &mut lines, content),
        DrawerTab::Song => render_song(app, open, &mut lines, content),
        DrawerTab::Tracker => {
            let play_tick = app.audio.position().map(|pos| (pos.as_secs_f32() * 1000.0 / ms_per_tick(open.body.tempo)) as u32);
            tracker::render(frame, content, &open.body, app.create.track_selected, &app.create.track_multi, app.create.snap_idx, play_tick, app.create.time_cursor, false);
        }
    }
    // The Tracker tab draws itself into the content rect; other tabs join the lines.
    let widget = Paragraph::new(lines).block(Block::default().borders(Borders::ALL).title(" Panels ").border_style(palette::accent()));
    frame.render_widget(widget, area);
}

fn render_piano(app: &App, lines: &mut Vec<Line<'static>>, content: Rect) {
    let geom = piano_geom(content);
    let track = app.create.step_track;
    let oct = app.create.steps_octave[track];
    let inst = steps::steps_pattern(app).map(|p| p.tracks[track].instrument.as_str().to_string()).unwrap_or_default();
    lines.push(Line::from(format!("  octave {oct:<2}   [<]  [>]  TR{} {inst} (z/x octave, keys write at cursor)", track + 1)));
    lines.push(Line::from(""));
    let total = PIANO_WHITES.len() * PIANO_PITCH as usize + 2;
    let mut blacks = vec![' '; total];
    let mut boxes = Vec::new();
    for (key, after) in PIANO_BLACKS {
        let at = (after as u16 + 1) * PIANO_PITCH - 2 + 2;
        let box_text = format!("[{key}]");
        for (i, ch) in box_text.chars().enumerate() {
            if (at as usize + i) < total {
                blacks[at as usize + i] = ch;
            }
        }
        boxes.push(at as usize);
    }
    let black_style = Style::default().fg(Color::Rgb(0xFF, 0xE1, 0x4D)).add_modifier(Modifier::BOLD);
    let mut spans = Vec::new();
    let mut i = 0;
    while i < total {
        if boxes.contains(&i) {
            let text: String = blacks[i..(i + 3).min(total)].iter().collect();
            spans.push(Span::styled(text, black_style));
            i += 3;
        } else {
            spans.push(Span::raw(" "));
            i += 1;
        }
    }
    lines.push(Line::from(spans));
    let mut whites = String::new();
    whites.push_str("  ");
    for (key, _) in PIANO_WHITES {
        whites.push_str(&format!("[{key}]  "));
    }
    lines.push(Line::from(whites));
    let mut names = String::from("  ");
    for (_, semi) in PIANO_WHITES {
        let midi = (12 * (oct as i16 + 1) + semi as i16).clamp(0, 127) as u8;
        names.push_str(&center_text(&note_name(midi), PIANO_PITCH as usize));
    }
    lines.push(Line::from(Span::styled(names, palette::dim())));
    lines.push(Line::from(Span::styled(" click a key (or press a-l) to write it at the cursor · Shift+key hears only", palette::dim())));
    let _ = geom;
}

fn render_voice(app: &App, lines: &mut Vec<Line<'static>>, content: Rect) {
    lines.push(Line::from(Span::styled("  track  name          voice           mute  range    knobs (Up/Down select, Enter edits, p options)", palette::dim())));
    let pattern = steps::steps_pattern(app);
    let visible = app.create.tracks_visible.min(TRACK_COUNT);
    for t in 0..visible {
        let (inst, name, color, range, knobs) = match &pattern {
            Some(p) => {
                let track = &p.tracks[t];
                let dv = steps::display_voice(app, t, track);
                let (lo, hi) = dv.instrument.note_range();
                let k = &dv.tweaks;
                let meta = app.create.open.as_ref().map(|open| open.body.track_meta[t].clone()).unwrap_or_default();
                let color = meta.color.map(palette::track_color).unwrap_or_else(|| palette::instrument_color(dv.instrument));
                // A loaded pack sound keeps its fallback instrument id; the voice
                // column shows the sound name, "*" only when the name is gone.
                let inst = match (&dv.sound, dv.custom) {
                    (Some(name), _) => name.clone(),
                    (None, true) => format!("{}*", dv.instrument.as_str()),
                    (None, false) => dv.instrument.as_str().to_string(),
                };
                (inst, meta.label.unwrap_or_default(), color, format!("{}-{}", note_name(lo), note_name(hi)), format!("lvl{} bri{} dec{} det{} gri{} pan{} res{}", k.level, k.brightness, k.decay, k.detune, k.grit, k.pan, k.reso))
            }
            None => ("-".to_string(), String::new(), Color::Reset, "-".to_string(), String::new()),
        };
        let marker = if app.create.studio.voice_row == t { ">" } else { " " };
        let mute = if app.create.steps_mute[t] { "M" } else { " " };
        let row_selected = app.create.studio.voice_row == t;
        let mut spans = vec![Span::raw(format!("  {marker} TR{} ", t + 1)), Span::styled(fit_label(&name, 12), Style::default().fg(color).add_modifier(Modifier::BOLD))];
        spans.push(Span::raw(format!(" {}", fit_label(&inst, 14))));
        spans.push(Span::raw("  ".to_string()));
        spans.push(if app.create.steps_mute[t] { Span::styled(format!("[{mute}]"), palette::error()) } else { Span::raw(format!("[{mute}]")) });
        spans.push(Span::styled(format!("  {range:7.7}  {knobs}"), palette::dim()));
        if row_selected {
            for span in &mut spans {
                span.style = span.style.add_modifier(Modifier::REVERSED);
            }
        }
        lines.push(Line::from(spans));
    }
    let _ = content;
}

fn render_song(app: &App, open: &OpenMelody, lines: &mut Vec<Line<'static>>, content: Rect) {
    lines.push(Line::from(Span::styled("  click -/+ or pick a field with ← →, adjust with - +", palette::dim())));
    let fields = song_fields(content);
    let values = [format!("tempo {}", open.body.tempo), format!("vol {}%", (open.body.volume * 100.0) as i32), format!("repeat {}x", open.body.repeat.count), format!("gap {}", open.body.repeat.gap_ms)];
    let mut spans = vec![Span::raw("  ")];
    for (field, value) in fields.iter().zip(values.iter()) {
        let text = format!("[ - {:<16} + ]", value);
        spans.push(if app.create.transport_field == field.index { Span::styled(text, palette::selected()) } else { Span::raw(text) });
    }
    lines.push(Line::from(spans));
    lines.push(Line::from(format!("  description: {}", open.body.description)));
    lines.push(Line::from(Span::styled("  D edit description · Ctrl+S save · c clear all notes · loop and play live in the Transport bar", palette::dim())));
}

// --- Keyboard ---

fn open_tab(app: &mut App, tab: DrawerTab) {
    app.create.studio.drawer = Some(tab);
    app.create.studio.last_tab = tab;
}

fn sync_focus(app: &mut App) {
    app.create.focus = match app.create.studio.drawer {
        None | Some(DrawerTab::Piano) | Some(DrawerTab::Voice) => CreateFocus::Steps,
        Some(DrawerTab::Song) => CreateFocus::Transport,
        Some(DrawerTab::Tracker) => CreateFocus::Tracker,
    };
}

fn send_key(app: &mut App, focus: CreateFocus, code: KeyCode) {
    app.create.focus = focus;
    crate::tui::create::handle_key(app, KeyEvent::new(code, KeyModifiers::empty()));
    sync_focus(app);
}

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if app.create.editor.is_some() || app.create.popup.is_some() {
        crate::tui::create::handle_key(app, key);
        return;
    }
    if app.create.open.is_none() {
        crate::tui::create::handle_key(app, key);
        return;
    }
    let drawer = app.create.studio.drawer;
    match key.code {
        KeyCode::Tab => match drawer {
            None => open_tab(app, app.create.studio.last_tab),
            Some(tab) => open_tab(app, tab.next()),
        },
        KeyCode::Esc => {
            if app.create.studio.drawer.is_some() {
                app.create.studio.drawer = None;
                app.create.focus = CreateFocus::Steps;
            } else {
                app.back_to_manager();
            }
        }
        KeyCode::Char('v') if drawer != Some(DrawerTab::Tracker) => open_tab(app, DrawerTab::Tracker),
        KeyCode::Char('p') if drawer == Some(DrawerTab::Voice) => {
            crate::tui::create::open_track_menu(app, app.create.studio.voice_row.min(app.create.tracks_visible.saturating_sub(1)));
        }
        // In the Piano tab the 'g'/'t' piano keys play notes instead of
        // switching the grid / tying; Esc returns to grid commands.
        KeyCode::Char(c) if drawer == Some(DrawerTab::Piano) && (c == 'g' || c == 't') => {
            steps::piano_press(app, c);
        }
        KeyCode::Char('[') if drawer.is_some_and(|t| t != DrawerTab::Tracker) => open_tab(app, drawer.unwrap().prev()),
        KeyCode::Char(']') if drawer.is_some_and(|t| t != DrawerTab::Tracker) => open_tab(app, drawer.unwrap().next()),
        KeyCode::Char('[') | KeyCode::Char(']') if drawer.is_none() => open_tab(app, app.create.studio.last_tab),
        KeyCode::Enter if drawer.is_none() => open_tab(app, DrawerTab::Voice),
        KeyCode::Enter if drawer == Some(DrawerTab::Voice) => {
            app.create.step_track = app.create.studio.voice_row.min(app.create.tracks_visible.saturating_sub(1));
            steps::open_track_editor(app);
        }
        KeyCode::Up if drawer == Some(DrawerTab::Voice) => {
            app.create.studio.voice_row = app.create.studio.voice_row.saturating_sub(1);
        }
        KeyCode::Down if drawer == Some(DrawerTab::Voice) => {
            let max = app.create.tracks_visible.saturating_sub(1);
            app.create.studio.voice_row = (app.create.studio.voice_row + 1).min(max);
        }
        KeyCode::Char(c) if drawer == Some(DrawerTab::Voice) && steps::is_piano_key(c) && c.is_lowercase() => {
            app.status("notes are written on the grid (Esc) — Shift+key only auditions");
        }
        KeyCode::Char('t') | KeyCode::Char('m') | KeyCode::Char('z') | KeyCode::Char('x') | KeyCode::Char('g') | KeyCode::Backspace | KeyCode::Delete if drawer == Some(DrawerTab::Voice) => {
            app.status("notes are edited on the grid (Esc)");
        }
        _ => {
            sync_focus(app);
            crate::tui::create::handle_key(app, key);
        }
    }
}

// --- Mouse ---

fn toggle_mute(app: &mut App, track: usize) {
    app.create.steps_mute[track] = !app.create.steps_mute[track];
    app.status(if app.create.steps_mute[track] { format!("TR{} muted (preview only)", track + 1) } else { format!("TR{} unmuted", track + 1) });
}

fn paint_cell(app: &mut App, track: usize, step: usize, paint: bool) {
    let Some(mut pattern) = steps::steps_pattern(app) else { return };
    if paint {
        if pattern.tracks[track].steps[step] != Step::Empty {
            return;
        }
        let pitch = (12 * (app.create.steps_octave[track] as i16 + 1)).clamp(0, 127) as u8;
        let (lo, hi) = pattern.tracks[track].instrument.note_range();
        if pitch < lo || pitch > hi {
            app.status(format!("TR{} C is out of {} range (z/x octave)", track + 1, pattern.tracks[track].instrument.as_str()));
            return;
        }
        pattern.tracks[track].steps[step] = Step::Note(pitch);
    } else if pattern.tracks[track].steps[step] == Step::Empty {
        return;
    } else {
        pattern.tracks[track].steps[step] = Step::Empty;
    }
    steps::apply_pattern(app, &pattern);
}

fn transport_click(app: &mut App, action: TransportAction) {
    match action {
        TransportAction::PlayStop => send_key(app, CreateFocus::Steps, KeyCode::Char(' ')),
        TransportAction::Loop => send_key(app, CreateFocus::Transport, KeyCode::Char('l')),
        TransportAction::Tempo(dir) => {
            app.create.transport_field = 0;
            send_key(app, CreateFocus::Transport, if dir < 0 { KeyCode::Char('-') } else { KeyCode::Char('=') });
        }
        TransportAction::Grid => send_key(app, CreateFocus::Steps, KeyCode::Char('g')),
        TransportAction::Vol(dir) => {
            app.create.transport_field = 1;
            send_key(app, CreateFocus::Transport, if dir < 0 { KeyCode::Char('-') } else { KeyCode::Char('=') });
        }
        TransportAction::Save => crate::tui::create::handle_key(app, KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL)),
        TransportAction::Undo => crate::tui::create::handle_key(app, KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL)),
        TransportAction::Redo => crate::tui::create::handle_key(app, KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL)),
        TransportAction::Rename => send_key(app, CreateFocus::Steps, KeyCode::Char('n')),
    }
}

pub fn handle_mouse(app: &mut App, mouse: MouseEvent) {
    let term = app.term_area.get();
    if term.height == 0 {
        return;
    }
    let area = Rect { x: term.x, y: term.y, width: term.width, height: term.height.saturating_sub(FOOTER_H) };
    if !studio_active(area) || app.create.open.is_none() {
        app.create.studio.paint = None;
        app.create.studio.paint_anchor = None;
        return;
    }
    let col = mouse.column;
    let row = mouse.row;
    match mouse.kind {
        MouseEventKind::Up(MouseButton::Left) => {
            app.create.studio.paint = None;
            app.create.studio.paint_anchor = None;
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            let Some(paint) = app.create.studio.paint else { return };
            let layout = studio_layout(area, app.create.studio.drawer.is_some());
            let Some(geom) = grid_geom(layout.grid, app.create.tracks_visible) else { return };
            if let Some(GridHit::Cell { track, step }) = grid_hit(&geom, col, row) {
                if track >= app.create.tracks_visible.min(TRACK_COUNT) {
                    return;
                }
                app.create.step_track = track;
                app.create.step_pos = step;
                if let Some((at, asal)) = app.create.studio.paint_anchor.take()
                    && (at, asal) != (track, step)
                {
                    paint_cell(app, at, asal, paint);
                }
                paint_cell(app, track, step, paint);
            }
        }
        MouseEventKind::Down(MouseButton::Left) => mouse_down(app, area, col, row),
        _ => {}
    }
}

fn mouse_down(app: &mut App, area: Rect, col: u16, row: u16) {
    // Footer click toggles the drawer.
    if row >= area.y + area.height {
        match app.create.studio.drawer {
            None => open_tab(app, app.create.studio.last_tab),
            Some(_) => app.create.studio.drawer = None,
        }
        return;
    }
    let layout = studio_layout(area, app.create.studio.drawer.is_some());
    let open = app.create.open.clone();
    let open = open.as_ref();
    if row < layout.grid.y {
        if let Some(open) = open {
            let bar = transport_bar(app, open, layout.transport);
            if let Some(action) = transport_hit(&bar, col, row) {
                transport_click(app, action);
            }
        }
        return;
    }
    if let Some(drawer) = layout.drawer
        && row >= drawer.y
    {
        mouse_drawer(app, drawer, col, row);
        return;
    }
    let visible = app.create.tracks_visible.min(TRACK_COUNT);
    let Some(geom) = grid_geom(layout.grid, visible) else { return };
    match grid_hit(&geom, col, row) {
        Some(GridHit::Header { track, .. }) if track == visible && visible < TRACK_COUNT => {
            crate::tui::create::add_track(app);
        }
        Some(GridHit::Header { track, .. }) | Some(GridHit::Cell { track, .. }) if track >= visible => {}
        Some(GridHit::Header { track, mute }) => {
            if mute {
                toggle_mute(app, track);
            } else {
                app.create.step_track = track;
                crate::tui::create::open_track_menu(app, track);
            }
        }
        Some(GridHit::Cell { track, step }) => {
            app.create.step_track = track;
            app.create.step_pos = step;
            if app.create.studio.drawer.is_none() {
                // Clicking a note only selects it (so piano can retune it);
                // paint/erase happens on empty cells and on drag.
                let empty = steps::steps_pattern(app).is_some_and(|p| p.tracks[track].steps[step] == Step::Empty);
                app.create.studio.paint = Some(empty);
                if empty {
                    paint_cell(app, track, step, true);
                    app.create.studio.paint_anchor = None;
                } else {
                    app.create.studio.paint_anchor = Some((track, step));
                }
            }
        }
        None => {}
    }
}

fn mouse_drawer(app: &mut App, drawer: Rect, col: u16, row: u16) {
    let strip = drawer_strip(drawer);
    if let Some(tab) = drawer_tab_hit(&strip, col, row) {
        open_tab(app, tab);
        return;
    }
    let content = drawer_content(drawer);
    match app.create.studio.drawer {
        Some(DrawerTab::Piano) => {
            let geom = piano_geom(content);
            if let Some(dir) = piano_oct_hit(&geom, content, col, row) {
                send_key(app, CreateFocus::Steps, if dir < 0 { KeyCode::Char('z') } else { KeyCode::Char('x') });
            } else if let Some(key) = piano_key_hit(&geom, col, row) {
                app.create.focus = CreateFocus::Steps;
                steps::piano_press(app, key);
            }
        }
        Some(DrawerTab::Voice) => {
            let geom = voice_geom(content);
            if let Some(hit) = voice_hit(&geom, col, row) {
                if hit.row >= app.create.tracks_visible.min(TRACK_COUNT) {
                    return;
                }
                app.create.studio.voice_row = hit.row;
                app.create.step_track = hit.row;
                if hit.mute {
                    toggle_mute(app, hit.row);
                }
            }
        }
        Some(DrawerTab::Song) => {
            let fields = song_fields(content);
            match song_hit(&fields, content, col, row) {
                Some(SongAction::Select(i)) => app.create.transport_field = i,
                Some(SongAction::Adjust(i, dir)) => {
                    app.create.transport_field = i;
                    send_key(app, CreateFocus::Transport, if dir < 0 { KeyCode::Char('-') } else { KeyCode::Char('=') });
                }
                None => {}
            }
        }
        Some(DrawerTab::Tracker) => {
            if let Some(open) = app.create.open.clone() {
                tracker::handle_mouse(app, &open.body, content, col, row);
            }
        }
        _ => {}
    }
}
