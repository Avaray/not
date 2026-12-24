use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use not::model::pattern::Step;
use not::tui::create::CreateFocus;
use not::tui::popup::Popup;
use not::tui::steps;
use not::tui::{App, View};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static ENV_ONCE: std::sync::Once = std::sync::Once::new();
static COUNTER: AtomicU64 = AtomicU64::new(0);

fn null_audio() {
    ENV_ONCE.call_once(|| unsafe { std::env::set_var("NOT_TEST_NULL_AUDIO", "1") });
}

fn test_app(test: &str) -> (App, PathBuf) {
    null_audio();
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("not-test-{}-{}-{id}", std::process::id(), test));
    let _ = std::fs::remove_dir_all(&dir);
    let app = App::new(&dir).unwrap();
    (app, dir)
}

fn seed_demo(dir: &std::path::Path) {
    std::fs::copy("tests/fixtures/demo-melody.json", dir.join("melodies").join("demo.json")).unwrap();
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::empty())
}

fn ctrl(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::CONTROL)
}

fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
    let buf = terminal.backend().buffer();
    let area = buf.area;
    let mut out = String::new();
    for y in 0..area.height {
        for x in 0..area.width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

fn draw(app: &App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    buffer_text(&terminal)
}

#[test]
fn render_all_views_at_all_sizes() {
    let (mut app, dir) = test_app("render");
    seed_demo(&dir);
    app.refresh_manager();
    app.handle_key(key(KeyCode::Char('2')));
    let text = draw(&app, 100, 30);
    assert!(text.contains("No melody open"), "create hint missing:\n{text}");
    app.open_melody_by_name("demo");
    for (width, height) in [(120, 40), (100, 30), (80, 24)] {
        app.handle_key(key(KeyCode::Char('1')));
        let text = draw(&app, width, height);
        assert!(text.contains("Commands"), "manager missing at {width}x{height}");
        app.handle_key(key(KeyCode::Char('2')));
        let text = draw(&app, width, height);
        assert!(text.contains("demo"), "open melody missing at {width}x{height}");
        if width >= 100 && height >= 28 {
            assert!(text.contains("Transport"), "studio missing at {width}x{height}");
        } else {
            assert!(text.contains("Tracker"), "tracker missing at {width}x{height}");
        }
        app.handle_key(key(KeyCode::Char('3')));
        let text = draw(&app, width, height);
        assert!(text.contains("Library"), "library missing at {width}x{height}");
        app.handle_key(key(KeyCode::F(2)));
        let text = draw(&app, width, height);
        assert!(text.contains("Settings"), "settings missing at {width}x{height}");
        app.handle_key(key(KeyCode::Esc));
        app.handle_key(key(KeyCode::Char('?')));
        let text = draw(&app, width, height);
        assert!(text.contains("Help"), "help missing at {width}x{height}");
        app.handle_key(key(KeyCode::Esc));
        app.handle_key(key(KeyCode::Char('1')));
        assert_eq!(app.view, View::Manager);
    }
}

#[test]
fn small_terminal_shows_overlay() {
    let (app, _) = test_app("small");
    let text = draw(&app, 60, 20);
    assert!(text.contains("too small"), "got:\n{text}");
}

#[test]
fn open_edit_undo_save_flow() {
    let (mut app, dir) = test_app("flow");
    seed_demo(&dir);
    app.refresh_manager();
    app.handle_key(key(KeyCode::Char('2')));
    app.open_melody_by_name("demo");
    assert!(app.create.open.is_some());
    let before = app.create.open.as_ref().unwrap().body.events.len();
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Insert));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), before + 1);
    assert!(app.create.open.as_ref().unwrap().dirty);
    app.handle_key(ctrl(KeyCode::Char('z')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), before);
    app.handle_key(ctrl(KeyCode::Char('y')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), before + 1);
    app.handle_key(ctrl(KeyCode::Char('s')));
    assert!(!app.create.open.as_ref().unwrap().dirty);
    let saved = std::fs::read_to_string(dir.join("melodies").join("demo.json")).unwrap();
    assert!(saved.contains("\"format\": \"not-melody\"") || saved.contains("\"format\":\"not-melody\""));
}

#[test]
fn quit_rules() {
    let (mut app, dir) = test_app("quit");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    assert_eq!(app.create.focus, CreateFocus::Steps);
    app.handle_key(key(KeyCode::Char('q')));
    assert!(!app.should_quit, "q in steps focus must not quit");
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Char('q')));
    assert!(app.should_quit, "q outside steps quits a clean session");
}

#[test]
fn dirty_quit_needs_confirmation() {
    let (mut app, dir) = test_app("dirtyquit");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Insert));
    app.handle_key(key(KeyCode::Char('q')));
    assert!(!app.should_quit);
    app.handle_key(key(KeyCode::Char('q')));
    assert!(app.should_quit);
}

#[test]
fn rename_validates_names() {
    let (mut app, dir) = test_app("rename");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Char('n')));
    for c in "BAD NAME!".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    assert_eq!(app.create.open.as_ref().unwrap().name, "demo");
    app.handle_key(key(KeyCode::Char('n')));
    for c in "ok2".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    assert_eq!(app.create.open.as_ref().unwrap().name, "ok2");
    assert!(dir.join("melodies").join("ok2.json").exists());
    assert!(!dir.join("melodies").join("demo.json").exists());
}

#[test]
fn manager_new_command_flow() {
    let (mut app, dir) = test_app("newcmd");
    seed_demo(&dir);
    app.refresh_manager();
    assert_eq!(app.view, View::Manager);
    app.handle_key(key(KeyCode::Char('a')));
    for c in "t1".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Enter));
    assert!(app.config.commands.contains_key("t1"));
    let config = std::fs::read_to_string(dir.join("config.json")).unwrap();
    assert!(config.contains("\"t1\""));
}

#[test]
fn tracker_keys_move_resize_and_snap() {
    let (mut app, dir) = test_app("trackkeys");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Tab));
    let first_start = app.create.open.as_ref().unwrap().body.events[0].start;
    app.handle_key(key(KeyCode::Char(']')));
    let moved = app.create.open.as_ref().unwrap().body.events.iter().map(|e| e.start).min().unwrap();
    assert!(moved >= first_start, "event should move right in time");
    let first_len = app.create.open.as_ref().unwrap().body.events[0].len;
    app.handle_key(key(KeyCode::Char('+')));
    let grown = app.create.open.as_ref().unwrap().body.events.iter().map(|e| e.len).max().unwrap();
    assert!(grown >= first_len);
    let snap_before = app.create.snap_idx;
    app.handle_key(key(KeyCode::Char('g')));
    assert_ne!(app.create.snap_idx, snap_before);
    app.handle_key(key(KeyCode::Delete));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 2);
}

#[test]
fn steps_audition_gates_until_release() {
    let (mut app, dir) = test_app("padgate");
    seed_demo(&dir);
    app.refresh_manager();
    app.handle_key(key(KeyCode::Char('2')));
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Char('a')));
    assert!(app.audio.pad_held(0));
    app.handle_key(key(KeyCode::Char('a')));
    assert!(app.audio.pad_held(0), "auto-repeat must not retrigger");
    app.handle_release(key(KeyCode::Char('a')));
    assert!(!app.audio.pad_held(0));
    app.handle_key(key(KeyCode::Char('s')));
    assert!(app.audio.pad_held(0));
    app.handle_key(key(KeyCode::Char('1')));
    assert!(!app.audio.pad_held(0), "leaving Create must stop audition");
}

fn grid_notes(app: &App) -> Vec<(usize, usize, u8)> {
    let pattern = steps::steps_pattern(app).unwrap();
    let mut notes = Vec::new();
    for (t, track) in pattern.tracks.iter().enumerate() {
        for (s, step) in track.steps.iter().enumerate() {
            if let Step::Note(n) = step {
                notes.push((t, s, *n));
            }
        }
    }
    notes
}

#[test]
fn steps_transpose_changes_notes() {
    let (mut app, dir) = test_app("mood");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    assert_eq!(grid_notes(&app), vec![(0, 0, 88), (1, 2, 96), (2, 4, 72)]);
    app.handle_key(key(KeyCode::Char('=')));
    assert_eq!(grid_notes(&app), vec![(0, 0, 89), (1, 2, 97), (2, 4, 73)]);
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(grid_notes(&app), vec![(0, 0, 101), (1, 2, 108), (2, 4, 85)], "blip clamps at 108");
    app.handle_key(key(KeyCode::Char('_')));
    assert_eq!(grid_notes(&app), vec![(0, 0, 89), (1, 2, 96), (2, 4, 73)]);
    app.handle_key(key(KeyCode::Char('-')));
    assert_eq!(grid_notes(&app), vec![(0, 0, 88), (1, 2, 95), (2, 4, 72)]);
}

#[test]
fn waveform_cache_fills_for_selected_melody() {
    let (mut app, dir) = test_app("wave");
    seed_demo(&dir);
    app.refresh_manager();
    app.handle_key(key(KeyCode::Tab));
    app.tick();
    let cached = app.manager.wave_cache.get("demo");
    assert!(cached.is_some(), "waveform should render for selected melody");
    assert_eq!(cached.unwrap().len(), 160);
    let text = draw(&app, 120, 40);
    assert!(text.contains("Wave: demo"), "got:\n{text}");
}

#[test]
fn settings_adjust_persists() {
    let (mut app, dir) = test_app("settings");
    app.handle_key(key(KeyCode::F(2)));
    for _ in 0..4 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(app.config.settings.lead_in_ms, 50);
    let config = std::fs::read_to_string(dir.join("config.json")).unwrap();
    assert!(config.contains("\"lead_in_ms\": 50"), "got:\n{config}");
    app.handle_key(key(KeyCode::Esc));
}

#[test]
fn manager_hints_advertise_view_switching() {
    let (app, _) = test_app("viewhints");
    let text = draw(&app, 120, 40);
    assert!(text.contains("1/2/3 views"), "manager must advertise 1/2/3:\n{text}");
    let text = draw(&app, 80, 24);
    assert!(text.contains("1/2/3 views"), "compact manager must advertise 1/2/3:\n{text}");
}

#[test]
fn create_empty_state_hint_points_to_new_melody() {
    let (mut app, _) = test_app("emptycreate");
    app.handle_key(key(KeyCode::Char('2')));
    let text = draw(&app, 100, 30);
    assert!(text.contains("N new melody"), "empty create must hint N:\n{text}");
}

#[test]
fn create_with_open_melody_shows_steps() {
    let (mut app, dir) = test_app("padsvisible");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    assert_eq!(app.create.focus, CreateFocus::Steps, "on-grid demo must open in Steps");
    let text = draw(&app, 120, 40);
    assert!(!text.contains("No melody open"), "steps view must not show empty hint:\n{text}");
    assert!(text.contains("Steps 1/16"), "grid title missing:\n{text}");
    assert!(text.contains("3/12 voices"), "voice budget missing:\n{text}");
    assert_eq!(app.create.tracks_visible, 3, "demo uses 3 tracks");
    for row in ["TR1", "TR2", "TR3"] {
        assert!(text.contains(row), "track row {row} missing:\n{text}");
    }
    assert!(!text.contains("TR4"), "unused TR4 must stay hidden:\n{text}");
    assert!(text.contains("bell"), "demo track voices missing:\n{text}");
}

#[test]
fn settings_popup_shows_adjust_hint() {
    let (mut app, _) = test_app("settingshint");
    app.handle_key(key(KeyCode::F(2)));
    let text = draw(&app, 100, 30);
    assert!(text.contains("-/+ adjust"), "settings must explain -/+:\n{text}");
    assert!(text.contains("master volume"), "settings must list master volume:\n{text}");
}

#[test]
fn library_enter_opens_factory_melody() {
    let (mut app, _) = test_app("libopen");
    let first = app.factory.melodies.keys().next().cloned().unwrap();
    app.handle_key(key(KeyCode::Char('3')));
    app.handle_key(key(KeyCode::Enter));
    assert_eq!(app.view, View::Create);
    let open = app.create.open.as_ref().unwrap();
    assert_eq!(open.name, first);
    assert!(!open.body.kit.pads.is_empty());
}

#[test]
fn library_space_previews_sound() {
    let (mut app, _) = test_app("libpreview");
    app.handle_key(key(KeyCode::Char('3')));
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Char(' ')));
    assert!(app.audio.is_playing(), "space must play a sound");
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Char(' ')));
    assert!(app.audio.is_playing(), "space must restart on the next sound");
}

#[test]
fn voice_editor_lists_and_scrolls_all_knobs() {
    let (mut app, dir) = test_app("knobs7");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Enter));
    assert!(app.create.editor.is_some());
    app.handle_key(key(KeyCode::Char('k')));
    let text = draw(&app, 100, 30);
    assert!(text.contains("level"), "k must jump straight to knobs:\n{text}");
    for _ in 0..6 {
        app.handle_key(key(KeyCode::Down));
    }
    let text = draw(&app, 100, 30);
    assert!(text.contains("pan"), "scrolled knobs must show pan:\n{text}");
    assert!(text.contains("reso"), "scrolled knobs must show reso:\n{text}");
}

#[test]
fn description_edits_and_saves() {
    let (mut app, dir) = test_app("desc");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Char('D')));
    for c in " v2".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    let open = app.create.open.as_ref().unwrap();
    assert_eq!(open.body.description, "CLI smoke fixture v2");
    assert!(open.dirty);
    app.handle_key(ctrl(KeyCode::Char('s')));
    let saved = std::fs::read_to_string(dir.join("melodies").join("demo.json")).unwrap();
    assert!(saved.contains("CLI smoke fixture v2"));
}

#[test]
fn steps_entry_writes_advances_and_suppresses_repeat() {
    let (mut app, dir) = test_app("stepsentry");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    assert_eq!(app.create.focus, CreateFocus::Steps);
    app.handle_key(key(KeyCode::Right));
    app.handle_key(key(KeyCode::Char('a')));
    assert!(app.audio.pad_held(0), "entry must audition the track voice");
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 4);
    assert_eq!(app.create.step_pos, 2, "cursor must advance after entry");
    assert_eq!(app.create.step_track, 0, "same-voice writes stay on their track");
    assert!(app.create.open.as_ref().unwrap().dirty);
    app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 4, "held key must not rewrite");
    assert_eq!(app.create.step_pos, 2, "held key must not re-advance");
    app.handle_release(key(KeyCode::Char('a')));
    assert!(!app.audio.pad_held(0));
    app.handle_key(key(KeyCode::Char('s')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 5);
    assert_eq!(app.create.step_pos, 3);
    app.handle_release(key(KeyCode::Char('s')));
    app.handle_key(ctrl(KeyCode::Char('z')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 4, "one undo step per entry");
}

#[test]
fn steps_write_to_same_voice_stays_on_row() {
    let (mut app, dir) = test_app("stepsmerge");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    for _ in 0..3 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    // Demo auto-fits 3 rows, so Down clamps at row 2 (the Static row).
    assert_eq!(app.create.step_track, 2, "cursor must stay on the written row");
    assert_eq!(grid_notes(&app), vec![(0, 0, 88), (1, 2, 96), (2, 0, 72), (2, 4, 72)]);
    let message = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(!message.contains("merged"), "got: {message}");
}

#[test]
fn steps_audition_only_writes_nothing() {
    let (mut app, dir) = test_app("stepshear");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Char('A')));
    assert!(app.audio.pad_held(0), "Shift+key must audition");
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 3);
    assert_eq!(app.create.step_pos, 0, "audition must not advance");
    assert!(!app.create.open.as_ref().unwrap().dirty);
    app.handle_release(key(KeyCode::Char('A')));
    assert!(!app.audio.pad_held(0));
}

#[test]
fn steps_tie_mute_and_octave() {
    let (mut app, dir) = test_app("stepstie");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Right));
    app.handle_key(key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    app.handle_key(key(KeyCode::Char('t')));
    let body = &app.create.open.as_ref().unwrap().body;
    let long = body.events.iter().find(|e| e.start == 24 && e.len == 48);
    assert!(long.is_some(), "tie must extend the note to 2 steps: {:?}", body.events);
    app.handle_key(key(KeyCode::Char('m')));
    assert!(app.create.steps_mute[0]);
    let dirty_before = app.create.open.as_ref().unwrap().dirty;
    app.handle_key(key(KeyCode::Char('m')));
    assert!(!app.create.steps_mute[0]);
    assert_eq!(app.create.open.as_ref().unwrap().dirty, dirty_before);
    app.handle_key(key(KeyCode::Char('x')));
    assert_eq!(app.create.steps_octave[0], 7);
    let body = &app.create.open.as_ref().unwrap().body;
    assert!(body.events.iter().any(|e| e.start == 0 && body.kit.pads[e.pad].note == 100), "octave up must transpose the track");
    app.handle_key(key(KeyCode::Char('z')));
    assert_eq!(app.create.steps_octave[0], 6);
    let body = &app.create.open.as_ref().unwrap().body;
    assert!(body.events.iter().any(|e| e.start == 0 && body.kit.pads[e.pad].note == 88), "octave down must transpose back");
}

#[test]
fn steps_backspace_and_delete_clear_with_undo() {
    let (mut app, dir) = test_app("stepsclear");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Right));
    app.handle_key(key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    app.handle_key(key(KeyCode::Left));
    app.handle_key(key(KeyCode::Backspace));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 3);
    app.handle_key(ctrl(KeyCode::Char('z')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 4);
    app.handle_key(key(KeyCode::Delete));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 3, "Delete clears the step in Steps focus");
}

#[test]
fn steps_resolution_cycle_rejects_unfitting_grid() {
    let (mut app, dir) = test_app("stepsgrid");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    assert_eq!(app.create.steps_res, 4);
    app.handle_key(key(KeyCode::Char('g')));
    assert_eq!(app.create.steps_res, 8, "demo fits the 1/32 grid");
    app.handle_key(key(KeyCode::Char('g')));
    assert_eq!(app.create.steps_res, 8, "demo does not fit 1/8 so the grid must stay");
}

#[test]
fn steps_offgrid_melody_opens_in_tracker() {
    let (mut app, dir) = test_app("stepsoff");
    let demo = std::fs::read_to_string("tests/fixtures/demo-melody.json").unwrap();
    let off = demo.replacen("\"start\": 0", "\"start\": 10", 1);
    std::fs::write(dir.join("melodies").join("off.json"), off).unwrap();
    app.open_melody_by_name("off");
    assert_eq!(app.create.focus, CreateFocus::Tracker);
    let message = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(message.contains("off-grid"), "got: {message}");
}

#[test]
fn steps_new_melody_save_and_reload_roundtrip() {
    let (mut app, dir) = test_app("stepssave");
    app.handle_key(key(KeyCode::Char('2')));
    app.handle_key(key(KeyCode::Char('N')));
    for c in "steptest".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    assert_eq!(app.create.focus, CreateFocus::Steps);
    app.handle_key(key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    app.handle_key(ctrl(KeyCode::Char('s')));
    assert!(!app.create.open.as_ref().unwrap().dirty);
    let saved = std::fs::read_to_string(dir.join("melodies").join("steptest.json")).unwrap();
    assert!(saved.contains("\"format\": \"not-melody\"") || saved.contains("\"format\":\"not-melody\""));
    app.open_melody_by_name("steptest");
    assert_eq!(app.create.focus, CreateFocus::Steps);
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 1);
}

#[test]
fn user_track_count_and_names_survive_reload() {
    let (mut app, dir) = test_app("trackcfg");
    app.view = View::Create;
    app.new_melody("trackcfg");
    assert_eq!(app.create.tracks_visible, 4);
    // One note on TR1, a name on the empty TR4.
    app.handle_key(key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Down));
    assert_eq!(app.create.step_track, 3);
    app.handle_key(key(KeyCode::Char('p')));
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Enter));
    for c in "bass".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    assert_eq!(app.create.open.as_ref().unwrap().body.track_meta[3].label.as_deref(), Some("bass"));
    app.handle_key(ctrl(KeyCode::Char('s')));
    let saved = std::fs::read_to_string(dir.join("melodies").join("trackcfg.json")).unwrap();
    assert!(saved.contains("\"tracks_shown\": 4"), "count must persist:\n{saved}");
    // Reopen restores the full layout, not just the used track.
    app.open_melody_by_name("trackcfg");
    assert_eq!(app.create.tracks_visible, 4);
    assert_eq!(app.create.open.as_ref().unwrap().body.track_meta[3].label.as_deref(), Some("bass"));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 1);
    // Shrinking to 2 persists as 2.
    for _ in 0..2 {
        app.handle_key(key(KeyCode::Char('p')));
        for _ in 0..9 {
            app.handle_key(key(KeyCode::Down));
        }
        app.handle_key(key(KeyCode::Enter));
    }
    assert_eq!(app.create.tracks_visible, 2);
    app.handle_key(ctrl(KeyCode::Char('s')));
    app.open_melody_by_name("trackcfg");
    assert_eq!(app.create.tracks_visible, 2);
}

#[test]
fn steps_track_editor_applies_voice_with_undo() {
    let (mut app, dir) = test_app("voiceapply");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Enter));
    assert_eq!(app.create.editor.as_ref().unwrap().track, 0);
    // Cursor opens on the track instrument (bell, row 1); Down x7 reaches square.
    for _ in 0..7 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Esc));
    assert!(app.create.editor.is_none());
    let body = &app.create.open.as_ref().unwrap().body;
    let first = body.events.iter().find(|e| e.start == 0).unwrap();
    assert_eq!(body.kit.pads[first.pad].instrument.as_str(), "square");
    assert_eq!(body.kit.pads[first.pad].note, 88, "voice change must keep notes");
    assert!(app.create.open.as_ref().unwrap().dirty);
    app.handle_key(ctrl(KeyCode::Char('z')));
    let body = &app.create.open.as_ref().unwrap().body;
    let first = body.events.iter().find(|e| e.start == 0).unwrap();
    assert_eq!(body.kit.pads[first.pad].instrument.as_str(), "bell", "one undo step for the voice edit");
}

#[test]
fn steps_track_editor_blocks_bad_voice() {
    let (mut app, dir) = test_app("voiceblock");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Enter));
    // Cursor opens on bell (row 1): Down x2 reaches kick (out of range for note 88).
    for _ in 0..2 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Esc));
    assert!(app.create.editor.is_some(), "out-of-range voice must keep the editor open");
    let message = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(message.contains("range"), "got: {message}");
    // Up x3 reaches blip (row 0), which TR2 already uses.
    for _ in 0..3 {
        app.handle_key(key(KeyCode::Up));
    }
    app.handle_key(key(KeyCode::Esc));
    assert!(app.create.editor.is_some(), "clashing voice must keep the editor open");
    let message = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(message.contains("TR2 already uses this voice"), "got: {message}");
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Esc));
    assert!(app.create.editor.is_none());
    assert!(!app.create.open.as_ref().unwrap().dirty, "returning to the same voice must stay clean");
}

#[test]
fn steps_track_editor_loads_and_saves_sound() {
    let (mut app, dir) = test_app("voicesound");
    seed_demo(&dir);
    std::fs::create_dir_all(dir.join("sounds")).unwrap();
    std::fs::write(dir.join("sounds").join("testvox.json"), r#"{"format": "not-sound", "version": 1, "instrument": "square", "note": 72}"#).unwrap();
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Char('l')));
    app.handle_key(key(KeyCode::Enter));
    // Picking a sound auto-applies it and closes the editor: no extra Esc.
    assert!(app.create.editor.is_none());
    assert!(app.create.popup.is_none());
    let body = &app.create.open.as_ref().unwrap().body;
    let first = body.events.iter().find(|e| e.start == 0).unwrap();
    assert_eq!(body.kit.pads[first.pad].instrument.as_str(), "square");
    assert_eq!(body.kit.pads[first.pad].note, 88, "sound pitch is audition-only, steps keep notes");
    assert_eq!(body.kit.pads[first.pad].sound.as_deref(), Some("testvox"), "track must remember the sound name");
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Char('s')));
    for c in "savedvox".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    let saved = std::fs::read_to_string(dir.join("sounds").join("savedvox.json")).unwrap();
    assert!(saved.contains("\"square\""), "saved sound must carry the track voice:\n{saved}");
}

#[test]
fn steps_track_editor_close_without_changes_is_clean() {
    let (mut app, dir) = test_app("voiceclean");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Esc));
    assert!(app.create.editor.is_none());
    assert!(!app.create.open.as_ref().unwrap().dirty);
}

#[test]
fn quit_keys_escape_open_modals() {
    for (name, quit) in [("quit-q", key(KeyCode::Char('Q'))), ("quit-ctrlc", ctrl(KeyCode::Char('c')))] {
        let (mut app, dir) = test_app(name);
        seed_demo(&dir);
        app.open_melody_by_name("demo");
        app.handle_key(key(KeyCode::Enter));
        assert!(app.create.editor.is_some());
        app.handle_key(quit);
        assert!(app.should_quit, "{name} must quit with the editor open");
    }
}

#[test]
fn quit_key_stays_typable_in_text_popups() {
    use not::tui::popup::{Popup, TextInput};
    let (mut app, _) = test_app("quit-text");
    app.create.popup = Some(Popup::Text(TextInput::new("Name", "")));
    app.handle_key(key(KeyCode::Char('Q')));
    assert!(!app.should_quit, "Q must type into text fields, not quit");
    assert!(matches!(app.create.popup, Some(Popup::Text(_))));
}

#[test]
fn editor_x_discards_without_applying() {
    let (mut app, dir) = test_app("editordiscard");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Enter));
    for _ in 0..7 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Char('x')));
    assert!(app.create.editor.is_none());
    let body = &app.create.open.as_ref().unwrap().body;
    let first = body.events.iter().find(|e| e.start == 0).unwrap();
    assert_eq!(body.kit.pads[first.pad].instrument.as_str(), "bell", "discard must keep the old voice");
    assert!(!app.create.open.as_ref().unwrap().dirty);
}

fn manager_pick_folder(app: &mut App, folder: &str) {
    let idx = match &app.manager.popup {
        Some(Popup::List(list)) => list.items.iter().position(|i| i == &format!("{folder}/")).expect("folder row in picker"),
        _ => panic!("folder picker not open"),
    };
    for _ in 0..idx {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Enter));
}

#[test]
fn manager_wav_export_picks_folder_and_confirms_overwrite() {
    let (mut app, _dir) = test_app("wavexport");
    seed_demo(&_dir);
    app.refresh_manager();
    let folder = format!("wav-export-test-{}", std::process::id());
    let out_dir = std::env::current_dir().unwrap().join(&folder);
    let _ = std::fs::remove_dir_all(&out_dir);
    std::fs::create_dir_all(&out_dir).unwrap();
    let target = out_dir.join("demo.wav");
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Char('r')));
    manager_pick_folder(&mut app, &folder);
    // Picker now shows the chosen folder on its Save row, then name, then write.
    match &app.manager.popup {
        Some(Popup::List(list)) => assert!(list.items[0].contains(&folder), "got: {}", list.items[0]),
        _ => panic!("folder picker closed too early"),
    }
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Enter));
    let bytes = std::fs::read(&target).unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert!(bytes.len() > 44, "WAV must hold samples, got {} bytes", bytes.len());
    // Exporting again to the same place asks before overwriting.
    app.handle_key(key(KeyCode::Char('r')));
    manager_pick_folder(&mut app, &folder);
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Enter));
    assert!(matches!(app.manager.popup, Some(Popup::Confirm(_))), "overwrite must ask first");
    app.handle_key(key(KeyCode::Char('y')));
    assert!(app.manager.popup.is_none());
    let status = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(status.contains("exported to"), "got: {status}");
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn master_volume_adjusts_with_plus_minus() {
    let (mut app, _) = test_app("mastervol");
    app.handle_key(key(KeyCode::F(2)));
    app.handle_key(key(KeyCode::Char('-')));
    assert!((app.config.settings.master_volume - 0.95).abs() < 1e-6);
    app.handle_key(key(KeyCode::Char('+')));
    app.handle_key(key(KeyCode::Char('+')));
    assert!((app.config.settings.master_volume - 1.0).abs() < 1e-6, "volume must clamp at 1.0");
    app.handle_key(key(KeyCode::Esc));
}
