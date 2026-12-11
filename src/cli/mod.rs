use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "not", version, about = "Short notification sounds for humans and agents")]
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
    /// Render a melody to WAV without playing it.
    #[arg(long, value_name = "NAME")]
    pub render: Option<String>,
    /// Output file for --render and --export.
    #[arg(long, short = 'o', value_name = "FILE")]
    pub output: Option<PathBuf>,
    /// Export melodies to an exchange file (no names: all user melodies).
    #[arg(long, num_args = 0.., value_name = "NAME")]
    pub export: Option<Vec<String>>,
    /// Import an exchange file (melody, sound, preset or bundle).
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

pub fn run(cli: &Cli) -> i32 {
    let data_dir = crate::model::data_dir(cli.data_dir.as_deref());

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
        eprintln!("import and export arrive in stage 5");
        return 1;
    }

    if cli.tui {
        eprintln!("the TUI arrives in stage 3");
        return 1;
    }

    eprintln!("listing and playback need the daemon (stage 2)");
    1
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
            Err(e) => {
                eprintln!("cannot read '{name}': {e}");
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
            Err(e) => {
                eprintln!("cannot import '{name}': {e}");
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
            Err(e) => {
                eprintln!("cannot load '{name}': {e}");
                return 1;
            }
        }
    };
    let samples = crate::engine::render_melody(&body, crate::engine::RENDER_RATE);
    if let Err(e) = crate::engine::write_wav_16(output, &samples, crate::engine::RENDER_RATE) {
        eprintln!("cannot write '{}': {e}", output.display());
        return 1;
    }
    0
}
