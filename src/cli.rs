//! Parsing argumen command line untuk binary `safelogin`.

/// Perintah yang didukung oleh binary `safelogin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Interactive,
    Benchmark,
    Help,
    Version,
}

/// Mengurai argumen (tanpa nama program) menjadi [`Command`].
pub fn parse_args<I, S>(args: I) -> Result<Command, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args
        .into_iter()
        .map(|argument| argument.as_ref().to_string())
        .collect();

    if args.is_empty() {
        return Ok(Command::Interactive);
    }

    if args.len() > 1 {
        return Err("Hanya satu argumen yang didukung. Gunakan --help untuk bantuan.".to_string());
    }

    match args[0].as_str() {
        "--benchmark" => Ok(Command::Benchmark),
        "--help" | "-h" => Ok(Command::Help),
        "--version" | "-V" => Ok(Command::Version),
        other => Err(format!(
            "Argumen tidak dikenal: '{other}'. Gunakan --help untuk bantuan."
        )),
    }
}

/// Teks bantuan yang ditampilkan oleh `--help`.
pub fn usage(program: &str) -> String {
    format!(
        "SafeLogin Kampus {version}\n\
         Aplikasi CLI autentikasi multi-user dan alat kriptografi (offline).\n\
         \n\
         Cara pakai:\n\
         \x20 {program}              Menjalankan aplikasi interaktif\n\
         \x20 {program} --benchmark  Menjalankan pengukuran kinerja\n\
         \x20 {program} --help       Menampilkan bantuan ini\n\
         \x20 {program} --version    Menampilkan versi aplikasi\n\
         \n\
         Variabel lingkungan:\n\
         \x20 SAFELOGIN_DB_PATH      Lokasi file database SQLite (default: safelogin.db)",
        version = env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_arguments_start_interactive_mode() {
        assert_eq!(
            parse_args(Vec::<String>::new()).unwrap(),
            Command::Interactive
        );
    }

    #[test]
    fn recognized_flags_map_to_commands() {
        assert_eq!(parse_args(["--benchmark"]).unwrap(), Command::Benchmark);
        assert_eq!(parse_args(["--help"]).unwrap(), Command::Help);
        assert_eq!(parse_args(["-h"]).unwrap(), Command::Help);
        assert_eq!(parse_args(["--version"]).unwrap(), Command::Version);
        assert_eq!(parse_args(["-V"]).unwrap(), Command::Version);
    }

    #[test]
    fn unknown_or_extra_arguments_are_rejected() {
        let unknown = parse_args(["--tidak-ada"]).unwrap_err();
        assert!(unknown.contains("tidak dikenal"));

        let extra = parse_args(["--benchmark", "--help"]).unwrap_err();
        assert!(extra.contains("satu argumen"));
    }

    #[test]
    fn usage_mentions_supported_flags() {
        let text = usage("safelogin");
        assert!(text.contains("--benchmark"));
        assert!(text.contains("--help"));
        assert!(text.contains("--version"));
        assert!(text.contains("SAFELOGIN_DB_PATH"));
    }
}
