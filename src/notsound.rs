// Second binary with identical behavior. `not` is a builtin in the fish shell,
// so users of fish can use `notsound` instead.
use clap::Parser;
use not::cli::{Cli, run};

fn main() {
    std::process::exit(run(&Cli::parse()));
}
