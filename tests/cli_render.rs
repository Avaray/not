use std::path::PathBuf;
use std::process::Command;

fn workdir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("not-test-{}-{}", std::process::id(), test));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn render_fixture_to_wav() {
    let dir = workdir("render");
    let out = dir.join("demo.wav");
    let status = Command::new(env!("CARGO_BIN_EXE_not")).args(["--render", "tests/fixtures/demo-melody.json", "--output"]).arg(&out).status().unwrap();
    assert!(status.success());
    let reader = hound::WavReader::open(&out).unwrap();
    let spec = reader.spec();
    assert_eq!((spec.channels, spec.sample_rate, spec.bits_per_sample), (2, 44_100, 16));
    assert!(reader.duration() > 44_100 / 40);
}

#[test]
fn render_unknown_name_fails_with_code_1() {
    let dir = workdir("unknown");
    let status = Command::new(env!("CARGO_BIN_EXE_not")).args(["--data-dir"]).arg(&dir).args(["--render", "nope-missing", "--output", "x.wav"]).status().unwrap();
    assert_eq!(status.code(), Some(1));
}

#[test]
fn config_path_prints_resolved_paths() {
    let dir = workdir("paths");
    let output = Command::new(env!("CARGO_BIN_EXE_not")).args(["--data-dir"]).arg(&dir).arg("--config-path").output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("data_dir:") && text.contains("config:") && text.contains("socket:"));
}
