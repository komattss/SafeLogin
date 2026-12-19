# Checklist Lampiran dan Kelengkapan Tugas Akhir

Dokumen ini memisahkan **yang sudah tersedia di repository** dan **yang masih harus dilengkapi manual** oleh mahasiswa sebelum laporan/video dikumpulkan. Centang item yang sudah selesai.

> Kembali ke [README utama](../README.md) · Lihat [Bukti Pengujian](BUKTI_PENGUJIAN.md) · [Skrip Video Demo](SKRIP_VIDEO_DEMO.md) · [Pertanyaan Dosen](PERTANYAAN_DOSEN.md)

---

## 1. Sudah Tersedia di Repository

### Aplikasi dan Source Code

- [x] Versi aplikasi tetap `1.0.0` (`Cargo.toml`, `--version`, banner, Help & About).
- [x] Autentikasi multi-user: registrasi, login, logout, Activity History terisolasi per pengguna.
- [x] Account Management: lihat profil, ubah username, ubah password.
- [x] Argon2id: hash password dan verifikasi.
- [x] SHA-256: hash teks dan hash file streaming 64 KiB.
- [x] HMAC-SHA-256: generate dan verifikasi constant-time.
- [x] Vigenère Cipher: enkripsi, dekripsi, dan **kriptanalisis otomatis** (full Rust).
- [x] Label UI `Vigenere` (ASCII) di seluruh aplikasi; dokumen memakai `Vigenère` dengan catatan penulisan.
- [x] Benchmark `safelogin --benchmark` non-interaktif, tanpa membuka database, tanpa dependency baru.
- [x] Flag `--help`/`-h` dan `--version`/`-V`; argumen tidak dikenal keluar dengan kode `2`.
- [x] Activity History mencatat verifikasi HMAC `VALID` maupun `TIDAK VALID` (selama format input valid), dan kriptanalisis yang berhasil.
- [x] Label Aktivitas `Alat kriptografi: Vigenere Cipher (kriptanalisis)` dan penjelasan di Help & About.
- [x] Tidak ada dependency crate baru di `Cargo.toml`.

### Dokumentasi

- [x] [README.md](../README.md) — fitur, algoritma, benchmark, struktur project, pengujian, keterbatasan, troubleshooting.
- [x] [docs/CARA_MENJALANKAN.md](CARA_MENJALANKAN.md) — prasyarat, build, flag CLI, benchmark, database, troubleshooting.
- [x] [docs/PANDUAN_PENGGUNAAN.md](PANDUAN_PENGGUNAAN.md) — panduan semua menu, kriptanalisis, validasi, label aktivitas.
- [x] [docs/DEMO_PRESENTASI.md](DEMO_PRESENTASI.md) — skenario demo 10–15 menit, lembar jawaban, tanya-jawab.
- [x] [docs/PERTANYAAN_DOSEN.md](PERTANYAAN_DOSEN.md) — bank pertanyaan dosen dan jawaban berbasis implementasi aktual, rumus, serta rujukan kode.
- [x] [docs/BUKTI_PENGUJIAN.md](BUKTI_PENGUJIAN.md) — ringkasan verifikasi aktual dan tautan log.
- [x] [docs/DIAGRAM_ALUR.md](DIAGRAM_ALUR.md) — diagram Mermaid alur CLI, autentikasi, kriptografi, kriptanalisis, benchmark, ER database.
- [x] [docs/SKRIP_VIDEO_DEMO.md](SKRIP_VIDEO_DEMO.md) — naskah dan timeline video 3–5 menit.
- [x] `docs/bukti/cargo_test.txt` — log `cargo test` (39 passed, 0 failed).
- [x] `docs/bukti/cargo_clippy.txt` — log clippy tanpa warning.
- [x] `docs/bukti/cargo_build_release.txt` — log build release.
- [x] `docs/bukti/benchmark_release.txt` — output benchmark release 8 operasi.
- [x] `docs/bukti/cli_flags.txt` — bukti `--help`, `--version`, argumen tidak dikenal/dua argumen, benchmark tanpa DB.
- [x] `docs/bukti/smoke_test.txt` — ringkasan smoke test end-to-end dengan database sementara.

### Verifikasi Otomatis

- [x] `cargo fmt --all` dan `cargo fmt --all -- --check` — exit `0`.
- [x] `cargo clippy --all-targets --all-features -- -D warnings` — exit `0`, tanpa warning.
- [x] `cargo test` — 39 passed, 0 failed (9 unit + 9 auth_database + 21 crypto).
- [x] `cargo build --release` — exit `0`.
- [x] `safelogin --benchmark` — exit `0`, 8 baris operasi.
- [x] Smoke test dengan `SAFELOGIN_DB_PATH` ke file sementara — exit `0`; `safelogin.db` milik pengguna tidak berubah.

---

## 2. Perlu Dilengkapi Manual oleh Mahasiswa

Item berikut tidak bisa dibuat otomatis dan harus diisi/dikerjakan sendiri. Ganti placeholder dengan data yang benar.

### Data Pribadi dan Administrasi

- [ ] Nama lengkap: `[ISI NAMA]`
- [ ] NIM: `[ISI NIM]`
- [ ] Program studi / kelas: `[ISI]`
- [ ] Nama dosen pengampu: `[ISI]`
- [ ] Mata kuliah / semester / tahun: `[ISI]`
- [ ] Judul laporan final: `[ISI]`
- [ ] Kontribusi (misalnya "penulis kode, penguji, penyusun laporan"): `[ISI]`
- [ ] Pernyataan penggunaan AI (jika diwajibkan naskah): `[ISI]`

### Tangkapan Layar (Screenshot)

Rekomendasi minimal 8–12 tangkapan layar:

- [ ] Menu Utama (belum login).
- [ ] Registrasi berhasil.
- [ ] Menu Pengguna setelah login.
- [ ] Account Management → Lihat Profil.
- [ ] Argon2id hash dan verifikasi `COCOK`.
- [ ] SHA-256 hash teks `abc` dan hash file `contoh.txt`.
- [ ] HMAC-SHA-256 generate dan verifikasi `HMAC VALID` (opsional: `HMAC TIDAK VALID`).
- [ ] Vigenère enkripsi dan dekripsi `Lxfopv ef rnhr!` ↔ `Attack at dawn!`.
- [ ] Kriptanalisis ciphertext: kunci `KRIPTOGRAFI`, panjang 11, model `Inggris`, plaintext.
- [ ] Activity History `budi_01` (menunjukkan log HMAC valid + tidak valid dan log kriptanalisis).
- [ ] Activity History `siti_02` (hanya 2 aktivitas) sebagai bukti isolasi.
- [ ] Benchmark `safelogin --benchmark`.
- [ ] Help & About (opsional).

> Simpan screenshot di folder terpisah, misalnya `laporan/gambar/`, dan beri nama nomor gambar sesuai laporan. Jangan memakai `safelogin.db` milik pribadi untuk demo; gunakan database demo.

### Video Demonstrasi

- [ ] Rekam video mengikuti [Skrip Video Demo](SKRIP_VIDEO_DEMO.md).
- [ ] Simpan sebagai `video_demo_safelogin.mp4` atau unggah ke YouTube/Drive.
- [ ] Tautan video: `[ISI TAUTAN]`.
- [ ] Durasi akhir: `[ISI, target 3–5 menit]`.

### Laporan dan Lampiran Naskah

- [ ] Cantumkan versi crate exact dan jumlah test final (39) di bab implementasi/pengujian (datanya ada di README dan [Bukti Pengujian](BUKTI_PENGUJIAN.md)).
- [ ] Tempel/sematkan diagram dari [Diagram Alur](DIAGRAM_ALUR.md) (ekspor Mermaid ke PNG/SVG bila laporan membutuhkan gambar).
- [ ] Lampirkan tabel benchmark release dan jelaskan bahwa hasil bergantung pada perangkat keras.
- [ ] Lampirkan log `cargo test`, `cargo clippy`, dan `cargo build --release` atau tautkan dari `docs/bukti/`.
- [ ] Jelaskan wording bahwa verifikasi HMAC `TIDAK VALID` tetap tercatat di Activity History selama format input valid.
- [ ] Jelaskan keterbatasan kriptanalisis Vigenère (statistik, minimal 50 huruf, disarankan 200+, panjang kunci maksimal 20, tidak dijamin untuk teks acak/pendek).
- [ ] Cantumkan catatan lingkungan verifikasi (Windows x86_64, Rust 1.100.1, toolchain GNU + LLVM-MinGW karena mesin verifikasi tidak memiliki MSVC Build Tools).

### Lampiran B (B-01–B-12)

Judul dan format pastinya mengikuti naskah tugas akhir. Checklist generik berikut bisa dicentang setelah disesuaikan:

- [ ] B-01 — `[sesuaikan judul dengan naskah]`.
- [ ] B-02 — `[sesuaikan judul dengan naskah]`.
- [ ] B-03 — `[sesuaikan judul dengan naskah]`.
- [ ] B-04 — `[sesuaikan judul dengan naskah]`.
- [ ] B-05 — `[sesuaikan judul dengan naskah]`.
- [ ] B-06 — `[sesuaikan judul dengan naskah]`.
- [ ] B-07 — `[sesuaikan judul dengan naskah]`.
- [ ] B-08 — `[sesuaikan judul dengan naskah]`.
- [ ] B-09 — `[sesuaikan judul dengan naskah]`.
- [ ] B-10 — `[sesuaikan judul dengan naskah]`.
- [ ] B-11 — `[sesuaikan judul dengan naskah]`.
- [ ] B-12 — `[sesuaikan judul dengan naskah]`.

---

## 3. Sebelum Mengumpulkan

- [ ] `safelogin.db` berisi data pribadi/demo **tidak** ikut diunggah atau di-commit (file `*.db` sudah di `.gitignore`).
- [ ] `target/` tidak ikut diunggah (cukup source code + `Cargo.lock` + dokumentasi).
- [ ] Semua placeholder `[ISI ...]` di laporan sudah diganti.
- [ ] Nama file dan tautan video sudah benar dan bisa dibuka.
- [ ] Jalankan ulang `cargo test`, `cargo build --release`, dan `safelogin --benchmark` di mesin presentasi untuk memastikan hasil lokal.
- [ ] Baca ulang [Keterbatasan Keamanan](../README.md#keterbatasan-keamanan) dan pastikan laporan tidak mengklaim aplikasi ini aman untuk produksi.
