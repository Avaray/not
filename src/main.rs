use clap::Parser;
use not::cli::{Cli, run};

fn main() {
    std::process::exit(run(&Cli::parse()));
}
