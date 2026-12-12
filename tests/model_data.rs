use not::engine::{LayeredVoice, VoiceParams};
use not::model::*;

fn demo_kit() -> Kit {
    let pads = (0..12)
        .map(|i| {
            let instrument = InstrumentId::ALL[i % InstrumentId::ALL.len()];
            let (lo, hi) = instrument.note_range();
            Pad { instrument, note: 60.clamp(lo, hi), tweaks: Tweaks::default(), voice: None, sound: None }
        })
        .collect();
    Kit { grid: [3, 4], pads }
}

fn demo_body() -> MelodyBody {
    MelodyBody { description: "demo".to_string(), tempo: 140, volume: 1.0, repeat: Repeat { count: 2, gap_ms: 300 }, kit: demo_kit(), events: vec![Event { start: 0, len: 24, pad: 2 }, Event { start: 48, len: 48, pad: 0 }], track_meta: Default::default(), tracks_shown: 0 }
}

#[test]
fn config_round_trip() {
    let factory = Factory::embedded();
    let config = seed_config(&factory);
    let json = serde_json::to_string(&config).unwrap();
    let back: ConfigFile = serde_json::from_str(&json).unwrap();
    assert_eq!(config, back);
    for (name, command) in &back.commands {
        assert_eq!(command.melody, format!("{name}-a"));
        assert!(factory.melodies.contains_key(&command.melody), "{name} points at missing factory melody");
    }
}

#[test]
fn load_config_backfills_missing_starter_commands() {
    let dir = std::env::temp_dir().join(format!("not-test-backfill-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut seeded = ConfigFile { version: FORMAT_VERSION, settings: Settings::default(), commands: std::collections::BTreeMap::new() };
    seeded.commands.insert("mine".to_string(), Command { melody: "done-a".to_string(), repeat: None, volume: None });
    save_config(&dir, &seeded).unwrap();
    let (config, warnings) = load_config(&dir).unwrap();
    assert_eq!(config.commands.len(), 7);
    assert_eq!(config.commands["error"].melody, "error-a");
    assert_eq!(config.commands["mine"].melody, "done-a");
    assert_eq!(warnings.len(), 6);
    let (config2, warnings2) = load_config(&dir).unwrap();
    assert_eq!(config2.commands.len(), 7);
    assert!(warnings2.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn melody_file_round_trip() {
    let file = MelodyFile { format: FORMAT_MELODY.to_string(), version: FORMAT_VERSION, body: demo_body() };
    let json = serde_json::to_string_pretty(&file).unwrap();
    let back: MelodyFile = serde_json::from_str(&json).unwrap();
    assert_eq!(file, back);
}

#[test]
fn bundle_write_and_parse_round_trip() {
    let json = write_bundle(&[("a".to_string(), demo_body()), ("b".to_string(), demo_body())]);
    assert_eq!(detect_format(json.as_bytes()).unwrap(), FileKind::Bundle);
    let (entries, warnings) = parse_bundle_bytes(json.as_bytes()).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].name, "a");
}

#[test]
fn sound_round_trip() {
    let sound = SoundFile { format: FORMAT_SOUND.to_string(), version: FORMAT_VERSION, instrument: InstrumentId::Blip, note: 72, tweaks: Tweaks::default(), voice: None, notes: None };
    let json = serde_json::to_string(&sound).unwrap();
    assert_eq!(detect_format(json.as_bytes()).unwrap(), FileKind::Sound);
    let (pad, _) = parse_sound_bytes(json.as_bytes()).unwrap();
    assert_eq!(pad.note, 72);
}

#[test]
fn name_validation_table() {
    for good in ["info", "a", "x-y_z9", "0", &"a".repeat(32)] {
        assert!(is_valid_name(good), "{good} should be valid");
    }
    for bad in ["", "A", "Info", "-x", "x y", "x.y", "ą", &"a".repeat(33)] {
        assert!(!is_valid_name(bad), "{bad} should be invalid");
    }
}

#[test]
fn sanitize_clamps_with_warnings() {
    let mut body = demo_body();
    body.tempo = 500;
    body.volume = 5.0;
    body.repeat.count = 99;
    body.events = (0..1100).map(|i| Event { start: i * 24, len: 24, pad: 0 }).collect();
    body.events.push(Event { start: 0, len: 24, pad: 99 });
    body.events.push(Event { start: 0, len: 0, pad: 0 });
    body.kit.pads[0].note = 200;
    body.kit.pads[1].tweaks.grit = 150;
    let warnings = sanitize_melody(&mut body);
    assert!(!warnings.is_empty());
    assert_eq!(body.tempo, 200);
    assert_eq!(body.volume, 1.0);
    assert_eq!(body.repeat.count, 10);
    assert_eq!(body.events.len(), 1024);
    assert!(body.events.iter().all(|e| e.len > 0 && e.pad < 12));
    let (lo, hi) = body.kit.pads[0].instrument.note_range();
    assert!(body.kit.pads[0].note >= lo && body.kit.pads[0].note <= hi);
    assert_eq!(body.kit.pads[1].tweaks.grit, 100);
}

#[test]
fn sanitize_fixes_kit_size() {
    let mut kit = Kit { grid: [9, 9], pads: vec![default_pad()] };
    let mut warnings = Vec::new();
    sanitize_kit(&mut kit, &mut warnings);
    assert!(!warnings.is_empty());
    assert_eq!(kit.grid, [3, 5]);
    assert_eq!(kit.pads.len(), 15);
}

#[test]
fn unknown_tweak_keys_are_reported() {
    let json = serde_json::json!({ "pads": [{ "instrument": "buzz", "note": 60, "tweaks": { "brightness": 70, "reverb": 5, "mystery": 1 } }] });
    let mut unknown = unknown_tweak_keys(&json);
    unknown.sort();
    assert_eq!(unknown, vec!["mystery".to_string(), "reverb".to_string()]);
}

#[test]
fn strict_import_rejects_bad_melody() {
    let mut body = demo_body();
    body.tempo = 500;
    let problems = check_melody_strict("bad", &body);
    assert!(!problems.is_empty());
    assert!(check_melody_strict("bad name!", &demo_body()).iter().any(|p| p.contains("name")));
}

#[test]
fn import_rejects_unknown_instrument() {
    let json = r#"{"format":"not-melody","version":1,"tempo":120,"volume":1.0,"kit":{"grid":[3,4],"pads":[{"instrument":"violin","note":60}]} ,"events":[]}"#.replace("} ,", "},");
    let with_pads = json.replace(r#""pads":[{"instrument":"violin","note":60}]"#, &format!(r#""pads":[{}]"#, (0..12).map(|_| r#"{"instrument":"violin","note":60}"#.to_string()).collect::<Vec<_>>().join(",")));
    let err = parse_melody_bytes(with_pads.as_bytes()).unwrap_err();
    assert!(matches!(err, ImportError::InvalidJson { .. }), "unexpected: {err}");
}

#[test]
fn import_rejects_oversize_and_bad_format() {
    let big = vec![b'x'; IMPORT_MAX_BYTES + 1];
    assert!(matches!(detect_format(&big), Err(ImportError::TooLarge { .. })));
    assert!(matches!(detect_format(b"{\"format\":\"nope\"}"), Err(ImportError::UnknownFormat { .. })));
    assert!(matches!(detect_format(b"not json"), Err(ImportError::InvalidJson { .. })));
    let bundle = write_bundle(&(0..BUNDLE_MAX_MELODIES + 1).map(|i| (format!("m{i}"), demo_body())).collect::<Vec<_>>());
    assert!(matches!(parse_bundle_bytes(bundle.as_bytes()), Err(ImportError::TooManyMelodies { .. })));
}

#[test]
fn legacy_four_slot_track_meta_loads() {
    // Files saved before the 6-track grid carry a 4-element track_meta.
    let mut json = serde_json::to_value(MelodyFile { format: FORMAT_MELODY.to_string(), version: FORMAT_VERSION, body: demo_body() }).unwrap();
    json["track_meta"] = serde_json::json!([{ "label": "lead" }, {}, {}, { "color": 7 }]);
    assert!(json.get("tracks_shown").is_none());
    let file: MelodyFile = serde_json::from_value(json).unwrap();
    assert_eq!(file.body.track_meta[0].label.as_deref(), Some("lead"));
    assert_eq!(file.body.track_meta[3].color, Some(7));
    assert!(file.body.track_meta[4..].iter().all(|m| m.label.is_none() && m.color.is_none()));
    assert_eq!(file.body.tracks_shown, 0, "missing count means auto-fit");
}

#[test]
fn sparse_custom_voice_parses_with_defaults() {
    let json = r#"{"format":"not-sound","version":2,"instrument":"square","note":72,"voice":{"main":{"osc_a":"square","pulse_width":0.25,"fm_ratio":2.0,"fm_index":3.0,"noise_kind":"lfsr_short","noise_mix":0.4},"sub":{"params":{"osc_a":"sine"},"level":0.3}},"notes":"chip lead v1"}"#;
    let file: SoundFile = serde_json::from_str(json).unwrap();
    assert_eq!(file.notes.as_deref(), Some("chip lead v1"));
    let voice = file.voice.expect("voice must parse");
    assert_eq!(voice.main.osc_a, not::engine::OscKind::Square);
    assert_eq!(voice.main.pulse_width, 0.25);
    assert_eq!(voice.main.fm_ratio, 2.0);
    assert_eq!(voice.main.noise_kind, not::engine::NoiseKind::LfsrShort);
    // Untouched fields fall back to the engine default voice.
    let defaults = VoiceParams::default();
    assert_eq!(voice.main.cutoff_hz, defaults.cutoff_hz);
    assert_eq!(voice.main.gain, defaults.gain);
    assert_eq!(voice.main.attack_ms, defaults.attack_ms);
    let sub = voice.sub.expect("sub must parse");
    assert_eq!(sub.level, 0.3);
    assert_eq!(sub.offset_ms, 0.0);
    assert_eq!(sub.params.osc_a, not::engine::OscKind::Sine);
}

#[test]
fn legacy_sound_without_voice_loads_as_classic() {
    let json = r#"{"format":"not-sound","version":1,"instrument":"snare","note":48,"tweaks":{"level":100}}"#;
    let file: SoundFile = serde_json::from_str(json).unwrap();
    assert!(file.voice.is_none());
    assert!(file.notes.is_none());
    assert_eq!(file.tweaks.level, 100);
}

#[test]
fn custom_voice_survives_save_load() {
    let dir = std::env::temp_dir().join(format!("not-test-v2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let voice = LayeredVoice { main: VoiceParams { fm_ratio: 1.5, fm_index: 2.5, ..VoiceParams::default() }, sub: None };
    let pad = Pad { instrument: InstrumentId::Bell, note: 69, tweaks: Tweaks::default(), voice: Some(voice), sound: None };
    save_sound(&dir, "custom", &pad).unwrap();
    let (back, warnings) = load_sound(&dir, "custom").unwrap();
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
    assert_eq!(back.voice, Some(voice));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sanitize_clamps_unstable_custom_voice() {
    let mut voice = LayeredVoice::default();
    voice.main.resonance = 5.0;
    voice.main.karplus_damping = 2.0;
    voice.main.sustain_level = -1.0;
    let mut warnings = Vec::new();
    sanitize_voice(&mut voice, "test", &mut warnings);
    assert_eq!(warnings.len(), 3);
    assert_eq!(voice.main.resonance, 1.0);
    assert_eq!(voice.main.karplus_damping, 1.0);
    assert_eq!(voice.main.sustain_level, 0.0);
}

#[test]
fn custom_voice_pads_skip_instrument_note_clamp() {
    let voice = LayeredVoice { main: VoiceParams { fm_ratio: 1.0, ..VoiceParams::default() }, sub: None };
    // Kick range is 24-55; a custom voice must keep note 60 intact.
    let mut kit = Kit { grid: [3, 4], pads: vec![Pad { instrument: InstrumentId::Kick, note: 60, tweaks: Tweaks::default(), voice: Some(voice), sound: None }; 12] };
    let mut warnings = Vec::new();
    sanitize_kit(&mut kit, &mut warnings);
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
    assert_eq!(kit.pads[0].note, 60);
    assert!(check_pad_strict("custom", &kit.pads[0]).is_empty());
    // ...while a classic pad still clamps.
    let mut kit = Kit { grid: [3, 4], pads: vec![Pad { instrument: InstrumentId::Kick, note: 60, tweaks: Tweaks::default(), voice: None, sound: None }; 12] };
    sanitize_kit(&mut kit, &mut warnings);
    assert_eq!(kit.pads[0].note, 55);
}

#[test]
fn corrupt_inputs_never_panic() {
    let mut state: u64 = 0x12345678;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) as u8
    };
    let valid = serde_json::to_vec(&MelodyFile { format: FORMAT_MELODY.to_string(), version: FORMAT_VERSION, body: demo_body() }).unwrap();
    for round in 0..500 {
        let len = (next() as usize % 300) + 1;
        let mut bytes: Vec<u8> = (0..len).map(|_| next()).collect();
        if round % 3 == 0 {
            let cut = next() as usize % valid.len().max(1);
            bytes = valid[..cut].to_vec();
        }
        let _ = detect_format(&bytes);
        let _ = parse_melody_bytes(&bytes);
        let _ = parse_sound_bytes(&bytes);
        let _ = parse_bundle_bytes(&bytes);
        let _ = serde_json::from_slice::<ConfigFile>(&bytes);
    }
}
