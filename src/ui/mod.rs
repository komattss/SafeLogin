//! Helper tampilan terminal: banner, menu, warna opsional, dan input.
//!
//! Warna ANSI hanya diaktifkan pada terminal interaktif yang mendukungnya dan
//! tidak ketika variabel lingkungan `NO_COLOR` diisi. Pada input non-terminal
//! (pipa/redirection), `read_secret` membaca baris dari stdin tanpa masking
//! karena tidak ada terminal yang menampilkan input.

use std::io::{self, IsTerminal, Write};
use std::sync::OnceLock;

const RESET: &str = "\x1b[0m";
const BOLD_CYAN: &str = "\x1b[1;36m";
const CYAN: &str = "\x1b[36m";
const BOLD_GREEN: &str = "\x1b[1;32m";
const BOLD_YELLOW: &str = "\x1b[1;33m";
const BOLD_RED: &str = "\x1b[1;31m";
const DIM: &str = "\x1b[2m";

fn colors_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();

    *ENABLED.get_or_init(|| {
        if std::env::var_os("NO_COLOR").is_some() {
            return false;
        }
        if !io::stdout().is_terminal() {
            return false;
        }

        #[cfg(windows)]
        {
            // Terminal lama Windows belum tentu memahami escape ANSI.
            const VT_CAPABLE_ENV: [&str; 5] = [
                "WT_SESSION",
                "TERM",
                "TERM_PROGRAM",
                "ANSICON",
                "ConEmuANSI",
            ];
            if !VT_CAPABLE_ENV
                .iter()
                .any(|name| std::env::var_os(name).is_some())
            {
                return false;
            }
        }

        true
    })
}

fn styled(code: &str, text: &str) -> String {
    if colors_enabled() {
        format!("{code}{text}{RESET}")
    } else {
        text.to_string()
    }
}

fn bold_cyan(text: &str) -> String {
    styled(BOLD_CYAN, text)
}

fn cyan(text: &str) -> String {
    styled(CYAN, text)
}

fn bold_green(text: &str) -> String {
    styled(BOLD_GREEN, text)
}

fn bold_yellow(text: &str) -> String {
    styled(BOLD_YELLOW, text)
}

fn bold_red(text: &str) -> String {
    styled(BOLD_RED, text)
}

fn dim(text: &str) -> String {
    styled(DIM, text)
}

/// Membersihkan layar hanya ketika tampilan interaktif berwarna aktif.
pub fn clear_screen() {
    if colors_enabled() {
        print!("\x1b[2J\x1b[H");
        let _ = io::stdout().flush();
    }
}

/// Menampilkan banner aplikasi dengan subjudul opsional.
pub fn banner(subtitle: &str) {
    let border = "═".repeat(64);
    println!();
    println!("{}", bold_cyan(&format!("╔{border}╗")));
    println!("{}", bold_cyan(&format!("║{:^64}║", "SAFELOGIN KAMPUS")));
    println!("{}", cyan(&format!("║{:^64}║", subtitle)));
    println!("{}", bold_cyan(&format!("╚{border}╝")));
}

/// Menampilkan judul bagian.
pub fn section(title: &str) {
    println!("\n{}", bold_cyan(&format!("── {title} ──")));
}

/// Menampilkan daftar menu berbentuk `[1] Label`.
pub fn menu(items: &[(&str, &str)]) {
    for (key, label) in items {
        println!("  {} {}", bold_cyan(&format!("[{key}]")), label);
    }
    println!();
}

/// Menampilkan baris `label : value`.
pub fn field(label: &str, value: &str) {
    println!("  {} : {}", dim(&format!("{label:<16}")), value);
}

pub fn info(message: &str) {
    println!("{} {}", bold_cyan("[INFO]"), message);
}

pub fn success(message: &str) {
    println!("{} {}", bold_green("[BERHASIL]"), message);
}

pub fn warning(message: &str) {
    println!("{} {}", bold_yellow("[PERINGATAN]"), message);
}

pub fn error(message: &str) {
    eprintln!("{} {}", bold_red("[GAGAL]"), message);
}

/// Membaca satu baris input (terlihat). Mengembalikan `None` saat EOF.
pub fn read_line(prompt: &str) -> io::Result<Option<String>> {
    print!("{prompt}");
    io::stdout().flush()?;

    let mut line = String::new();
    if io::stdin().read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(strip_line_ending(line)))
}

/// Membaca input rahasia tanpa menampilkannya pada terminal interaktif.
///
/// Jika stdin bukan terminal (misalnya input dialirkan dari pipe), baris dibaca
/// langsung dari stdin. Mengembalikan `None` saat EOF.
pub fn read_secret(prompt: &str) -> io::Result<Option<String>> {
    if io::stdin().is_terminal() {
        return rpassword::prompt_password(prompt).map(Some);
    }

    print!("{prompt}");
    io::stdout().flush()?;

    let mut line = String::new();
    if io::stdin().read_line(&mut line)? == 0 {
        return Ok(None);
    }
    Ok(Some(strip_line_ending(line)))
}

/// Menunggu pengguna menekan Enter.
pub fn pause() {
    print!("\n{}", dim("Tekan Enter untuk melanjutkan..."));
    let _ = io::stdout().flush();

    let mut line = String::new();
    let _ = io::stdin().read_line(&mut line);
}

fn strip_line_ending(mut line: String) -> String {
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    line
}
