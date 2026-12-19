# Bukti Pengujian SafeLogin Kampus

Dokumen ini merangkum verifikasi aktual yang dijalankan pada project **SafeLogin Kampus versi 1.0.0**. Semua log mentah tersimpan di folder [`docs/bukti/`](bukti/).

> Kembali ke [README utama](../README.md) · Lihat [Cara Menjalankan](CARA_MENJALANKAN.md) · [Checklist Lampiran](CHECKLIST_LAMPIRAN.md) · [Pertanyaan Dosen](PERTANYAAN_DOSEN.md)

---

## 1. Waktu dan Lingkungan Verifikasi

| Item | Nilai |
|---|---|
| Tanggal verifikasi | 18 Desember 2026 (waktu lokal, UTC+7) |
| Sistem operasi | Windows 11 Home Single Language, versi 10.0.26300, 64-bit (x86_64) |
| Prosesor | Intel Core i7-14650HX (16 core / 24 logical processor) |
| RAM | 15,71 GB |
| Rust | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| Cargo | `cargo 1.100.1 (3acc79c0c 2026-11-05)` |
| rustfmt | `rustfmt 1.11.0-stable (20ddd01716 2026-11-25)` |
| Clippy | `clippy 0.1.100 (20ddd01716 2026-11-25)` |
| Toolchain build | `stable-x86_64-pc-windows-gnu` dengan linker/compiler LLVM-MinGW 20261215 (MSVCRT, x86_64) |
| Profil benchmark | `release` |

> **Catatan lingkungan:** Mesin verifikasi tidak memiliki Visual Studio Build Tools / linker MSVC (`link.exe`), sehingga seluruh perintah verifikasi dijalankan memakai toolchain Rust GNU (`stable-x86_64-pc-windows-gnu`) dengan LLVM-MinGW. Kode project tidak bergantung pada toolchain tertentu; di mesin dengan Build Tools terpasang, toolchain default `stable-x86_64-pc-windows-msvc` dapat dipakai seperti biasa. Di workspace ini, `rustup override` diarahkan ke toolchain GNU agar `cargo test`/`cargo build` langsung berhasil. Fitur kriptanalisis dan benchmark tidak menambah dependency di `Cargo.toml`.

---

## 2. Ringkasan Hasil

| Pemeriksaan | Perintah | Hasil | Exit code | Bukti |
|---|---|---|---|---|
| Format | `cargo fmt --all` lalu `cargo fmt --all -- --check` | Tidak ada perubahan/error | `0` / `0` | Dijalankan langsung |
| Lint | `cargo clippy --all-targets --all-features -- -D warnings` | Tanpa warning | `0` | [`bukti/cargo_clippy.txt`](bukti/cargo_clippy.txt) |
| Test | `cargo test` | **39 passed, 0 failed** | `0` | [`bukti/cargo_test.txt`](bukti/cargo_test.txt) |
| Build release | `cargo build --release` | Berhasil, `target/release/safelogin.exe` terbentuk | `0` | [`bukti/cargo_build_release.txt`](bukti/cargo_build_release.txt) |
| Benchmark release | `target\release\safelogin.exe --benchmark` | 8 baris operasi tampil | `0` | [`bukti/benchmark_release.txt`](bukti/benchmark_release.txt) |
| Flag CLI | `--help`, `--version`, argumen tidak dikenal, dua argumen, benchmark tanpa DB | Sesuai spesifikasi | `0`, `0`, `2`, `2`, `0` | [`bukti/cli_flags.txt`](bukti/cli_flags.txt) |
| Smoke test end-to-end | `target\release\safelogin.exe` dengan stdin dialihkan dan `SAFELOGIN_DB_PATH` ke DB sementara | Alur registrasi–login–kriptografi–riwayat–logout berhasil | `0` | [`bukti/smoke_test.txt`](bukti/smoke_test.txt) |

---

## 3. Hasil `cargo test`

Total **39 test** lulus:

| Suite | Jumlah | Waktu | Isi utama |
|---|---:|---:|---|
| Unit test `src/lib.rs` | 9 | 0.00 s | 3 test statistik/format benchmark, 4 test parser CLI, 2 test vektor RFC 4231 HMAC di modul `crypto::hmac` |
| Unit test `src/main.rs` | 0 | 0.00 s | — |
| Integration test `tests/auth_database.rs` | 9 | 3.03 s | Registrasi, login, validasi, duplikasi username, ubah username/password, isolasi data, persistensi, hash password tersimpan aman |
| Integration test `tests/crypto.rs` | 21 | 1.71 s | 3 Argon2id, 4 SHA-256, 4 HMAC, 6 Vigenère enkripsi/dekripsi, 4 kriptanalisis Vigenère |
| Doc-test | 0 | 0.00 s | — |

Ringkasan baris hasil:

```text
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.03s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.71s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Test kriptanalisis Vigenère yang lulus:

- `vigenere_cryptanalysis_recovers_english_key_and_plaintext` — ciphertext bahasa Inggris, kunci `KRIPTOGRAFI`.
- `vigenere_cryptanalysis_recovers_indonesian_key_and_preserves_formatting` — ciphertext bahasa Indonesia, kunci `RAHASIA`, kapitalisasi dan tanda baca dipertahankan.
- `vigenere_cryptanalysis_accepts_lowercase_ciphertext_and_short_key` — ciphertext huruf kecil, kunci `KUNCI`.
- `vigenere_cryptanalysis_rejects_empty_and_short_text` — input kosong dan di bawah 50 huruf ditolak; batas tepat 50 huruf diterima.

Selama pengembangan, satu test sempat gagal: `argon2id_rejects_empty_and_invalid_input` karena hash Argon2id yang dipotong satu karakter ternyata masih diterima crate `argon2`. Perbaikannya: `verify_password` kini juga memeriksa panjang digest harus 32 byte dan mengembalikan `InvalidHash` untuk hash terpotong. Setelah perbaikan, seluruh 39 test lulus dua kali berturut-turut.

---

## 4. Hasil Benchmark Release

Output asli: [`bukti/benchmark_release.txt`](bukti/benchmark_release.txt).

```text
SafeLogin Kampus - Benchmark Kinerja
Versi        : 1.0.0
Profil build : release
Platform     : windows / x86_64
Metode       : rata-rata dan median per iterasi; throughput = total byte / total waktu.

  Operasi                          Ukuran     Iterasi   Rata-rata (ms)   Median (ms)   Throughput (MiB/s)
  ----------------------------------------------------------------------------------------------------------
  Argon2id - hash                  password         5           24.418        24.676                    -
  Argon2id - verifikasi            password         5           23.192        23.429                    -
  SHA-256 - hash teks/byte         1.0 MiB         20            0.680         0.675              1470.22
  SHA-256 - hash file (streaming)  8.0 MiB          3           11.528         7.466               693.96
  HMAC-SHA-256 - generate          512.0 KiB       20            0.357         0.339              1401.25
  HMAC-SHA-256 - verifikasi        512.0 KiB       20            0.347         0.337              1442.98
  Vigenere - enkripsi              256.1 KiB       20            0.822         0.810               304.33
  Vigenere - dekripsi              256.1 KiB       20            0.870         0.881               287.50
```

Catatan pembacaan:

- Argon2id hash/verifikasi memakan sekitar 23–25 ms per operasi karena sengaja memory-hard (19 MiB, 2 iterasi); SHA-256, HMAC, dan Vigenère berada di bawah 1 ms untuk data ratusan KiB–1 MiB.
- SHA-256 file streaming lebih lambat dan bervariasi (median 7.466 ms untuk 8 MiB) karena melibatkan I/O file sementara di disk; throughput dihitung dari total byte dibagi total waktu.
- Angka bergantung pada perangkat keras, beban sistem, dan profil build. Jalankan ulang `target\release\safelogin.exe --benchmark` di mesin presentasi untuk mendapatkan angka lokal.
- Benchmark tidak membuka database: dibuktikan di [`bukti/cli_flags.txt`](bukti/cli_flags.txt) dengan `SAFELOGIN_DB_PATH` diarahkan ke file yang belum ada; hasilnya `exit=0` dan `database_dibuat=tidak`.

---

## 5. Hasil Flag CLI

Output asli: [`bukti/cli_flags.txt`](bukti/cli_flags.txt).

| Perintah | Output utama | Exit code |
|---|---|---:|
| `safelogin --help` | Versi 1.0.0, cara pakai, daftar flag, info `SAFELOGIN_DB_PATH` | 0 |
| `safelogin --version` | `safelogin 1.0.0 (SafeLogin Kampus)` | 0 |
| `safelogin --tidak-ada` | `[GAGAL] Argumen tidak dikenal: '--tidak-ada'. Gunakan --help untuk bantuan.` + usage | 2 |
| `safelogin --help --version` | `[GAGAL] Hanya satu argumen yang didukung. Gunakan --help untuk bantuan.` + usage | 2 |
| `SAFELOGIN_DB_PATH=<belum ada> safelogin --benchmark` | Benchmark berjalan (20 baris output), file DB tidak dibuat | 0 |

---

## 6. Smoke Test End-to-End

Output asli: [`bukti/smoke_test.txt`](bukti/smoke_test.txt).

- **Metode:** executable release dijalankan dengan stdin dialihkan dari file (non-TTY) dan `SAFELOGIN_DB_PATH` menunjuk file sementara `%TEMP%\opencode\smoke_safelogin.db`.
- **Database pengguna aman:** file `safelogin.db` di root project tidak dipakai. Sebelum dan sesudah smoke test, ukuran dan waktunya tetap (24.576 byte, 17 Desember 2026 12:13:50 waktu lokal).
- **Skenario yang dijalankan:**
  1. Registrasi `smoke_user` dan login.
  2. Argon2id hash password `HashContoh123`.
  3. SHA-256 teks `abc` → `ba7816bf...f20015ad`.
  4. HMAC-SHA-256 pesan `what do ya want for nothing?` dengan secret key `Jefe` → `5bdcc146...ec3843`.
  5. Verifikasi HMAC dengan nilai benar → `HMAC VALID`.
  6. Verifikasi HMAC dengan nilai salah (64 digit `0`) → `HMAC TIDAK VALID`.
  7. Vigenère enkripsi `Attack at dawn!` dengan kunci `LEMON` → `Lxfopv ef rnhr!`, lalu dekripsi kembali → `Attack at dawn!`.
  8. Kriptanalisis ciphertext 373 huruf → kunci `KRIPTOGRAFI`, panjang kunci 11, model bahasa `Inggris`, plaintext Inggris utuh.
  9. Activity History menampilkan **10 aktivitas**, termasuk **dua** log `Alat kriptografi: HMAC-SHA-256 (verifikasi)` (satu untuk hasil valid, satu untuk hasil tidak valid) dan satu log `Alat kriptografi: Vigenere Cipher (kriptanalisis)`.
  10. Logout dan keluar dengan pesan terima kasih.

---

## 7. Yang Belum Diverifikasi Otomatis

Item berikut membutuhkan tindakan manual dan tidak dapat dihasilkan oleh perintah build/test:

- Screenshot antarmuka untuk lampiran laporan.
- Video demonstrasi (lihat [Skrip Video Demo](SKRIP_VIDEO_DEMO.md)).
- Data pribadi: nama, NIM, kelas, nama dosen, kontribusi, dan pernyataan penggunaan AI.
- Lampiran B (B-01–B-12) sesuai format naskah tugas akhir.

Lihat [Checklist Lampiran](CHECKLIST_LAMPIRAN.md) untuk daftar lengkap.

---

## 8. Cara Mengulang Verifikasi

```powershell
cd C:\SPACE\SafeLogin
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
.\target\release\safelogin.exe --benchmark
.\target\release\safelogin.exe --help
.\target\release\safelogin.exe --version
```

Smoke test memakai database sementara agar `safelogin.db` milikmu tidak tersentuh:

```powershell
$env:SAFELOGIN_DB_PATH = "$env:TEMP\safelogin_smoke.db"
Remove-Item -Force -ErrorAction SilentlyContinue $env:SAFELOGIN_DB_PATH
.\target\release\safelogin.exe
Remove-Item Env:\SAFELOGIN_DB_PATH
```
