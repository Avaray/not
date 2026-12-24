use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use not::engine::{LayeredVoice, VoiceParams};
use not::model::InstrumentId;
use not::model::pattern::{Step, TRACK_COUNT};
use not::tui::popup::Popup;
use not::tui::steps;
use not::tui::studio::*;
use not::tui::{App, View};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use std::sync::atomic::{AtomicU64, Ordering};

static ENV_ONCE: std::sync::Once = std::sync::Once::new();
static COUNTER: AtomicU64 = AtomicU64::new(0);

fn test_app(test: &str) -> App {
    ENV_ONCE.call_once(|| unsafe { std::env::set_var("NOT_TEST_NULL_AUDIO", "1") });
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("not-test-{}-{}-{id}", std::process::id(), test));
    let _ = std::fs::remove_dir_all(&dir);
    App::new(&dir).unwrap()
}

fn open_step_a(app: &mut App) {
    let body = app.factory.melodies.get("step-a").unwrap().clone();
    app.view = View::Create;
    app.open_melody("step-a".to_string(), body);
    app.term_area.set(Rect { x: 0, y: 0, width: 110, height: 33 });
}

fn open_new(app: &mut App, name: &str) {
    app.view = View::Create;
    app.new_melody(name);
    app.term_area.set(Rect { x: 0, y: 0, width: 110, height: 33 });
}

fn status(app: &App) -> String {
    app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default()
}

fn has_note(app: &App, track: usize) -> bool {
    steps::steps_pattern(app).unwrap().tracks[track].steps.iter().any(|s| matches!(s, Step::Note(_)))
}

fn track_notes(app: &App, track: usize) -> Vec<(usize, u8)> {
    steps::steps_pattern(app).unwrap().tracks[track]
        .steps
        .iter()
        .enumerate()
        .filter_map(|(s, step)| match step {
            Step::Note(n) => Some((s, *n)),
            _ => None,
        })
        .collect()
}

fn ctrl(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::CONTROL)
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::empty())
}

fn click(col: u16, row: u16) -> MouseEvent {
    MouseEvent { kind: MouseEventKind::Down(MouseButton::Left), column: col, row, modifiers: KeyModifiers::empty() }
}

#[test]
fn studio_needs_room() {
    // Sizes are the Create pane (full terminal minus the footer bar).
    assert!(studio_active(Rect { x: 0, y: 0, width: 100, height: 25 }));
    assert!(!studio_active(Rect { x: 0, y: 0, width: 99, height: 25 }));
    assert!(!studio_active(Rect { x: 0, y: 0, width: 100, height: 24 }));
}

#[test]
fn layout_splits_transport_grid_drawer() {
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let closed = studio_layout(area, false);
    assert_eq!(closed.transport.height, 3);
    assert_eq!(closed.grid.height, 27);
    assert!(closed.drawer.is_none());
    let open = studio_layout(area, true);
    let drawer = open.drawer.unwrap();
    assert_eq!(drawer.height, 11);
    assert_eq!(open.grid.height, 16);
    assert_eq!(drawer.y, 19);
}

#[test]
fn grid_hit_maps_header_cells_and_mute() {
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let geom = grid_geom(layout.grid, TRACK_COUNT).unwrap();
    let left = geom.inner.x + geom.pad_x;
    // Header of track 1 (second row pair).
    let y = geom.inner.y + 1 + 2;
    assert!(matches!(grid_hit(&geom, left + 2, y), Some(GridHit::Header { track: 1, mute: false })));
    assert!(matches!(grid_hit(&geom, left + 16, y), Some(GridHit::Header { track: 1, mute: true })));
    // First cell of track 0, last cell of track 3.
    assert!(matches!(grid_hit(&geom, left + 17, geom.inner.y + 1), Some(GridHit::Cell { track: 0, step: 0 })));
    let last_col = left + 17 + geom.cell_w * 16 - 1;
    assert!(matches!(grid_hit(&geom, last_col, geom.inner.y + 7), Some(GridHit::Cell { track: 3, step: 15 })));
    // Step-number header, side padding and right padding are dead zones.
    assert!(grid_hit(&geom, left + 20, geom.inner.y).is_none());
    assert!(grid_hit(&geom, left + 17 + geom.cell_w * 16, geom.inner.y + 1).is_none());
    if geom.pad_x > 0 {
        assert!(grid_hit(&geom, left - 1, geom.inner.y + 1).is_none());
    }
}

#[test]
fn transport_buttons_roundtrip() {
    let mut app = test_app("transport-hit");
    open_step_a(&mut app);
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let open = app.create.open.clone().unwrap();
    let bar = transport_bar(&app, &open, layout.transport);
    assert!(matches!(transport_hit(&bar, 3, bar.y), Some(TransportAction::PlayStop)));
    let grid_x = bar
        .items
        .iter()
        .find_map(|item| match item {
            BarItem::Button { x0, action: TransportAction::Grid, .. } => Some(*x0),
            _ => None,
        })
        .unwrap();
    assert!(matches!(transport_hit(&bar, grid_x + 1, bar.y), Some(TransportAction::Grid)));
    assert!(transport_hit(&bar, 3, bar.y + 1).is_none());
}

#[test]
fn drawer_tabs_and_piano_hit() {
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, true);
    let strip = drawer_strip(layout.drawer.unwrap());
    assert_eq!(drawer_tab_hit(&strip, strip.tabs[2].1 + 1, strip.y), Some(DrawerTab::Song));
    assert!(drawer_tab_hit(&strip, 3, strip.y + 1).is_none());
}

#[test]
fn piano_song_voice_hit() {
    let content = Rect { x: 1, y: 21, width: 108, height: 8 };
    let geom = piano_geom(content);
    assert_eq!(piano_key_hit(&geom, geom.start_x + 1, geom.white_y), Some('a'));
    assert_eq!(piano_key_hit(&geom, geom.start_x + 5 + 1, geom.white_y), Some('s'));
    // Black key 'w' sits over the a/s boundary.
    assert_eq!(piano_key_hit(&geom, geom.start_x + 4, geom.black_y), Some('w'));
    assert_eq!(piano_oct_hit(&geom, content, geom.oct_dec.0 + 1, content.y), Some(-1));
    assert_eq!(piano_oct_hit(&geom, content, geom.oct_inc.0 + 1, content.y), Some(1));
    let fields = song_fields(content);
    assert_eq!(song_hit(&fields, content, fields[1].x0 + 3, content.y + 1), Some(SongAction::Adjust(1, -1)));
    assert_eq!(song_hit(&fields, content, fields[1].x1 - 3, content.y + 1), Some(SongAction::Adjust(1, 1)));
    assert_eq!(song_hit(&fields, content, fields[2].x0 + 10, content.y + 1), Some(SongAction::Select(2)));
    let voice = voice_geom(content);
    let hit = voice_hit(&voice, voice.mute_x0 + 1, voice.first_y + 2).unwrap();
    assert_eq!((hit.row, hit.mute), (2, true));
    let hit = voice_hit(&voice, voice.mute_x0 - 10, voice.first_y).unwrap();
    assert_eq!((hit.row, hit.mute), (0, false));
    let hit = voice_hit(&voice, voice.mute_x0 - 10, voice.first_y + 4).unwrap();
    assert_eq!((hit.row, hit.mute), (4, false));
    assert!(voice_hit(&voice, voice.mute_x0, voice.first_y + 6).is_none());
}

#[test]
fn tab_cycles_drawer_tabs_and_esc_closes() {
    let mut app = test_app("drawer-keys");
    open_step_a(&mut app);
    assert_eq!(app.create.studio.drawer, None);
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Piano));
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Voice));
    handle_key(&mut app, key(KeyCode::Char(']')));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Song));
    handle_key(&mut app, key(KeyCode::Char('[')));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Voice));
    handle_key(&mut app, key(KeyCode::Esc));
    assert_eq!(app.create.studio.drawer, None);
    handle_key(&mut app, key(KeyCode::Char('v')));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Tracker));
    // 'v' inside the Tracker tab keeps its classic multi-select meaning.
    handle_key(&mut app, key(KeyCode::Char('v')));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Tracker));
    assert_eq!(app.create.track_multi.len(), 1);
}

#[test]
fn esc_closes_drawer_then_leaves_to_manager() {
    let mut app = test_app("esc-leaves");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Piano));
    handle_key(&mut app, key(KeyCode::Esc));
    assert_eq!(app.create.studio.drawer, None);
    assert_eq!(app.view, View::Create);
    handle_key(&mut app, key(KeyCode::Esc));
    assert_eq!(app.view, View::Manager);
}

#[test]
fn classic_esc_leaves_to_manager() {
    let mut app = test_app("classic-esc");
    open_step_a(&mut app);
    app.handle_key(key(KeyCode::Esc));
    assert_eq!(app.view, View::Manager);
}

#[test]
fn undo_redo_roundtrips_a_written_note() {
    let mut app = test_app("undo-note");
    open_step_a(&mut app);
    app.create.step_track = 0;
    app.create.step_pos = 10;
    let before = steps::steps_pattern(&app).unwrap();
    handle_key(&mut app, key(KeyCode::Char('d')));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Note(_)));
    handle_key(&mut app, KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
    assert_eq!(steps::steps_pattern(&app).unwrap(), before);
    handle_key(&mut app, KeyEvent::new(KeyCode::Char('y'), KeyModifiers::CONTROL));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Note(_)));
}

#[test]
fn enter_opens_voice_tab_then_editor() {
    let mut app = test_app("enter-voice");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Voice));
    handle_key(&mut app, key(KeyCode::Down));
    assert_eq!(app.create.studio.voice_row, 1);
    handle_key(&mut app, key(KeyCode::Enter));
    assert!(app.create.editor.is_some());
    assert_eq!(app.create.step_track, 1);
}

#[test]
fn piano_tab_writes_notes_like_grid() {
    let mut app = test_app("piano-write");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Piano));
    app.create.step_track = 0;
    app.create.step_pos = 5;
    handle_key(&mut app, key(KeyCode::Char('d')));
    let pattern = steps::steps_pattern(&app).unwrap();
    assert!(matches!(pattern.tracks[0].steps[5], Step::Note(_)));
}

#[test]
fn piano_tab_plays_g_and_t_as_notes() {
    let mut app = test_app("piano-gt");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Piano));
    let res = app.create.steps_res;
    app.create.step_track = 0;
    app.create.step_pos = 10;
    handle_key(&mut app, key(KeyCode::Char('g')));
    let pattern = steps::steps_pattern(&app).unwrap();
    assert!(matches!(pattern.tracks[0].steps[10], Step::Note(_)));
    assert_eq!(app.create.steps_res, res, "grid must not cycle in piano tab");
    assert_eq!(pattern.tracks[0].steps[11], Step::Empty, "t must not tie in piano tab");
    handle_key(&mut app, key(KeyCode::Char('t')));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[11], Step::Note(_)));
}

#[test]
fn mouse_piano_plays_g_as_note() {
    let mut app = test_app("mouse-piano-g");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Tab));
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, true);
    let drawer = layout.drawer.unwrap();
    let content = Rect { x: drawer.x + 1, y: drawer.y + 2, width: drawer.width - 2, height: drawer.height - 3 };
    let geom = piano_geom(content);
    // White key 'g' is index 4; empty step 10 on track 0.
    app.create.step_track = 0;
    app.create.step_pos = 10;
    let res = app.create.steps_res;
    handle_mouse(&mut app, click(geom.start_x + 4 * 5 + 1, geom.white_y));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Note(_)));
    assert_eq!(app.create.steps_res, res);
}

#[test]
fn voice_tab_blocks_grid_edits() {
    let mut app = test_app("voice-guard");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Enter));
    let before = steps::steps_pattern(&app).unwrap();
    handle_key(&mut app, key(KeyCode::Char('a')));
    handle_key(&mut app, key(KeyCode::Char('g')));
    assert_eq!(steps::steps_pattern(&app).unwrap(), before);
    assert!(app.status_msg.is_some());
}

#[test]
fn cell_click_paints_and_header_mutes() {
    let mut app = test_app("mouse-cells");
    open_step_a(&mut app);
    app.create.tracks_visible = TRACK_COUNT;
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let geom = grid_geom(layout.grid, app.create.tracks_visible).unwrap();
    // step-a has notes at 0..2 on track 0; step 10 is empty.
    let col = geom.inner.x + geom.pad_x + 17 + geom.cell_w * 10 + 1;
    let row = geom.inner.y + 1;
    handle_mouse(&mut app, click(col, row));
    assert_eq!((app.create.step_track, app.create.step_pos), (0, 10));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Note(_)));
    // Clicking the note selects it without erasing.
    handle_mouse(&mut app, click(col, row));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Note(_)));
    // Header mute zone toggles mute.
    handle_mouse(&mut app, click(geom.inner.x + geom.pad_x + 16, geom.inner.y + 1));
    assert!(app.create.steps_mute[0]);
    // Header body selects the track.
    handle_mouse(&mut app, click(geom.inner.x + geom.pad_x + 4, geom.inner.y + 5));
    assert_eq!(app.create.step_track, 2);
}

#[test]
fn drag_erases_notes() {
    let mut app = test_app("mouse-drag");
    open_step_a(&mut app);
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let geom = grid_geom(layout.grid, app.create.tracks_visible).unwrap();
    let col = geom.inner.x + geom.pad_x + 17 + 1;
    let row = geom.inner.y + 1;
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[0], Step::Note(_)));
    handle_mouse(&mut app, click(col, row));
    let drag = MouseEvent { kind: MouseEventKind::Drag(MouseButton::Left), column: col + geom.cell_w, row, modifiers: KeyModifiers::empty() };
    handle_mouse(&mut app, drag);
    let pattern = steps::steps_pattern(&app).unwrap();
    assert_eq!(pattern.tracks[0].steps[0], Step::Empty);
    assert_eq!(pattern.tracks[0].steps[1], Step::Empty);
}

#[test]
fn transport_click_plays_and_footer_toggles_drawer() {
    let mut app = test_app("mouse-transport");
    open_step_a(&mut app);
    handle_mouse(&mut app, click(3, 1));
    assert!(app.create.preview_on);
    handle_mouse(&mut app, click(3, 1));
    assert!(!app.create.preview_on);
    assert_eq!(app.create.studio.drawer, None);
    handle_mouse(&mut app, click(50, 30));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Piano));
    handle_mouse(&mut app, click(50, 30));
    assert_eq!(app.create.studio.drawer, None);
}

#[test]
fn song_click_adjusts_tempo() {
    let mut app = test_app("mouse-song");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Tab));
    handle_key(&mut app, key(KeyCode::Tab));
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Song));
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, true);
    let drawer = layout.drawer.unwrap();
    let content = Rect { x: drawer.x + 1, y: drawer.y + 2, width: drawer.width - 2, height: drawer.height - 3 };
    let fields = song_fields(content);
    let before = app.create.open.clone().unwrap().body.tempo;
    handle_mouse(&mut app, click(fields[0].x0 + 3, content.y + 1));
    assert_eq!(app.create.open.clone().unwrap().body.tempo, before - 5);
}

#[test]
fn name_click_opens_rename_dialog() {
    let mut app = test_app("name-click");
    open_step_a(&mut app);
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let open = app.create.open.clone().unwrap();
    let bar = transport_bar(&app, &open, layout.transport);
    let name_x = bar
        .items
        .iter()
        .find_map(|item| match item {
            BarItem::Label { x0, text, .. } if text.starts_with("step-a") => Some(*x0),
            _ => None,
        })
        .unwrap();
    assert!(matches!(transport_hit(&bar, name_x + 1, bar.y), Some(TransportAction::Rename)));
    handle_mouse(&mut app, click(name_x + 1, bar.y));
    assert!(app.create.popup.is_some());
}

#[test]
fn undo_redo_buttons_work() {
    let mut app = test_app("undo-buttons");
    open_step_a(&mut app);
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let open = app.create.open.clone().unwrap();
    let bar = transport_bar(&app, &open, layout.transport);
    let find = |action| {
        bar.items.iter().find_map(|item| match item {
            BarItem::Button { x0, action: a, .. } if *a == action => Some(*x0),
            _ => None,
        })
    };
    let undo_x = find(TransportAction::Undo).unwrap();
    handle_mouse(&mut app, click(undo_x + 1, bar.y));
    assert!(app.status_msg.as_ref().is_some_and(|(m, _)| m.contains("nothing to undo")));
    app.create.step_track = 0;
    app.create.step_pos = 10;
    handle_key(&mut app, key(KeyCode::Char('d')));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Note(_)));
    // The save button appears once dirty, so recompute positions.
    let open = app.create.open.clone().unwrap();
    let bar = transport_bar(&app, &open, layout.transport);
    let find = |action| {
        bar.items.iter().find_map(|item| match item {
            BarItem::Button { x0, action: a, .. } if *a == action => Some(*x0),
            _ => None,
        })
    };
    let (undo_x, redo_x) = (find(TransportAction::Undo).unwrap(), find(TransportAction::Redo).unwrap());
    handle_mouse(&mut app, click(undo_x + 1, bar.y));
    assert_eq!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Empty);
    handle_mouse(&mut app, click(redo_x + 1, bar.y));
    assert!(matches!(steps::steps_pattern(&app).unwrap().tracks[0].steps[10], Step::Note(_)));
}

#[test]
fn clear_key_empties_and_undo_restores() {
    let mut app = test_app("clear-key");
    open_step_a(&mut app);
    assert!(!app.create.open.clone().unwrap().body.events.is_empty());
    handle_key(&mut app, key(KeyCode::Char('c')));
    assert!(app.create.open.clone().unwrap().body.events.is_empty());
    assert!(app.create.open.clone().unwrap().dirty);
    handle_key(&mut app, KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
    assert!(!app.create.open.clone().unwrap().body.events.is_empty());
}

#[test]
fn duplicate_onto_existing_name_is_blocked() {
    let mut app = test_app("dup-block");
    open_step_a(&mut app);
    app.duplicate_open("copycat");
    assert_eq!(app.create.open.clone().unwrap().name, "copycat");
    app.duplicate_open("copycat");
    assert!(app.status_msg.as_ref().is_some_and(|(m, _)| m.contains("already exists")));
    app.duplicate_melody("step-a", "copycat");
    assert!(app.status_msg.as_ref().is_some_and(|(m, _)| m.contains("already exists")));
}

#[test]
fn track_menu_renames_recolors_mutes_and_clears() {
    let mut app = test_app("track-menu");
    open_step_a(&mut app);
    // Name track 0 via p -> Name -> type -> Enter.
    handle_key(&mut app, key(KeyCode::Char('p')));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Enter));
    for c in ['b', 'a', 's', 's'] {
        handle_key(&mut app, key(KeyCode::Char(c)));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.create.open.clone().unwrap().body.track_meta[0].label.as_deref(), Some("bass"));
    // Color track 0 red via p -> Color -> right -> Enter.
    handle_key(&mut app, key(KeyCode::Char('p')));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Right));
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.create.open.clone().unwrap().body.track_meta[0].color, Some(0));
    // Mute toggle via menu index 6.
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..6 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    assert!(app.create.steps_mute[0]);
    // Undo restores the pre-menu label.
    handle_key(&mut app, KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
    handle_key(&mut app, KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
    assert_eq!(app.create.open.clone().unwrap().body.track_meta[0].label, None);
    // Clear track notes via menu index 7 (other rows keep their slots).
    assert!(!app.create.open.clone().unwrap().body.events.is_empty());
    let total_before: usize = steps::steps_pattern(&app).unwrap().tracks.iter().map(|t| t.steps.iter().filter(|s| matches!(s, Step::Note(_))).count()).sum();
    let track_before = steps::steps_pattern(&app).unwrap().tracks[0].steps.iter().filter(|s| matches!(s, Step::Note(_))).count();
    assert!(track_before > 0);
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..7 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    let total_after: usize = steps::steps_pattern(&app).unwrap().tracks.iter().map(|t| t.steps.iter().filter(|s| matches!(s, Step::Note(_))).count()).sum();
    assert_eq!(total_after, total_before - track_before);
}

#[test]
fn palette_click_picks_color() {
    let mut app = test_app("palette-click");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Char('p')));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Enter));
    // Palette popup is centered in the 110x30 view: x=29, y=10; grid at +2/+2.
    app.handle_mouse(click(29 + 2 + 2 * 4 + 1, 10 + 2));
    assert_eq!(app.create.open.clone().unwrap().body.track_meta[0].color, Some(1));
    assert!(app.create.popup.is_none());
}

#[test]
fn header_click_opens_track_menu() {
    let mut app = test_app("header-menu");
    open_step_a(&mut app);
    app.create.tracks_visible = TRACK_COUNT;
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let geom = grid_geom(layout.grid, app.create.tracks_visible).unwrap();
    handle_mouse(&mut app, click(geom.inner.x + geom.pad_x + 4, geom.inner.y + 5));
    assert_eq!(app.create.step_track, 2);
    assert!(app.create.popup.is_some());
}

#[test]
fn manager_and_library_tabs_click() {
    let mut app = test_app("tab-clicks");
    open_step_a(&mut app);
    app.view = View::Manager;
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let strip = not::tui::manager::tab_strip(area);
    assert_eq!(strip.len(), 2);
    app.handle_mouse(click(strip[1].1 + 1, 1));
    assert_eq!(app.manager.tab, not::tui::manager::ManagerTab::Melodies);
    app.view = View::Library;
    let strip = not::tui::library::tab_strip(area);
    app.handle_mouse(click(strip[1].1 + 1, 1));
    assert_eq!(app.library.section, not::tui::library::LibrarySection::Sounds);
}

#[test]
fn palette_hover_never_picks() {
    let mut app = test_app("palette-hover");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Char('p')));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Enter));
    let hover = MouseEvent { kind: MouseEventKind::Moved, column: 40, row: 12, modifiers: KeyModifiers::empty() };
    app.handle_mouse(hover);
    assert!(matches!(app.create.popup, Some(Popup::Palette(_))));
    assert_eq!(app.create.open.clone().unwrap().body.track_meta[0].color, None);
    let drag = MouseEvent { kind: MouseEventKind::Drag(MouseButton::Left), column: 40, row: 12, modifiers: KeyModifiers::empty() };
    app.handle_mouse(drag);
    assert!(matches!(app.create.popup, Some(Popup::Palette(_))));
}

#[test]
fn list_popup_click_picks_item() {
    let mut app = test_app("list-click");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Char('p')));
    // Track menu: 10 items, height 12, centered in 110x30 -> x=29, y=9.
    app.handle_mouse(click(35, 12));
    assert!(matches!(app.create.popup, Some(Popup::Text(_))));
}

#[test]
fn manager_table_row_click_selects() {
    let mut app = test_app("manager-click");
    open_step_a(&mut app);
    app.view = View::Manager;
    app.config.commands.insert("a-cmd".to_string(), not::model::Command { melody: "step-a".to_string(), repeat: None, volume: None });
    app.config.commands.insert("b-cmd".to_string(), not::model::Command { melody: "step-a".to_string(), repeat: None, volume: None });
    app.refresh_manager();
    app.handle_mouse(click(10, 6));
    assert_eq!(app.manager.cmd_selected, 1);
}

#[test]
fn library_row_click_selects() {
    let mut app = test_app("library-click");
    open_step_a(&mut app);
    app.view = View::Library;
    app.handle_mouse(click(10, 5));
    assert_eq!(app.library.selected[0], 1);
}

#[test]
fn tracker_row_click_selects_event() {
    let mut app = test_app("tracker-click");
    open_step_a(&mut app);
    handle_key(&mut app, key(KeyCode::Char('v')));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Tracker));
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let drawer = studio_layout(area, true).drawer.unwrap();
    let content = Rect { x: drawer.x + 1, y: drawer.y + 2, width: drawer.width - 2, height: drawer.height - 3 };
    let inner_y = content.y + 1;
    app.handle_mouse(click(10, inner_y + 1 + 1));
    assert_eq!(app.create.track_selected, 1);
}

#[test]
fn settings_row_click_selects() {
    let mut app = test_app("settings-click");
    open_step_a(&mut app);
    app.settings_open = true;
    // Settings popup: centered 46x9 in 110x33 -> x=32, y=12; list starts y=13.
    app.handle_mouse(click(40, 14));
    assert_eq!(app.settings.selected, 1);
}

#[test]
fn grid_title_shows_beats_in_view() {
    let mut app = test_app("beats-title");
    open_step_a(&mut app);
    let backend = TestBackend::new(110, 33);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("beats"), "grid title must show beats in view");
}

#[test]
fn studio_renders_big_and_falls_back_small() {
    let mut app = test_app("studio-render");
    open_step_a(&mut app);
    let backend = TestBackend::new(110, 31);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("Transport"), "studio transport missing");
    assert!(text.contains("TR1"), "studio grid missing");
    assert!(!text.contains("off-grid timing"), "step-a must be grid-fitting");

    let backend = TestBackend::new(90, 26);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buf = terminal.backend().buffer();
    let mut small = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            small.push_str(buf[(x, y)].symbol());
        }
        small.push('\n');
    }
    assert!(!small.contains("Transport"), "small terminal must use classic view");
}

#[test]
fn open_fits_visible_tracks_to_used() {
    let mut app = test_app("fit-open");
    open_step_a(&mut app);
    let pattern = steps::steps_pattern(&app).unwrap();
    let used = pattern.tracks.iter().filter(|t| t.steps.iter().any(|s| matches!(s, Step::Note(_)))).count().max(1);
    assert_eq!(app.create.tracks_visible, used);
    assert!(app.create.step_track < app.create.tracks_visible);
}

#[test]
fn new_melody_starts_with_four_tracks() {
    let mut app = test_app("fit-new");
    open_new(&mut app, "four");
    assert_eq!(app.create.tracks_visible, 4);
}

#[test]
fn add_and_remove_track_via_menu() {
    let mut app = test_app("add-remove");
    open_new(&mut app, "tracks");
    // New melodies start with 4; grow to the max.
    assert_eq!(app.create.tracks_visible, 4);
    while app.create.tracks_visible < TRACK_COUNT {
        handle_key(&mut app, key(KeyCode::Char('p')));
        for _ in 0..8 {
            handle_key(&mut app, key(KeyCode::Down));
        }
        handle_key(&mut app, key(KeyCode::Enter));
    }
    assert_eq!(app.create.tracks_visible, TRACK_COUNT);
    // Adding past the max is refused.
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..8 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.create.tracks_visible, TRACK_COUNT);
    assert!(status(&app).contains("max"), "unexpected status: {}", status(&app));
    // Removing an empty last track works.
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..9 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.create.tracks_visible, TRACK_COUNT - 1);
}

#[test]
fn remove_asks_before_dropping_note_track() {
    let mut app = test_app("remove-confirm");
    open_new(&mut app, "confirm");
    // Shrink to one track, then the last track cannot go.
    while app.create.tracks_visible > 1 {
        handle_key(&mut app, key(KeyCode::Char('p')));
        for _ in 0..9 {
            handle_key(&mut app, key(KeyCode::Down));
        }
        handle_key(&mut app, key(KeyCode::Enter));
    }
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..9 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.create.tracks_visible, 1);
    assert!(status(&app).contains("at least 1"), "unexpected status: {}", status(&app));
    // A note on TR1 (decompile packs from TR1), then a new voice plus a note on TR2.
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..8 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Esc));
    handle_key(&mut app, key(KeyCode::Esc));
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    assert!(has_note(&app, 1));
    // Remove opens a confirm dialog; 'n' keeps the track.
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..9 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    match &app.create.popup {
        Some(Popup::Confirm(confirm)) => assert!(confirm.message.contains("TR2 with its 1 note"), "unexpected dialog: {}", confirm.message),
        other => panic!("expected a remove confirm, got {other:?}"),
    }
    handle_key(&mut app, key(KeyCode::Char('n')));
    assert!(app.create.popup.is_none());
    assert_eq!(app.create.tracks_visible, 2);
    assert!(has_note(&app, 1));
    // 'y' removes the track with its notes; undo restores both.
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..9 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Char('y')));
    assert_eq!(app.create.tracks_visible, 1);
    assert!(has_note(&app, 0));
    handle_key(&mut app, KeyEvent::new(KeyCode::Char('z'), KeyModifiers::CONTROL));
    assert!(has_note(&app, 1));
    assert_eq!(app.create.tracks_visible, 2);
}

#[test]
fn add_row_click_adds_track() {
    let mut app = test_app("add-row");
    open_new(&mut app, "addrow");
    let area = Rect { x: 0, y: 0, width: 110, height: 30 };
    let layout = studio_layout(area, false);
    let geom = grid_geom(layout.grid, app.create.tracks_visible).unwrap();
    // Clicking the add row under the last track adds one, up to the max.
    for visible in app.create.tracks_visible..TRACK_COUNT {
        assert_eq!(app.create.tracks_visible, visible);
        let col = geom.inner.x + geom.pad_x + 2;
        let row = geom.inner.y + 1 + visible as u16 * 2;
        handle_mouse(&mut app, click(col, row));
        assert_eq!(app.create.tracks_visible, visible + 1);
    }
    // At the max the add row is gone: the click lands nowhere.
    let col = geom.inner.x + geom.pad_x + 2;
    let row = geom.inner.y + 1 + TRACK_COUNT as u16 * 2;
    handle_mouse(&mut app, click(col, row));
    assert_eq!(app.create.tracks_visible, TRACK_COUNT);
    // All six tracks render with no add row and no overflow message.
    let backend = TestBackend::new(110, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("TR6"), "sixth track missing:\n{text}");
    assert!(!text.contains("add track"), "add row must hide at max:\n{text}");
    assert!(!text.contains("too narrow"), "grid must fit 6 tracks:\n{text}");
}

#[test]
fn same_voice_overlap_refused_with_guidance() {
    let mut app = test_app("clash");
    open_new(&mut app, "clash");
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    assert!(has_note(&app, 0));
    assert!(steps::steps_pattern(&app).is_some(), "one note must never strand the grid");
    // Second track with the same default voice: the write is refused.
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..8 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Down));
    assert_eq!(app.create.step_track, 1);
    handle_key(&mut app, key(KeyCode::Left));
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    assert!(!has_note(&app, 1), "clashing write must be refused");
    assert!(status(&app).contains("share one voice"), "unexpected status: {}", status(&app));
    assert!(steps::steps_pattern(&app).is_some(), "refused write must not strand the grid");
    // Picking a distinct voice unblocks the track.
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Esc));
    handle_key(&mut app, key(KeyCode::Esc));
    assert!(app.create.pending_voice[1].is_some(), "empty-track voice must park as pending");
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    assert!(has_note(&app, 1));
    let pattern = steps::steps_pattern(&app).unwrap();
    assert_ne!(pattern.tracks[0].instrument, pattern.tracks[1].instrument);
}

#[test]
fn pending_voice_sticks_to_empty_track() {
    let mut app = test_app("pending");
    open_new(&mut app, "pending");
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Esc));
    handle_key(&mut app, key(KeyCode::Esc));
    assert!(app.create.open.as_ref().unwrap().body.events.is_empty());
    let pending = app.create.pending_voice[0].clone().expect("voice must park as pending");
    assert_eq!(pending.instrument.as_str(), "bell");
    // Reopening the editor shows the parked voice.
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(app.create.editor.as_ref().unwrap().instrument.as_str(), "bell");
    handle_key(&mut app, key(KeyCode::Esc));
    handle_key(&mut app, key(KeyCode::Esc));
    // The first note takes the parked voice.
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    let pattern = steps::steps_pattern(&app).unwrap();
    assert_eq!(pattern.tracks[0].instrument.as_str(), "bell");
    assert!(app.create.pending_voice[0].is_none());
}

#[test]
fn custom_voice_applies_outside_fallback_range() {
    use not::model::{InstrumentId, Pad};
    use not::tui::voice::VoiceEditor;
    let mut app = test_app("custom-range");
    open_new(&mut app, "r");
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    assert!(has_note(&app, 0));
    // zelda-bomb falls back to kick (24-55); the track note must sit outside it.
    let note = steps::steps_pattern(&app).unwrap().tracks[0].steps.iter().find_map(|s| match s {
        Step::Note(n) => Some(*n),
        _ => None,
    });
    assert_eq!(note, Some(60));
    let sound = app.factory.sounds.get("zelda-bomb").unwrap().clone();
    let pad = Pad { instrument: sound.instrument, note: sound.note, tweaks: sound.tweaks, voice: sound.voice, sound: None };
    let editor = VoiceEditor::open(0, &pad);
    // Cursor follows the loaded instrument instead of sitting on row 0.
    let kick_row = InstrumentId::ALL.iter().position(|id| *id == sound.instrument).unwrap();
    assert_eq!(editor.row, kick_row);
    assert!(steps::apply_track_voice(&mut app, 0, &editor), "setup must apply: {}", status(&app));
    let pattern = steps::steps_pattern(&app).unwrap();
    assert!(pattern.tracks[0].voice.is_some(), "custom voice must stick to the track");
}

#[test]
fn factory_sound_names_list_sorted() {
    let app = test_app("sorted-sounds");
    let (names, factory) = app.all_sound_names();
    let factory_names: Vec<&String> = names.iter().zip(factory.iter()).filter(|(_, f)| **f).map(|(n, _)| n).collect();
    assert!(factory_names.len() > 100);
    let mut sorted = factory_names.clone();
    sorted.sort();
    assert_eq!(factory_names, sorted);
}

fn write_note(app: &mut App) {
    handle_key(&mut *app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
}

fn menu_pick_sound(app: &mut App, name: &str) {
    let (options, _) = app.all_sound_names();
    let idx = options.iter().position(|n| n == name).unwrap_or_else(|| panic!("factory sound '{name}' must exist"));
    handle_key(&mut *app, key(KeyCode::Char('p')));
    handle_key(&mut *app, key(KeyCode::Down)); // Sound sits at index 1.
    handle_key(&mut *app, key(KeyCode::Enter));
    for _ in 0..idx {
        handle_key(&mut *app, key(KeyCode::Down));
    }
    handle_key(&mut *app, key(KeyCode::Enter));
}

#[test]
fn track_menu_sound_loads_directly() {
    let mut app = test_app("menu-sound");
    open_new(&mut app, "menusound");
    write_note(&mut app);
    assert!(has_note(&app, 0));
    menu_pick_sound(&mut app, "zelda-bomb");
    assert!(app.create.popup.is_none(), "pick must close the list");
    assert!(app.create.editor.is_none(), "menu pick must not open the editor");
    let track = &steps::steps_pattern(&app).unwrap().tracks[0];
    assert_eq!(track.sound.as_deref(), Some("zelda-bomb"));
    assert!(track.voice.is_some(), "custom voice must ride along");
    assert!(status(&app).contains("zelda-bomb"), "unexpected status: {}", status(&app));
    // The menu now shows the loaded name.
    handle_key(&mut app, key(KeyCode::Char('p')));
    match &app.create.popup {
        Some(Popup::List(list)) => assert!(list.items[1].contains("zelda-bomb"), "Sound row must show the name: {:?}", list.items),
        other => panic!("expected track menu, got {other:?}"),
    }
}

#[test]
fn track_menu_sound_click_picks_into_empty_track() {
    let mut app = test_app("menu-sound-click");
    open_new(&mut app, "menusoundclick");
    handle_key(&mut app, key(KeyCode::Char('p')));
    // Menu: 10 items, h=12, centered in 110x30 -> x=29, y=9; Sound is row 11.
    app.handle_mouse(click(35, 11));
    let first = app.all_sound_names().0.into_iter().next().unwrap();
    // Sound list: 200+ items, h=20, centered -> y=5; first row shows item 0.
    app.handle_mouse(click(35, 6));
    assert!(app.create.popup.is_none());
    assert!(app.create.editor.is_none());
    // Empty track parks the pick; the first note takes it with the name.
    let pending = app.create.pending_voice[0].clone().expect("pick must park on an empty track");
    assert_eq!(pending.sound.as_deref(), Some(first.as_str()));
    write_note(&mut app);
    let track = &steps::steps_pattern(&app).unwrap().tracks[0];
    assert_eq!(track.sound.as_deref(), Some(first.as_str()));
}

#[test]
fn voice_tab_shows_loaded_sound_name() {
    let mut app = test_app("voice-name");
    open_new(&mut app, "voicename");
    write_note(&mut app);
    menu_pick_sound(&mut app, "zelda-bomb");
    handle_key(&mut app, key(KeyCode::Tab));
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Voice));
    let backend = TestBackend::new(110, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("zelda-bomb"), "voice column must show the sound name:\n{text}");
}

fn goto_library_sounds(app: &mut App) {
    app.view = View::Library;
    app.handle_key(key(KeyCode::Tab));
}

fn select_library_sound(app: &mut App, name: &str) {
    let names: Vec<String> = app.factory.sounds.keys().cloned().collect();
    let idx = names.iter().position(|n| n == name).unwrap_or_else(|| panic!("factory sound '{name}' must exist"));
    for _ in 0..idx {
        app.handle_key(key(KeyCode::Down));
    }
}

#[test]
fn library_t_sends_directly_with_one_track() {
    let mut app = test_app("lib-send-direct");
    open_new(&mut app, "libsenddirect");
    // Shrink to a single visible track: empty tracks remove at once.
    for _ in 0..3 {
        handle_key(&mut app, key(KeyCode::Char('p')));
        for _ in 0..9 {
            handle_key(&mut app, key(KeyCode::Down));
        }
        handle_key(&mut app, key(KeyCode::Enter));
    }
    assert_eq!(app.create.tracks_visible, 1);
    write_note(&mut app);
    goto_library_sounds(&mut app);
    select_library_sound(&mut app, "zelda-bomb");
    app.handle_key(key(KeyCode::Char('t')));
    assert!(app.library.popup.is_none(), "one track loads at once");
    let track = &steps::steps_pattern(&app).unwrap().tracks[0];
    assert_eq!(track.sound.as_deref(), Some("zelda-bomb"));
    assert!(status(&app).contains("TR1"), "unexpected status: {}", status(&app));
}

#[test]
fn library_t_asks_which_track() {
    let mut app = test_app("lib-send-pick");
    open_new(&mut app, "libsendpick");
    write_note(&mut app);
    goto_library_sounds(&mut app);
    select_library_sound(&mut app, "zelda-bomb");
    app.handle_key(key(KeyCode::Char('t')));
    match &app.library.popup {
        Some(Popup::List(list)) => {
            assert_eq!(list.items.len(), 4);
            assert!(list.items[0].contains("TR1") && list.items[0].contains("1 note"), "got: {:?}", list.items[0]);
            assert!(list.items[1].contains("TR2") && list.items[1].contains("empty"), "got: {:?}", list.items[1]);
        }
        other => panic!("expected track picker, got {other:?}"),
    }
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Enter));
    assert!(app.library.popup.is_none());
    let pending = app.create.pending_voice[1].clone().expect("empty track must park the pick");
    assert_eq!(pending.sound.as_deref(), Some("zelda-bomb"));
    assert!(status(&app).contains("TR2"), "unexpected status: {}", status(&app));
}

#[test]
fn library_t_needs_sounds_tab_and_open_melody() {
    let mut app = test_app("lib-send-guards");
    open_new(&mut app, "libsendguards");
    app.view = View::Library;
    app.handle_key(key(KeyCode::Char('t')));
    assert!(app.library.popup.is_none());
    assert!(status(&app).contains("Sounds tab"), "unexpected status: {}", status(&app));
    let mut bare = test_app("lib-send-bare");
    bare.view = View::Library;
    bare.handle_key(key(KeyCode::Tab));
    bare.handle_key(key(KeyCode::Char('t')));
    assert!(bare.library.popup.is_none());
    assert!(status(&bare).contains("open a melody"), "unexpected status: {}", status(&bare));
}

#[test]
fn pending_pick_shows_in_voice_tab_and_menu() {
    let mut app = test_app("pending-shows");
    open_new(&mut app, "pendingshows");
    menu_pick_sound(&mut app, "zelda-bomb");
    assert!(app.create.pending_voice[0].is_some(), "empty track must park the pick");
    handle_key(&mut app, key(KeyCode::Tab));
    handle_key(&mut app, key(KeyCode::Tab));
    assert_eq!(app.create.studio.drawer, Some(DrawerTab::Voice));
    let backend = TestBackend::new(110, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buf = terminal.backend().buffer();
    let mut text = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            text.push_str(buf[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("zelda-bomb"), "voice column must show the parked pick:\n{text}");
    handle_key(&mut app, key(KeyCode::Char('p')));
    match &app.create.popup {
        Some(Popup::List(list)) => assert!(list.items[1].contains("zelda-bomb"), "Sound row must show the parked pick: {:?}", list.items),
        other => panic!("expected track menu, got {other:?}"),
    }
}

fn wheel(up: bool) -> MouseEvent {
    MouseEvent { kind: if up { MouseEventKind::ScrollUp } else { MouseEventKind::ScrollDown }, column: 10, row: 10, modifiers: KeyModifiers::empty() }
}

#[test]
fn library_wheel_scrolls_selection() {
    let mut app = test_app("lib-wheel");
    open_step_a(&mut app);
    app.view = View::Library;
    assert_eq!(app.library.selected[0], 0);
    app.handle_mouse(wheel(false));
    assert_eq!(app.library.selected[0], 3);
    app.handle_mouse(wheel(false));
    assert_eq!(app.library.selected[0], 6);
    app.handle_mouse(wheel(true));
    assert_eq!(app.library.selected[0], 3);
}

#[test]
fn manager_wheel_scrolls_selection() {
    let mut app = test_app("mgr-wheel");
    open_step_a(&mut app);
    app.view = View::Manager;
    for i in 0..10 {
        app.config.commands.insert(format!("cmd-{i}"), not::model::Command { melody: "step-a".to_string(), repeat: None, volume: None });
    }
    app.refresh_manager();
    assert_eq!(app.manager.cmd_selected, 0);
    app.handle_mouse(wheel(false));
    assert_eq!(app.manager.cmd_selected, 3);
    app.handle_mouse(wheel(true));
    assert_eq!(app.manager.cmd_selected, 0);
}

#[test]
fn manager_popup_click_picks_melody() {
    let mut app = test_app("mgr-click");
    open_step_a(&mut app);
    app.view = View::Manager;
    app.config.commands.clear();
    app.config.commands.insert("x".to_string(), not::model::Command { melody: "step-a".to_string(), repeat: None, volume: None });
    app.refresh_manager();
    app.handle_key(key(KeyCode::Char('m')));
    let first = app.all_melody_names().into_iter().next().unwrap();
    // Melody list: 200+ items, h=20, centered in 110x30 -> y=5; first row is item 0.
    app.handle_mouse(click(35, 6));
    assert!(app.manager.popup.is_none());
    assert_eq!(app.config.commands.get("x").unwrap().melody, first);
}

#[test]
fn grid_write_on_empty_row_keeps_track_slots() {
    // User repro: notes on TR1, write on TR3 step 1 — rows must not permute.
    let mut app = test_app("grid-slots");
    open_new(&mut app, "slots");
    handle_key(&mut app, key(KeyCode::Char('a')));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Char('s')));
    assert_eq!(track_notes(&app, 0), vec![(0, 60)]);
    assert_eq!(track_notes(&app, 1), vec![]);
    assert_eq!(track_notes(&app, 2), vec![(1, 62)]);
}

#[test]
fn grid_same_pitch_same_step_stays_on_row() {
    // Different voices sharing one pitch+step must not pull the cursor away
    // with a bogus "merged" message.
    let mut app = test_app("grid-coincide");
    open_new(&mut app, "coincide");
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    let mut pattern = steps::steps_pattern(&app).unwrap();
    pattern.tracks[1].instrument = InstrumentId::Bell;
    pattern.tracks[1].steps[4] = Step::Note(72);
    assert!(steps::apply_pattern(&mut app, &pattern));
    app.create.step_track = 1;
    app.create.step_pos = 0;
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    assert_eq!(app.create.step_track, 1);
    assert_eq!(track_notes(&app, 1), vec![(0, 60), (4, 72)]);
    assert!(!status(&app).contains("merged"));
}

#[test]
fn grid_late_voice_edit_keeps_track_slots() {
    // A new voice starting earlier must not sort above the existing rows.
    let mut app = test_app("grid-voice-slots");
    open_new(&mut app, "vslots");
    app.create.step_pos = 4;
    handle_key(&mut app, key(KeyCode::Char('k')));
    let mut pattern = steps::steps_pattern(&app).unwrap();
    pattern.tracks[1].instrument = InstrumentId::Bell;
    pattern.tracks[1].steps[0] = Step::Note(72);
    assert!(steps::apply_pattern(&mut app, &pattern));
    assert_eq!(track_notes(&app, 0), vec![(4, 72)]);
    assert_eq!(track_notes(&app, 1), vec![(0, 72)]);
    assert_eq!(steps::steps_pattern(&app).unwrap().tracks[1].instrument, InstrumentId::Bell);
}

#[test]
fn grid_clear_track_keeps_other_rows() {
    let mut app = test_app("grid-clear-slots");
    open_step_a(&mut app);
    let row1_before = track_notes(&app, 1);
    assert!(!track_notes(&app, 0).is_empty());
    assert!(!row1_before.is_empty());
    handle_key(&mut app, key(KeyCode::Char('p')));
    for _ in 0..7 {
        handle_key(&mut app, key(KeyCode::Down));
    }
    handle_key(&mut app, key(KeyCode::Enter));
    assert_eq!(track_notes(&app, 0), vec![]);
    assert_eq!(track_notes(&app, 1), row1_before);
}

#[test]
fn grid_undo_redo_keeps_track_slots() {
    let mut app = test_app("grid-undo-slots");
    open_new(&mut app, "uslots");
    handle_key(&mut app, key(KeyCode::Char('a')));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Down));
    handle_key(&mut app, key(KeyCode::Char('s')));
    handle_key(&mut app, ctrl(KeyCode::Char('z')));
    assert_eq!(track_notes(&app, 0), vec![(0, 60)]);
    assert_eq!(track_notes(&app, 2), vec![]);
    handle_key(&mut app, ctrl(KeyCode::Char('y')));
    assert_eq!(track_notes(&app, 0), vec![(0, 60)]);
    assert_eq!(track_notes(&app, 2), vec![(1, 62)]);
}

#[test]
fn grid_transpose_keeps_track_slots() {
    let mut app = test_app("grid-transpose-slots");
    open_new(&mut app, "tslots");
    app.create.step_pos = 4;
    handle_key(&mut app, key(KeyCode::Char('k')));
    handle_key(&mut app, key(KeyCode::Down));
    app.create.step_pos = 0;
    handle_key(&mut app, key(KeyCode::Char('j')));
    handle_key(&mut app, key(KeyCode::Char('-')));
    assert_eq!(track_notes(&app, 0), vec![(4, 71)]);
    assert_eq!(track_notes(&app, 1), vec![(0, 70)]);
    handle_key(&mut app, ctrl(KeyCode::Char('z')));
    assert_eq!(track_notes(&app, 0), vec![(4, 72)]);
    assert_eq!(track_notes(&app, 1), vec![(0, 71)]);
}

#[test]
fn create_wav_export_saves_unsaved_melody() {
    // Export renders the open in-memory melody, saved file or not.
    let mut app = test_app("create-wav");
    open_new(&mut app, "wavexport");
    handle_key(&mut app, key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    let target = std::env::current_dir().unwrap().join("wavexport.wav");
    let _ = std::fs::remove_file(&target);
    handle_key(&mut app, key(KeyCode::Char('r')));
    assert!(matches!(app.create.popup, Some(Popup::List(_))), "folder picker must open");
    handle_key(&mut app, key(KeyCode::Enter));
    handle_key(&mut app, key(KeyCode::Enter));
    let bytes = std::fs::read(&target).unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert!(status(&app).contains("exported to"), "got: {}", status(&app));
    assert!(!app.data_dir.join("melodies").join("wavexport.json").exists(), "export must not save the melody");
    let _ = std::fs::remove_file(&target);
}

#[test]
fn grid_transpose_keeps_custom_voice_range() {
    // Custom voices play below/above the stock range; transpose must shift,
    // not clamp them into it.
    let mut app = test_app("grid-transpose-custom");
    open_new(&mut app, "tcustom");
    let custom = LayeredVoice { main: VoiceParams { fm_ratio: 3.5, fm_index: 2.0, ..VoiceParams::default() }, sub: None };
    let mut pattern = steps::steps_pattern(&app).unwrap();
    pattern.tracks[0].voice = Some(custom);
    pattern.tracks[0].steps[0] = Step::Note(40);
    assert!(steps::apply_pattern(&mut app, &pattern));
    handle_key(&mut app, key(KeyCode::Char('_')));
    assert_eq!(track_notes(&app, 0), vec![(0, 28)]);
}
