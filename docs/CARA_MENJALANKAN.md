# Cara Menjalankan SafeLogin Kampus

Panduan ini menjelaskan cara menyiapkan, membangun, dan menjalankan **SafeLogin Kampus** dari awal, termasuk lokasi database dan penanganan masalah umum. Panduan ini ditujukan untuk mahasiswa pemula.

> Kembali ke [README utama](../README.md) · Lihat juga [Panduan Penggunaan](PANDUAN_PENGGUNAAN.md)

---

## Ringkasan Cepat

Jika Rust sudah terpasang dan kamu berada di folder project:

```powershell
cd C:\SPACE\SafeLogin
cargo run --release
```

Atau jalankan executable yang sudah dibangun:

```powershell
.\target\release\safelogin.exe
```

Saat pertama dijalankan, aplikasi otomatis membuat database `safelogin.db` di folder aktif dan menampilkan menu utama.

Tersedia juga mode non-interaktif:

```powershell
.\target\release\safelogin.exe --benchmark   # benchmark kinerja, tanpa membuka database
.\target\release\safelogin.exe --help        # bantuan singkat
.\target\release\safelogin.exe --version     # versi aplikasi
```

---

## 1. Prasyarat

### a. Rust dan Cargo

SafeLogin Kampus membutuhkan **Rust stable** dan **Cargo**.

1. Install Rust melalui <https://rustup.rs> jika belum ada.
2. Tutup dan buka lagi terminal.
3. Periksa instalasi:

```bash
rustc --version
cargo --version
```

Contoh output yang benar (versi bisa berbeda):

```text
rustc 1.100.1 (...)
cargo 1.100.1 (...)
```

### b. C Compiler / Linker

Aplikasi memakai `rusqlite` dengan fitur `bundled`, sehingga kode C SQLite ikut dikompilasi saat build. Karena itu dibutuhkan compiler C/linker:

| Platform | Yang perlu dipasang |
|---|---|
| Windows | **Visual Studio Build Tools** dengan workload **Desktop development with C++** (toolchain `stable-x86_64-pc-windows-msvc`) |
| Linux (Debian/Ubuntu) | `sudo apt install build-essential` |
| macOS | `xcode-select --install` |

> **Alternatif di Windows tanpa MSVC:** pasang toolchain Rust GNU dan compiler MinGW-w64 (misalnya LLVM-MinGW), lalu jalankan `cargo` dengan toolchain tersebut:
>
> ```powershell
> rustup target add x86_64-pc-windows-gnu
> rustup toolchain install stable-x86_64-pc-windows-gnu --component rustfmt,clippy
> cargo +stable-x86_64-pc-windows-gnu build --release
> ```
>
> Jika memakai toolchain GNU, pastikan `gcc`/`clang` dari MinGW-w64 ada di `PATH` dan linker `ld`/`dlltool` dapat menemukan `libgcc.a`. Pada lingkungan pengembangan project ini, verifikasi dilakukan dengan kombinasi tersebut (lihat [Bukti Pengujian](BUKTI_PENGUJIAN.md)).

> Jika kamu hanya ingin menjalankan file `target\release\safelogin.exe` yang sudah jadi, Rust dan C compiler tidak diperlukan.

### c. Koneksi Internet

Internet hanya dibutuhkan **saat build pertama** untuk mengunduh crate dari crates.io. Setelah build selesai, seluruh fitur aplikasi berjalan **offline**.

---

## 2. Menjalankan dari Source Code

### Langkah 1 — Buka terminal di folder project

**Windows PowerShell**

```powershell
cd C:\SPACE\SafeLogin
```

**Linux / macOS**

```bash
cd /path/ke/SafeLogin
```

Pastikan folder tersebut berisi `Cargo.toml`.

### Langkah 2 — Jalankan aplikasi

Untuk mencoba cepat:

```bash
cargo run
```

Untuk performa terbaik (Argon2id dan hashing file jauh lebih cepat):

```bash
cargo run --release
```

Build pertama bisa memakan waktu beberapa puluh detik sampai beberapa menit karena Cargo mengunduh dan mengompilasi dependency, termasuk SQLite. Build berikutnya akan jauh lebih cepat.

### Langkah 3 — Gunakan menu

Jika berhasil, akan muncul tampilan seperti ini:

```text
╔════════════════════════════════════════════════════════════════╗
║                        SAFELOGIN KAMPUS                        ║
║            Autentikasi & Alat Kriptografi - Offline            ║
╚════════════════════════════════════════════════════════════════╝

── Menu Utama ──
[INFO] Status: Belum login
  [1] Registrasi
  [2] Login
  [3] Help & About
  [4] Keluar

Pilih menu (1-4):
```

Ketik angka pilihan lalu tekan **Enter**. Langkah penggunaan lengkap ada di [Panduan Penggunaan](PANDUAN_PENGGUNAAN.md).

---

## 3. Build Release dan Menjalankan Executable

Build versi release:

```bash
cargo build --release
```

Lokasi executable:

| Platform | Lokasi |
|---|---|
| Windows | `target\release\safelogin.exe` |
| Linux / macOS | `target/release/safelogin` |

Cara menjalankan dari root project:

**Windows PowerShell**

```powershell
.\target\release\safelogin.exe
```

**Windows Command Prompt (cmd)**

```bat
target\release\safelogin.exe
```

**Linux / macOS**

```bash
./target/release/safelogin
```

> Catatan PowerShell: jika `cargo` memunculkan pesan `running scripts is disabled on this system`, jalankan `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass` di jendela PowerShell tersebut, lalu ulangi perintah `cargo`. Ini pengaturan PowerShell, bukan error project.

---

## 3a. Flag CLI dan Benchmark Kinerja

SafeLogin Kampus menerima argumen berikut:

| Perintah | Fungsi | Exit code |
|---|---|---|
| `safelogin` (tanpa argumen) | Menjalankan aplikasi interaktif dan membuka database | `0` saat keluar normal |
| `safelogin --benchmark` | Menjalankan benchmark kinerja non-interaktif **tanpa membuka database** | `0` |
| `safelogin --help` atau `-h` | Menampilkan cara pakai | `0` |
| `safelogin --version` atau `-V` | Menampilkan versi (`safelogin 1.0.0 (SafeLogin Kampus)`) | `0` |
| Argumen lain / lebih dari satu argumen | Pesan error + bantuan singkat | `2` |

Contoh menjalankan benchmark dengan build release:

```powershell
.\target\release\safelogin.exe --benchmark
```

Perkiraan waktu: beberapa detik (Argon2id adalah fungsi memory-hard yang sengaja lambat). Output menampilkan 8 operasi: Argon2id hash/verifikasi, SHA-256 teks, SHA-256 file streaming, HMAC-SHA-256 generate/verifikasi, dan Vigenère enkripsi/dekripsi, lengkap dengan ukuran data, jumlah iterasi, rata-rata, median, dan throughput.

- Benchmark menulis file sementara di folder temp sistem dan menghapusnya setelah selesai.
- Benchmark tidak memerlukan akun dan tidak menyentuh `safelogin.db`.
- Hasil aktual pada lingkungan pengembangan tersimpan di [docs/bukti/benchmark_release.txt](bukti/benchmark_release.txt).

---

## 4. Lokasi Database

### Default

Database SQLite bernama **`safelogin.db`** dibuat otomatis di **folder aktif (current working directory)** saat aplikasi dijalankan, bukan di folder executable.

Contoh:

- Jika menjalankan `cargo run --release` dari `C:\SPACE\SafeLogin`, database ada di:
  `C:\SPACE\SafeLogin\safelogin.db`
- Jika menjalankan `.\target\release\safelogin.exe` dari `C:\SPACE\SafeLogin`, database ada di:
  `C:\SPACE\SafeLogin\safelogin.db`
- Jika menjalankan executable dari folder lain, database dibuat di folder lain tersebut.

Cek file database:

**Windows PowerShell**

```powershell
Get-Item .\safelogin.db
```

**Linux / macOS**

```bash
ls -l safelogin.db
```

### Mengubah lokasi database

Gunakan environment variable `SAFELOGIN_DB_PATH`.

**Windows PowerShell**

```powershell
$env:SAFELOGIN_DB_PATH = "C:\data\safelogin.db"
.\target\release\safelogin.exe
```

**Linux / macOS**

```bash
SAFELOGIN_DB_PATH="$HOME/data/safelogin.db" ./target/release/safelogin
```

Jika variabel tidak diisi atau kosong, aplikasi kembali memakai `safelogin.db`.

### Mengulang demo dari awal

Tutup aplikasi terlebih dahulu, lalu hapus file database. Saat dijalankan lagi, skema dan akun akan dibuat dari nol.

```powershell
# Windows PowerShell
Remove-Item .\safelogin.db
```

```bash
# Linux / macOS
rm -f safelogin.db
```

> Menghapus database berarti menghapus semua akun dan riwayat aktivitas secara permanen. File `*.db` sudah masuk `.gitignore`.

> **Keamanan:** database SQLite **tidak dienkripsi**. Jangan menganggap file `safelogin.db` aman hanya karena password akun di-hash.

---

## 5. Uji Cepat Setelah Aplikasi Berjalan

Untuk memastikan aplikasi berfungsi:

1. Pilih **1. Registrasi**.
   - Username: `budi_01`
   - Password: `Rahasia123`
   - Konfirmasi password: `Rahasia123`
2. Pilih **2. Login** dengan username `budi_01` dan password `Rahasia123`.
3. Pilih **1. Account Management → 1. Lihat Profil**.
4. Pilih **4. Kembali**, lalu **4. Logout**.
5. Pilih **4. Keluar**.

Jika langkah di atas berhasil tanpa error, instalasi sudah benar.

---

## 6. Warna dan Input Tersembunyi

- **Warna ANSI** aktif otomatis di terminal yang mendukung (Windows Terminal, PowerShell 7, terminal Linux/macOS). Jika terminal belum mendukung, aplikasi tampil polos tanpa karakter aneh.
- Untuk menonaktifkan warna:

  **Windows PowerShell**

  ```powershell
  $env:NO_COLOR = "1"
  .\target\release\safelogin.exe
  ```

  **Linux / macOS**

  ```bash
  NO_COLOR=1 ./target/release/safelogin
  ```

- **Password, secret key HMAC, dan kunci Vigenère** tidak ditampilkan saat diketik di terminal interaktif. Ketik seperti biasa lalu tekan Enter.
- **Ciphertext** untuk enkripsi/dekripsi maupun kriptanalisis tetap terlihat saat diketik.
- Jika input dialirkan lewat pipe/file (misalnya untuk pengujian otomatis), aplikasi membaca stdin apa adanya karena tidak ada terminal yang menampilkan input.

---

## 7. Troubleshooting

| Gejala | Penyebab umum | Solusi |
|---|---|---|
| `'cargo' is not recognized` / `cargo: command not found` | Rust belum terpasang atau `PATH` belum diperbarui | Install Rust dari <https://rustup.rs>, buka terminal baru, cek `cargo --version`. |
| `linker 'link.exe' not found` atau error `cc` | Build Tools / compiler C belum terpasang | Pasang Visual Studio Build Tools dengan workload **Desktop development with C++** (Windows), `build-essential` (Linux), atau Xcode Command Line Tools (macOS), lalu buka terminal baru. Alternatif di Windows: gunakan toolchain `stable-x86_64-pc-windows-gnu` dengan compiler MinGW-w64 (lihat bagian Prasyarat). |
| Error linker GNU seperti `cannot find -lgcc` / `ld: cannot find -lgcc_eh` | Toolchain GNU belum menemukan `libgcc.a`/`libgcc_eh.a` dari LLVM-MinGW | Pastikan folder `bin` LLVM-MinGW ada di `PATH`, atau tambahkan `RUSTFLAGS="-L native=<folder library>"` yang berisi `libgcc.a` dan `libgcc_eh.a` (pada LLVM-MinGW: `x86_64-w64-mingw32\lib`). |
| Gagal mengunduh crate / `failed to download` | Tidak ada internet saat build pertama | Sambungkan internet, jalankan `cargo build --release`, setelah itu aplikasi bisa offline. |
| `running scripts is disabled` saat menjalankan `cargo` di PowerShell | Execution policy PowerShell | Jalankan `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass`, lalu ulangi perintah. |
| Tampilan polos atau ada karakter aneh | Terminal lama tidak mendukung ANSI/Unicode penuh | Gunakan **Windows Terminal** atau PowerShell 7. Warna bisa dinonaktifkan dengan `NO_COLOR=1`. |
| File database tidak ditemukan di folder project | Aplikasi dijalankan dari folder aktif yang berbeda | Cari `safelogin.db` di folder tempat perintah dijalankan, atau set `SAFELOGIN_DB_PATH` ke path absolut. |
| `database is locked` | File database sedang dibuka proses lain | Tutup aplikasi atau proses lain yang memakai file database yang sama. |
| Password lupa | Tidak ada fitur reset password | Hapus database demo, lalu registrasi ulang. |
| `cargo test` lambat | Test Argon2id memang memakai memori dan waktu nyata | Tunggu proses selesai; ini normal (sekitar 3–10 detik tergantung perangkat). |
| `Kriptanalisis gagal: Ciphertext terlalu pendek...` | Ciphertext memiliki kurang dari 50 huruf alfabet | Gunakan ciphertext minimal 50 huruf; disarankan 200 huruf atau lebih. |
| `[GAGAL] Argumen tidak dikenal` saat menjalankan exe | Typo flag atau argumen tidak didukung | Gunakan `--benchmark`, `--help`, atau `--version`; jalankan tanpa argumen untuk mode interaktif. |

---

## 8. Perintah Pemeriksaan untuk Pengembang

Jalankan dari root project:

```bash
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
.\target\release\safelogin.exe --benchmark
```

Hasil yang diharapkan pada versi ini:

- `cargo fmt --all -- --check` selesai tanpa error.
- `cargo clippy --all-targets --all-features -- -D warnings` selesai tanpa warning.
- `cargo test` menjalankan **39 test** dan semuanya lulus: 9 unit test + 30 integration test (9 test `auth_database` + 21 test `crypto`).
- `cargo build --release` menghasilkan executable di `target/release/`.
- `--benchmark` selesai dengan exit code `0` dan menampilkan 8 baris operasi.

Output aktual verifikasi terbaru tersimpan di folder [`docs/bukti/`](bukti/) dan dirangkum di [Bukti Pengujian](BUKTI_PENGUJIAN.md). Untuk smoke test tanpa menyentuh database milikmu, gunakan database sementara:

```powershell
$env:SAFELOGIN_DB_PATH = "$env:TEMP\safelogin_smoke.db"
Remove-Item -Force -ErrorAction SilentlyContinue $env:SAFELOGIN_DB_PATH
.\target\release\safelogin.exe
Remove-Item Env:\SAFELOGIN_DB_PATH
```

---

## Langkah Berikutnya

- Pelajari setiap menu di [Panduan Penggunaan](PANDUAN_PENGGUNAAN.md).
- Ikuti skenario presentasi di [Skenario Demo Presentasi](DEMO_PRESENTASI.md).
- Lihat [Bukti Pengujian](BUKTI_PENGUJIAN.md), [Diagram Alur](DIAGRAM_ALUR.md), [Skrip Video Demo](SKRIP_VIDEO_DEMO.md), dan [Checklist Lampiran](CHECKLIST_LAMPIRAN.md).
- Baca penjelasan algoritma, skema database, dan keterbatasan keamanan di [README utama](../README.md).
