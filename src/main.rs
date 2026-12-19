use std::process::ExitCode;

use safelogin_kampus::cli::{self, Command};
use safelogin_kampus::{benchmark, ui};

fn main() -> ExitCode {
    let mut args = std::env::args();
    let program = args.next().unwrap_or_else(|| "safelogin".to_string());

    match cli::parse_args(args) {
        Ok(Command::Interactive) => match safelogin_kampus::app::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                ui::error(&format!("Terjadi kesalahan: {error:#}"));
                ExitCode::FAILURE
            }
        },
        Ok(Command::Benchmark) => match benchmark::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                ui::error(&format!("Benchmark gagal: {error:#}"));
                ExitCode::FAILURE
            }
        },
        Ok(Command::Help) => {
            println!("{}", cli::usage(&program));
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("safelogin {} (SafeLogin Kampus)", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Err(message) => {
            ui::error(&message);
            eprintln!();
            eprintln!("{}", cli::usage(&program));
            ExitCode::from(2)
        }
    }
}
