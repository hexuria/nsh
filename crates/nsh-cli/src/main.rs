//! The `nsh` command line's binary entry point. Its command implementation
//! is the library, which embedding agent launchers call in process.

fn main() -> std::process::ExitCode {
    nsh_cli::main()
}
