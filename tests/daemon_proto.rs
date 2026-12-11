use std::path::PathBuf;
use std::process::{Command, Stdio};

fn workdir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("not-test-{}-{}", std::process::id(), test));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("melodies")).unwrap();
    dir
}

fn cmd(dir: &std::path::Path) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_not"));
    cmd.arg("--data-dir").arg(dir).env("NOT_TEST_NULL_AUDIO", "1").stdin(Stdio::null());
    cmd
}

fn seed_melody(dir: &std::path::Path) {
    std::fs::copy("tests/fixtures/demo-melody.json", dir.join("melodies").join("demo.json")).unwrap();
}

#[test]
fn seed_lists_only_available_commands() {
    let dir = workdir("seed");
    let output = cmd(&dir).output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("config.json")).unwrap()).unwrap();
    let seeded = config["commands"].as_object().map(|m| m.len()).unwrap_or(0);
    assert_eq!(text.lines().count(), seeded, "listed commands must match seeded ones, got:\n{text}");
}

#[test]
fn list_json_is_machine_readable() {
    let dir = workdir("listjson");
    let output = cmd(&dir).arg("--list-json").output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let items: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
    let config: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("config.json")).unwrap()).unwrap();
    let seeded = config["commands"].as_object().map(|m| m.len()).unwrap_or(0);
    assert_eq!(items.len(), seeded);
    for item in &items {
        assert!(item.get("command").is_some() && item.get("melody").is_some());
    }
}

#[test]
fn unknown_name_fails_with_code_1() {
    let dir = workdir("unknown");
    let output = cmd(&dir).arg("nope-missing").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("unknown command or melody 'nope-missing'"), "got: {text}");
    assert!(text.contains("available:"));
}

#[test]
fn command_without_melody_fails_with_code_1() {
    let dir = workdir("missing");
    let seed = cmd(&dir).output().unwrap();
    assert!(seed.status.success());
    let config_path = dir.join("config.json");
    let text = std::fs::read_to_string(&config_path).unwrap();
    let mut config: serde_json::Value = serde_json::from_str(&text).unwrap();
    config["commands"]["ghost"] = serde_json::json!({"melody": "nope"});
    std::fs::write(&config_path, serde_json::to_string_pretty(&config).unwrap()).unwrap();
    let output = cmd(&dir).arg("ghost").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("points to missing melody"), "got: {text}");
}

#[test]
fn factory_melody_plays_by_name() {
    let dir = workdir("seedplay");
    let output = cmd(&dir).args(["notify-1", "--wait"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn play_and_wait_round_trip() {
    let dir = workdir("wait");
    seed_melody(&dir);
    let output = cmd(&dir).args(["demo", "--wait"]).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(output.stdout.is_empty(), "success must stay silent");
}

#[test]
fn two_clients_at_once() {
    let dir = workdir("twoclients");
    seed_melody(&dir);
    let first = cmd(&dir).arg("demo").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let second = cmd(&dir).arg("demo").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    assert!(first.wait_with_output().unwrap().status.success());
    assert!(second.wait_with_output().unwrap().status.success());
}

#[test]
fn stop_clears_long_queue() {
    let dir = workdir("stop");
    seed_melody(&dir);
    let play = cmd(&dir).args(["demo", "--repeat", "10"]).output().unwrap();
    assert!(play.status.success());
    let stop = cmd(&dir).arg("--stop").output().unwrap();
    assert!(stop.status.success());
}

#[test]
fn corrupt_config_fails_with_code_3() {
    let dir = workdir("corrupt");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("config.json"), "{oops").unwrap();
    let output = cmd(&dir).output().unwrap();
    assert_eq!(output.status.code(), Some(3));
    let text = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("config.json"), "got: {text}");
}
