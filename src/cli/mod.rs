pub mod client;
pub mod exchange;

use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "not", version, about = "Sound notifications for AI agents: short notification sounds for progress updates")]
pub struct Cli {
    /// Command or melody names to play.
    #[arg(value_name = "NAME")]
    pub names: Vec<String>,
    /// Repeat count for this call (1-10).
    #[arg(long)]
    pub repeat: Option<u32>,
    /// Gap between repeats in ms for this call (0-5000).
    #[arg(long)]
    pub gap: Option<u32>,
    /// Volume for this call (0-1).
    #[arg(long)]
    pub volume: Option<f32>,
    /// Wait until the entry has fully played.
    #[arg(long)]
    pub wait: bool,
    /// Clear the queue and silence the current sound.
    #[arg(long)]
    pub stop: bool,
    /// Run the terminal interface.
    #[arg(long)]
    pub tui: bool,
    /// Experimental DAW-style Create view (needs a 100x28 terminal).
    #[arg(long)]
    pub experimental_ui: bool,
    /// Render a melody to WAV without playing it.
    #[arg(long, value_name = "NAME")]
    pub render: Option<String>,
    /// Output file for --render and --export.
    #[arg(long, short = 'o', value_name = "FILE")]
    pub output: Option<PathBuf>,
    /// Export melodies to an exchange file (no names: all user melodies).
    #[arg(long, num_args = 0.., value_name = "NAME")]
    pub export: Option<Vec<String>>,
    /// Import an exchange file (melody, sound or bundle).
    #[arg(long, value_name = "FILE")]
    pub import: Option<PathBuf>,
    /// Overwrite on name collisions during import.
    #[arg(long)]
    pub overwrite: bool,
    /// Use this data directory instead of the default.
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,
    /// Print resolved data paths and exit.
    #[arg(long)]
    pub config_path: bool,
    /// List commands as JSON and exit.
    #[arg(long)]
    pub list_json: bool,
    /// Run as the background daemon (internal).
    #[arg(long, hide = true)]
    pub daemon: bool,
}

pub fn run_cli() -> i32 {
    match Cli::try_parse() {
        Ok(cli) => run(&cli),
        Err(error) => {
            use clap::error::ErrorKind::*;
            match error.kind() {
                DisplayHelp | DisplayVersion => {
                    let _ = error.print();
                    0
                }
                _ => {
                    let _ = error.print();
                    1
                }
            }
        }
    }
}

pub fn run(cli: &Cli) -> i32 {
    let data_dir = crate::model::data_dir(cli.data_dir.as_deref());

    if cli.daemon {
        return crate::daemon::run(&data_dir);
    }

    if cli.config_path {
        println!("data_dir: {}", data_dir.display());
        println!("config: {}", data_dir.join(crate::model::CONFIG_NAME).display());
        println!("socket: {}", crate::model::socket_path(&data_dir).display());
        return 0;
    }

    if let Some(name) = &cli.render {
        return render_command(&data_dir, name, cli.output.as_deref());
    }

    if cli.export.is_some() || cli.import.is_some() {
        return exchange::run(&data_dir, cli);
    }

    if cli.tui {
        #[cfg(feature = "tui")]
        return crate::tui::run(&data_dir, cli.experimental_ui);
        #[cfg(not(feature = "tui"))]
        {
            eprintln!("this build has no TUI (reinstall with default features)");
            return 1;
        }
    }

    if let Some(repeat) = cli.repeat
        && !(1..=10).contains(&repeat)
    {
        eprintln!("--repeat must be 1-10");
        return 1;
    }
    if let Some(gap) = cli.gap
        && gap > 5000
    {
        eprintln!("--gap must be 0-5000");
        return 1;
    }
    if let Some(volume) = cli.volume
        && !(0.0..=1.0).contains(&volume)
    {
        eprintln!("--volume must be 0-1");
        return 1;
    }

    if cli.names.is_empty() {
        if cli.stop {
            return stop_command(&data_dir);
        }
        return list_command(&data_dir, cli.list_json);
    }

    if cli.stop {
        let code = stop_command(&data_dir);
        if code != 0 {
            return code;
        }
    }
    play_command(&data_dir, cli)
}

fn list_command(data_dir: &std::path::Path, json: bool) -> i32 {
    match client::list_commands(data_dir) {
        Ok((infos, warnings)) => {
            for warning in warnings {
                eprintln!("warning: {warning}");
            }
            if json {
                let items: Vec<serde_json::Value> = infos.iter().map(|info| serde_json::json!({"command": info.name, "melody": info.melody, "description": info.description, "broken": info.broken.is_some()})).collect();
                println!("{}", serde_json::to_string(&items).unwrap_or_default());
            } else {
                for info in &infos {
                    if let Some(missing) = &info.broken {
                        println!("{} – [missing melody '{missing}']", info.name);
                    } else {
                        println!("{}", info.name);
                    }
                }
            }
            0
        }
        Err(error) => {
            let code = match &error {
                crate::model::DataError::CorruptConfig { .. } | crate::model::DataError::UnsupportedConfigVersion { .. } => 3,
                _ => 1,
            };
            eprintln!("{error}");
            code
        }
    }
}

fn stop_command(data_dir: &std::path::Path) -> i32 {
    match client::DaemonClient::connect(data_dir) {
        Ok(mut daemon) => {
            let _ = daemon.request(crate::daemon::RequestBody::Stop);
            0
        }
        Err(_) => 0,
    }
}

fn play_command(data_dir: &std::path::Path, cli: &Cli) -> i32 {
    let mut daemon = match client::ensure_daemon(data_dir) {
        Ok(daemon) => daemon,
        Err(_) => {
            eprintln!("audio device unavailable");
            return 2;
        }
    };
    let mut exit = 0;
    for name in &cli.names {
        let body = crate::daemon::RequestBody::Play { name: name.clone(), repeat: cli.repeat, gap_ms: cli.gap, volume: cli.volume, wait: cli.wait };
        let response = match daemon.request(body) {
            Ok(response) => response,
            Err(error) => {
                eprintln!("daemon disconnected: {error}");
                return 1;
            }
        };
        if response.ok {
            if cli.wait
                && let Err(error) = daemon.read_finished()
            {
                eprintln!("daemon disconnected: {error}");
                return 1;
            }
            continue;
        }
        match response.error.as_deref() {
            Some("unknown_command") => {
                let available = response.available.unwrap_or_default().join(", ");
                eprintln!("unknown command or melody '{name}'. available: {available}");
                exit = 1;
            }
            Some("queue_full") => {
                eprintln!("warning: queue is full, sound skipped");
            }
            Some("corrupt_config") => {
                eprintln!("{}", response.message.unwrap_or_else(|| "config is corrupt".to_string()));
                return 3;
            }
            _ => {
                eprintln!("{}", response.message.unwrap_or_else(|| "play failed".to_string()));
                exit = 1;
            }
        }
    }
    exit
}

fn render_command(data_dir: &std::path::Path, name: &str, output: Option<&std::path::Path>) -> i32 {
    let Some(output) = output else {
        eprintln!("missing -o FILE for --render");
        return 1;
    };
    let factory = crate::model::Factory::embedded();
    let body = if std::path::Path::new(name).is_file() {
        let bytes = match std::fs::read(name) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("cannot read '{name}': {error}");
                return 1;
            }
        };
        match crate::model::parse_melody_bytes(&bytes) {
            Ok((body, warnings)) => {
                for warning in warnings {
                    eprintln!("warning: {warning}");
                }
                body
            }
            Err(error) => {
                eprintln!("cannot import '{name}': {error}");
                return 1;
            }
        }
    } else {
        match crate::model::resolve_melody(data_dir, name, &factory) {
            Ok((body, warnings)) => {
                for warning in warnings {
                    eprintln!("warning: {warning}");
                }
                body
            }
            Err(crate::model::DataError::MelodyNotFound { .. }) => {
                eprintln!("unknown command or melody '{name}'");
                return 1;
            }
            Err(error) => {
                eprintln!("cannot load '{name}': {error}");
                return 1;
            }
        }
    };
    let samples = crate::engine::render_melody(&body, crate::engine::RENDER_RATE);
    if let Err(error) = crate::engine::write_wav_16(output, &samples, crate::engine::RENDER_RATE) {
        eprintln!("cannot write '{}': {error}", output.display());
        return 1;
    }
    0
}
