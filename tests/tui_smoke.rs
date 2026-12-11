use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use not::tui::create::CreateFocus;
use not::tui::steps::AUDITION_SLOT;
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
        assert!(text.contains("Tracker"), "tracker missing at {width}x{height}");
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
fn quit_rules_and_pad_q() {
    let (mut app, dir) = test_app("quit");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    for _ in 0..3 {
        app.handle_key(key(KeyCode::Tab));
    }
    assert_eq!(app.create.focus, CreateFocus::Pads);
    app.handle_key(key(KeyCode::Char('q')));
    assert!(!app.should_quit, "q in pads focus must play a pad, not quit");
    app.handle_key(key(KeyCode::Tab));
    assert_eq!(app.create.focus, CreateFocus::Steps);
    app.handle_key(key(KeyCode::Char('q')));
    assert!(!app.should_quit, "q in steps focus must not quit");
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Char('q')));
    assert!(app.should_quit, "q outside pads/steps quits a clean session");
}

fn tab_to_pads(app: &mut App) {
    for _ in 0..3 {
        app.handle_key(key(KeyCode::Tab));
    }
    assert_eq!(app.create.focus, CreateFocus::Pads);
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
fn pad_editor_opens_and_edits() {
    let (mut app, dir) = test_app("padedit");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    tab_to_pads(&mut app);
    assert!(app.create.editor.is_none());
    app.handle_key(key(KeyCode::Enter));
    assert!(app.create.editor.is_some());
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Esc));
    assert!(app.create.editor.is_none());
    assert!(app.create.open.as_ref().unwrap().dirty);
}

#[test]
fn pad_press_gates_until_release() {
    let (mut app, dir) = test_app("padgate");
    seed_demo(&dir);
    app.refresh_manager();
    app.handle_key(key(KeyCode::Char('2')));
    app.open_melody_by_name("demo");
    tab_to_pads(&mut app);
    app.handle_key(key(KeyCode::Char('q')));
    assert!(app.audio.pad_held(0));
    app.handle_key(key(KeyCode::Char('q')));
    assert!(app.audio.pad_held(0), "auto-repeat must not retrigger");
    app.handle_release(key(KeyCode::Char('q')));
    assert!(!app.audio.pad_held(0));
    app.handle_key(key(KeyCode::Char('1')));
    app.handle_key(key(KeyCode::Char('2')));
    app.handle_key(key(KeyCode::Char('w')));
    assert!(app.audio.pad_held(1));
    app.handle_key(key(KeyCode::Char('1')));
    assert!(!app.audio.pad_held(1), "leaving Create must stop pads");
}

#[test]
fn recording_press_press_stop_adds_two_events() {
    let (mut app, dir) = test_app("rec");
    seed_demo(&dir);
    app.refresh_manager();
    app.handle_key(key(KeyCode::Char('2')));
    app.handle_key(key(KeyCode::Char('N')));
    for c in "rectest".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    let before = app.create.open.as_ref().unwrap().body.events.len();
    assert_eq!(before, 0);
    app.handle_key(key(KeyCode::Char('R')));
    assert!(app.create.rec.is_some());
    app.handle_key(key(KeyCode::Char('q')));
    std::thread::sleep(std::time::Duration::from_millis(150));
    app.handle_key(key(KeyCode::Char('q')));
    std::thread::sleep(std::time::Duration::from_millis(150));
    app.handle_key(key(KeyCode::Char('R')));
    assert!(app.create.rec.is_none());
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), before + 2);
    assert!(app.create.open.as_ref().unwrap().dirty);
    app.handle_key(ctrl(KeyCode::Char('z')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), before, "one undo step for the whole take");
}

#[test]
fn recording_release_ends_note() {
    let (mut app, dir) = test_app("recrel");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    let before = app.create.open.as_ref().unwrap().body.events.len();
    app.handle_key(key(KeyCode::Char('R')));
    app.handle_key(key(KeyCode::Char('w')));
    app.handle_release(key(KeyCode::Char('w')));
    app.handle_key(key(KeyCode::Char('R')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), before + 1);
}

#[test]
fn mood_and_transpose_change_notes() {
    let (mut app, dir) = test_app("mood");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    tab_to_pads(&mut app);
    app.handle_key(key(KeyCode::Char('M')));
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Enter));
    let notes: Vec<u8> = app.create.open.as_ref().unwrap().body.kit.pads.iter().map(|p| p.note).collect();
    assert_eq!(&notes[0..3], &[60, 62, 64]);
    app.handle_key(key(KeyCode::Char('=')));
    assert_eq!(app.create.open.as_ref().unwrap().body.kit.pads[0].note, 61);
    app.handle_key(key(KeyCode::Char('+')));
    assert_eq!(app.create.open.as_ref().unwrap().body.kit.pads[0].note, 73);
    app.handle_key(key(KeyCode::Char('_')));
    assert_eq!(app.create.open.as_ref().unwrap().body.kit.pads[0].note, 61);
    app.handle_key(key(KeyCode::Char('-')));
    assert_eq!(app.create.open.as_ref().unwrap().body.kit.pads[0].note, 60);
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
fn mouse_click_selects_and_plays_pad() {
    let (mut app, dir) = test_app("mouse");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    tab_to_pads(&mut app);
    draw(&app, 100, 30);
    app.handle_mouse(2, 4);
    assert_eq!(app.create.pad_selected, 0);
    app.handle_mouse(60, 4);
    assert_eq!(app.create.pad_selected, 2);
    app.config.settings.mouse = false;
    app.handle_mouse(2, 4);
    assert_eq!(app.create.pad_selected, 2, "mouse off must ignore clicks");
}

#[test]
fn settings_toggle_persists() {
    let (mut app, dir) = test_app("settings");
    app.handle_key(key(KeyCode::F(2)));
    for _ in 0..5 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Enter));
    assert!(app.config.settings.metronome);
    let config = std::fs::read_to_string(dir.join("config.json")).unwrap();
    assert!(config.contains("\"metronome\": true"));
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
    assert!(text.contains("3/12 pads"), "pad budget missing:\n{text}");
    for row in ["TR1", "TR2", "TR3", "TR4"] {
        assert!(text.contains(row), "track row {row} missing:\n{text}");
    }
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
fn library_space_previews_preset_and_sound() {
    let (mut app, _) = test_app("libpreview");
    app.handle_key(key(KeyCode::Char('3')));
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Char(' ')));
    assert!(app.audio.is_playing(), "space must strum a preset");
    app.handle_key(key(KeyCode::Down));
    app.handle_key(key(KeyCode::Char(' ')));
    assert!(app.audio.is_playing(), "space must restart on the next preset");
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Char(' ')));
    assert!(app.audio.is_playing(), "space must play a sound");
}

#[test]
fn library_enter_preset_without_open_melody_guides_user() {
    let (mut app, _) = test_app("libnoguide");
    app.handle_key(key(KeyCode::Char('3')));
    app.handle_key(key(KeyCode::Tab));
    app.handle_key(key(KeyCode::Enter));
    assert!(app.create.open.is_none());
    let message = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(message.contains("open a melody"), "got: {message}");
}

#[test]
fn pad_editor_lists_and_scrolls_all_knobs() {
    let (mut app, dir) = test_app("knobs7");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    tab_to_pads(&mut app);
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
    assert!(app.audio.pad_held(AUDITION_SLOT), "entry must audition the track voice");
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 4);
    assert_eq!(app.create.step_pos, 2, "cursor must advance after entry");
    assert_eq!(app.create.step_track, 0, "same-voice writes stay on their track");
    assert!(app.create.open.as_ref().unwrap().dirty);
    app.handle_key(key(KeyCode::Char('a')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 4, "held key must not rewrite");
    assert_eq!(app.create.step_pos, 2, "held key must not re-advance");
    app.handle_release(key(KeyCode::Char('a')));
    assert!(!app.audio.pad_held(AUDITION_SLOT));
    app.handle_key(key(KeyCode::Char('s')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 5);
    assert_eq!(app.create.step_pos, 3);
    app.handle_release(key(KeyCode::Char('s')));
    app.handle_key(ctrl(KeyCode::Char('z')));
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 4, "one undo step per entry");
}

#[test]
fn steps_write_to_same_voice_merges_and_follows() {
    let (mut app, dir) = test_app("stepsmerge");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    for _ in 0..3 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Char('a')));
    app.handle_release(key(KeyCode::Char('a')));
    assert_eq!(app.create.step_track, 1, "cursor must follow the note into the merged Blip track");
    let message = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(message.contains("merged"), "got: {message}");
}

#[test]
fn steps_audition_only_writes_nothing() {
    let (mut app, dir) = test_app("stepshear");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Char('A')));
    assert!(app.audio.pad_held(AUDITION_SLOT), "Shift+key must audition");
    assert_eq!(app.create.open.as_ref().unwrap().body.events.len(), 3);
    assert_eq!(app.create.step_pos, 0, "audition must not advance");
    assert!(!app.create.open.as_ref().unwrap().dirty);
    app.handle_release(key(KeyCode::Char('A')));
    assert!(!app.audio.pad_held(AUDITION_SLOT));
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
fn steps_track_editor_applies_voice_with_undo() {
    let (mut app, dir) = test_app("voiceapply");
    seed_demo(&dir);
    app.open_melody_by_name("demo");
    app.handle_key(key(KeyCode::Enter));
    assert_eq!(app.create.editor.as_ref().unwrap().track, Some(0));
    for _ in 0..8 {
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
    for _ in 0..3 {
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Esc));
    assert!(app.create.editor.is_some(), "out-of-range voice must keep the editor open");
    let message = app.status_msg.as_ref().map(|(m, _)| m.clone()).unwrap_or_default();
    assert!(message.contains("range"), "got: {message}");
    for _ in 0..2 {
        app.handle_key(key(KeyCode::Up));
    }
    app.handle_key(key(KeyCode::Up));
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
    assert_eq!(app.create.editor.as_ref().unwrap().instrument.as_str(), "square");
    app.handle_key(key(KeyCode::Esc));
    let body = &app.create.open.as_ref().unwrap().body;
    let first = body.events.iter().find(|e| e.start == 0).unwrap();
    assert_eq!(body.kit.pads[first.pad].instrument.as_str(), "square");
    assert_eq!(body.kit.pads[first.pad].note, 88, "sound pitch is audition-only, steps keep notes");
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
