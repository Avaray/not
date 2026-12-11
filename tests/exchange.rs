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
    cmd.arg("--data-dir").arg(dir).stdin(Stdio::null());
    cmd
}

#[test]
fn export_all_then_import_round_trip() {
    let dir = workdir("exall");
    std::fs::copy("tests/fixtures/demo-melody.json", dir.join("melodies").join("demo.json")).unwrap();
    let bundle = dir.join("bundle.json");
    let output = cmd(&dir).arg("--export").arg("-o").arg(&bundle).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let text = std::fs::read_to_string(&bundle).unwrap();
    assert!(text.contains("not-bundle") && text.contains("\"demo\""));

    let fresh = workdir("eximport");
    let output = cmd(&fresh).arg("--import").arg(&bundle).output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(fresh.join("melodies").join("demo.json").exists());
    let config = std::fs::read_to_string(fresh.join("config.json")).unwrap();
    assert!(config.contains("\"demo\""), "import should add a free command");
}

#[test]
fn export_names_skips_factory_with_warning() {
    let dir = workdir("exnames");
    std::fs::copy("tests/fixtures/demo-melody.json", dir.join("melodies").join("demo.json")).unwrap();
    let bundle = dir.join("bundle.json");
    let output = cmd(&dir).args(["--export", "demo", "info-1", "-o"]).arg(&bundle).output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("factory melody"), "got: {text}");
    let bundle_text = std::fs::read_to_string(&bundle).unwrap();
    assert!(bundle_text.contains("\"demo\"") && !bundle_text.contains("info-1"));
}

#[test]
fn export_errors() {
    let dir = workdir("exerr");
    let missing = cmd(&dir).args(["--export", "nope", "-o", "x.json"]).output().unwrap();
    assert_eq!(missing.status.code(), Some(1));
    let no_output = cmd(&dir).arg("--export").output().unwrap();
    assert_eq!(no_output.status.code(), Some(1));
}

#[test]
fn import_sound_and_preset_files() {
    let dir = workdir("exsingle");
    let sound = cmd(&dir).arg("--import").arg("assets/factory/sounds/glass-bell.json").output().unwrap();
    assert!(sound.status.success(), "stderr: {}", String::from_utf8_lossy(&sound.stderr));
    assert!(dir.join("sounds").join("glass-bell.json").exists());
    let preset = cmd(&dir).arg("--import").arg("assets/factory/presets/starter.json").output().unwrap();
    assert!(preset.status.success());
    assert!(dir.join("presets").join("starter.json").exists());
}

#[test]
fn import_bad_file_fails() {
    let dir = workdir("exbad");
    std::fs::write(dir.join("bad.json"), "{oops").unwrap();
    let output = cmd(&dir).arg("--import").arg(dir.join("bad.json")).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stderr).unwrap();
    assert!(text.contains("rejected"), "got: {text}");
}

#[test]
fn import_collision_suffixes_unless_overwrite() {
    let dir = workdir("excollide");
    std::fs::copy("tests/fixtures/demo-melody.json", dir.join("melodies").join("demo.json")).unwrap();
    let bundle = dir.join("bundle.json");
    assert!(cmd(&dir).arg("--export").arg("-o").arg(&bundle).output().unwrap().status.success());
    let again = cmd(&dir).arg("--import").arg(&bundle).output().unwrap();
    assert!(again.status.success());
    assert!(dir.join("melodies").join("demo_2.json").exists());
    let overwrite = cmd(&dir).arg("--import").arg(&bundle).arg("--overwrite").output().unwrap();
    assert!(overwrite.status.success());
    assert!(!dir.join("melodies").join("demo_3.json").exists());
}
