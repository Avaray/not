// Second binary with identical behavior. `not` is a builtin in the fish shell,
// so users of fish can use `notsound` instead.
fn main() {
    std::process::exit(not::cli::run_cli());
}
