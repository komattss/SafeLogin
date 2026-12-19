# SafeLogin Kampus

Aplikasi CLI (Command Line Interface) interaktif berbahasa Indonesia yang dibangun dengan **Rust** untuk mendemonstrasikan autentikasi multi-user, empat algoritma kriptografi, dan benchmark kinerja:

1. **Argon2id** — password hashing
2. **SHA-256** — data hashing
3. **HMAC-SHA-256** — message authentication
4. **Vigenère Cipher** — enkripsi, dekripsi, dan kriptanalisis teks klasik

Aplikasi berjalan **sepenuhnya offline saat digunakan** dan menyimpan data akun ke database **SQLite** lokal. Tersedia juga mode non-interaktif `safelogin --benchmark` untuk mengukur kinerja operasi kriptografi tanpa membuka database. Project ini ditujukan untuk tugas akhir perkuliahan: sederhana, fungsional, aman secara fundamental, dan mudah didemonstrasikan.

> **Catatan penulisan:** Di dalam kode dan label menu aplikasi, nama cipher ditulis **`Vigenere`** (tanpa aksen) agar aman di semua terminal. Dokumen ini memakai **`Vigenère`** untuk teks penjelasan.

> **Penting:** Database SQLite yang dipakai **tidak dienkripsi**. Password akun dilindungi dengan hash Argon2id, tetapi username, hash password, dan riwayat aktivitas tetap dapat dibaca oleh siapa pun yang memiliki akses ke file database. Baca bagian [Keterbatasan Keamanan](#keterbatasan-keamanan).

---

## Daftar Isi

- [Tujuan Project](#tujuan-project)
- [Fitur Utama](#fitur-utama)
- [Dokumentasi Tambahan](#dokumentasi-tambahan)
- [Penjelasan Empat Algoritma](#penjelasan-empat-algoritma)
- [Teknologi yang Digunakan](#teknologi-yang-digunakan)
- [Struktur Project](#struktur-project)
- [Instalasi dan Menjalankan Aplikasi](#instalasi-dan-menjalankan-aplikasi)
- [Build Release](#build-release)
- [Benchmark Kinerja](#benchmark-kinerja)
- [Cara Penggunaan Setiap Menu](#cara-penggunaan-setiap-menu)
- [Aturan Validasi Input](#aturan-validasi-input)
- [Database](#database)
- [Pengujian](#pengujian)
- [Keterbatasan Keamanan](#keterbatasan-keamanan)
- [Troubleshooting](#troubleshooting)
- [Referensi](#referensi)

---

## Tujuan Project

- Menyediakan contoh nyata autentikasi multi-user dengan password yang tidak pernah disimpan sebagai plaintext.
- Mendemonstrasikan penggunaan crate kriptografi Rust yang terpelihara, bukan implementasi primitive modern dari nol.
- Menunjukkan perbedaan fungsi dari empat algoritma kriptografi melalui menu interaktif, termasuk kriptanalisis Vigenère Cipher secara otomatis.
- Menyediakan benchmark bawaan (`--benchmark`) untuk mengukur latensi dan throughput operasi kriptografi secara non-interaktif.
- Menjadi proyek tugas akhir yang dapat dijalankan, diuji, dan dipresentasikan dengan mudah.

---

## Fitur Utama

### Autentikasi

- Registrasi pengguna dengan username unik.
- Login dan logout.
- Multi-user sederhana tanpa role/admin.
- Password selalu di-hash dengan **Argon2id** dan diberi salt acak unik.
- Password asli tidak pernah disimpan di database maupun di log.
- Input password dan secret key tidak ditampilkan saat diketik di terminal interaktif.
- Login gagal selalu menampilkan pesan umum `Username atau password salah.` agar tidak membedakan username yang tidak ada dan password yang salah.

### Manajemen Akun

- Melihat profil: ID, username, waktu dibuat, waktu diperbarui.
- Mengubah username (wajib memverifikasi password saat ini).
- Mengubah password (wajib password saat ini, password baru, dan konfirmasi password baru).
- Validasi username dan kebijakan password.
- Setiap pengguna hanya dapat mengakses profil dan riwayat aktivitasnya sendiri.

### Alat Kriptografi

- **Argon2id**: membuat hash password dan memverifikasi password terhadap encoded hash.
- **SHA-256**: hash teks dan hash file secara streaming (64 KiB per blok).
- **HMAC-SHA-256**: generate HMAC dan verifikasi HMAC secara constant-time.
- **Vigenère Cipher**: enkripsi dan dekripsi teks dengan alfabet A-Z; spasi, angka, tanda baca, dan karakter non-alfabet tidak diubah.
- **Kriptanalisis Vigenère**: memulihkan kunci dan plaintext dari ciphertext secara otomatis memakai Kasiski examination, Index of Coincidence, dan frequency analysis (chi-square) dengan model bahasa Indonesia dan Inggris. Minimal 50 huruf alfabet; disarankan 200 huruf atau lebih.

### Benchmark Kinerja

- Dijalankan dengan `safelogin --benchmark` (non-interaktif, tanpa membuka database).
- Mengukur Argon2id hash/verifikasi, SHA-256 teks, SHA-256 file streaming, HMAC-SHA-256 generate/verifikasi, serta Vigenère enkripsi/dekripsi.
- Menampilkan rata-rata, median, dan throughput per operasi.

### Riwayat Aktivitas

- Mencatat metadata aktivitas ke tabel `activity_logs`: jenis aktivitas dan waktu (UTC).
- Aktivitas yang dicatat: registrasi, login, logout, ubah username, ubah password, dan penggunaan alat kriptografi.
- Verifikasi Argon2id yang menghasilkan `COCOK` maupun `TIDAK COCOK`, serta verifikasi HMAC yang menghasilkan `HMAC VALID` maupun `HMAC TIDAK VALID`, tetap dicatat selama format input valid. Input kosong atau format hash/HMAC yang tidak valid tidak dicatat.
- Tidak mencatat password, secret key, plaintext, ciphertext, kunci Vigenère, pesan, atau output kriptografi.

### Bantuan

- Menu **Help & About** menjelaskan keempat algoritma, kriptanalisis, keamanan, keterbatasan, dan lokasi database.

---

## Dokumentasi Tambahan

README ini memuat dokumentasi lengkap project. Untuk panduan yang lebih fokus, tersedia dokumen berikut di folder `docs/`:

| Dokumen | Isi |
|---|---|
| [Cara Menjalankan SafeLogin Kampus](docs/CARA_MENJALANKAN.md) | Prasyarat, build, menjalankan executable, benchmark, lokasi database, dan troubleshooting |
| [Panduan Penggunaan](docs/PANDUAN_PENGGUNAAN.md) | Penjelasan setiap menu, langkah input, contoh output, dan daftar pesan error |
| [Skenario Demo Presentasi](docs/DEMO_PRESENTASI.md) | Urutan demonstrasi 10–15 menit, lembar jawaban output, dan tanya-jawab |
| [Pertanyaan Dosen dan Jawaban](docs/PERTANYAAN_DOSEN.md) | Bank pertanyaan dosen berdasarkan implementasi aktual, jawaban, rumus, dan rujukan kode |
| [Bukti Pengujian](docs/BUKTI_PENGUJIAN.md) | Ringkasan hasil verifikasi aktual dan tautan log mentah di `docs/bukti/` |
| [Diagram Alur](docs/DIAGRAM_ALUR.md) | Diagram Mermaid untuk alur CLI, autentikasi, kriptografi, dan benchmark |
| [Skrip Video Demo](docs/SKRIP_VIDEO_DEMO.md) | Naskah dan timeline video demonstrasi 3–5 menit |
| [Checklist Lampiran](docs/CHECKLIST_LAMPIRAN.md) | Daftar lampiran yang sudah tersedia dan yang masih perlu dilengkapi |

File log mentah hasil verifikasi tersimpan di folder [`docs/bukti/`](docs/bukti/):
`cargo_test.txt`, `benchmark_release.txt`, `cargo_clippy.txt`, `cargo_build_release.txt`, `cli_flags.txt`, dan `smoke_test.txt`.

---

## Penjelasan Empat Algoritma

| Algoritma | Jenis | Sifat | Kegunaan di SafeLogin Kampus |
|---|---|---|---|
| Argon2id | Password hashing | Satu arah, memory-hard, salt acak | Menyimpan dan memverifikasi password akun serta alat hash/verifikasi password |
| SHA-256 | Data hashing | Satu arah, deterministik | Sidik jari teks dan file (output 64 karakter hex) |
| HMAC-SHA-256 | Message authentication code | Membutuhkan secret key bersama | Membuktikan keaslian dan integritas pesan |
| Vigenère Cipher | Cipher klasik | Simetris; mudah dipecahkan dengan analisis frekuensi/Kasiski | Edukasi enkripsi, dekripsi, dan kriptanalisis teks A-Z |

### 1. Argon2id (Password Hashing)

Argon2id adalah fungsi turunan kunci (key derivation function) pemenang Password Hashing Competition dan direkomendasikan untuk menyimpan password. Argon2id adalah fungsi **satu arah**: hash tidak dapat dibalik menjadi password asli.

SafeLogin Kampus menggunakan crate `argon2` dengan parameter default:

- Algoritma: Argon2id, versi 1.3 (`v=19`)
- Memori: 19.456 KiB (19 MiB)
- Iterasi: 2
- Paralelisme: 1
- Panjang output: 32 byte
- Salt: 16 byte acak dari `OsRng`

Setiap password mendapat salt acak baru sehingga password yang sama menghasilkan hash berbeda. Hash disimpan dalam format encoded PHC, misalnya:

```text
$argon2id$v=19$m=19456,t=2,p=1$<salt_base64>$<hash_base64>
```

Saat login atau verifikasi, aplikasi mem-parse encoded hash tersebut dan memverifikasi password memakai implementasi Argon2id dari crate `argon2`.

### 2. SHA-256 (Data Hashing)

SHA-256 menghasilkan digest (sidik jari digital) 256-bit atau 64 karakter hexadecimal dari data apa pun. Sifatnya:

- **Deterministik**: input sama selalu menghasilkan hash sama.
- **Satu arah**: tidak dapat dibalik.
- **Sensitif**: perubahan satu bit input mengubah hash.
- **Cepat**: karena itu **tidak cocok** untuk menyimpan password; gunakan Argon2id.

Contoh test vector standar:

```text
SHA-256("abc")
= ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

Hash file diimplementasikan dengan membaca file secara bertahap memakai buffer 64 KiB, sehingga file besar tidak perlu dimuat seluruhnya ke memori.

### 3. HMAC-SHA-256 (Message Authentication)

HMAC (Hash-based Message Authentication Code) menggabungkan fungsi hash SHA-256 dengan sebuah **secret key** untuk menghasilkan kode autentikasi pesan. HMAC membuktikan bahwa:

- pesan tidak diubah (integritas), dan
- pengirim mengetahui secret key yang sama (autentisitas).

HMAC **bukan enkripsi**; pesan asli tetap dapat dibaca. SafeLogin Kampus memakai crate `hmac` dengan `Hmac<Sha256>`. Verifikasi memakai `Mac::verify_slice`, yang membandingkan hasil HMAC secara **constant-time** untuk mengurangi risiko timing attack.

Contoh test vector RFC 4231 Test Case 2:

```text
Key   = "Jefe"
Pesan = "what do ya want for nothing?"
HMAC  = 5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843
```

Nilai HMAC yang diverifikasi harus berupa 64 karakter hexadecimal (huruf besar/kecil diterima; spasi di awal/akhir diabaikan).

### 4. Vigenère Cipher (Enkripsi, Dekripsi & Kriptanalisis Klasik)

Vigenère Cipher adalah cipher substitusi polialfabetik klasik. Setiap huruf A-Z digeser sebanyak nilai huruf kunci yang berulang. Contoh klasik:

```text
Plaintext : ATTACKATDAWN
Kunci     : LEMONLEMONLE
Ciphertext: LXFOPVEFRNHR
```

Aturan implementasi di SafeLogin Kampus:

- Alfabet yang digeser hanya `A-Z` dan `a-z`.
- Huruf besar/kecil dipertahankan (contoh: `A` tetap menjadi huruf besar, `a` tetap menjadi huruf kecil).
- Spasi, angka, tanda baca, dan karakter non-alfabet lain tidak diubah dan tidak memajukan posisi kunci.
- Kunci wajib tidak kosong dan hanya boleh berisi huruf; spasi, angka, dan simbol ditolak.
- Kunci tidak peka huruf besar/kecil (`LEMON` sama dengan `lemon`).
- Input teks kosong ditolak.

#### Kriptanalisis otomatis

Submenu Vigenère Cipher memiliki opsi **Kriptanalisis ciphertext**. Algoritma diimplementasikan penuh di Rust (`src/crypto/vigenere.rs`) dengan tahapan:

1. **Kasiski examination** — mencari trigram berulang dan jarak antar kemunculannya; jarak yang habis dibagi panjang kunci memberi petunjuk panjang kunci.
2. **Index of Coincidence (IoC)** — mengukur kerataan frekuensi tiap kolom untuk panjang kunci kandidat; kolom dengan panjang kunci benar memiliki IoC mendekati frekuensi bahasa aslinya.
3. Kandidat panjang kunci dari Kasiski dan IoC (hingga panjang 20) diuji dengan **frequency analysis (chi-square)** untuk memulihkan pergeseran tiap kolom.
4. **Model bahasa Indonesia dan Inggris** dipilih otomatis; skor chi-square diberi penalti panjang kunci (BIC) agar tidak memilih kunci terlalu panjang.
5. Plaintext dihasilkan dengan mendekripsi ciphertext memakai fungsi `decrypt` yang sama, sehingga kapitalisasi dan karakter non-alfabet dipertahankan.

Ketentuan dan batasan:

- Minimal **50 huruf alfabet**; hasil paling andal untuk teks **200 huruf atau lebih**.
- Hanya huruf `A-Z`/`a-z` yang dianalisis; spasi, angka, dan tanda baca tidak diubah.
- Panjang kunci yang dicari dibatasi maksimal 20 karakter.
- Kriptanalisis bersifat statistik sehingga **tidak dijamin berhasil** untuk ciphertext sangat pendek, teks acak, atau kunci yang sangat panjang.
- Aktivitas yang berhasil dicatat sebagai `Alat kriptografi: Vigenere Cipher (kriptanalisis)` tanpa menyimpan ciphertext, kunci, atau plaintext.

> Vigenère Cipher **tidak aman** untuk melindungi data modern karena mudah dipecahkan dengan analisis frekuensi atau Kasiski examination. Implementasinya di sini murni untuk edukasi.

---

## Teknologi yang Digunakan

| Komponen | Pilihan | Keterangan |
|---|---|---|
| Bahasa | Rust (stable), edition 2021 | Dikembangkan dan diuji dengan Rust 1.100.1 |
| Build system | Cargo | Dependensi dikunci di `Cargo.lock` |
| Database | SQLite melalui `rusqlite` 0.32.1 (`libsqlite3-sys` 0.30.1) fitur `bundled` | SQLite dikompilasi bersama aplikasi, tidak perlu instalasi SQLite terpisah |
| Password hashing | `argon2` 0.5.3 | Argon2id, `SaltString::generate(&mut OsRng)` |
| SHA-256 | `sha2` 0.10.9 | Output hexadecimal lowercase |
| HMAC | `hmac` 0.12.1 | `Hmac<Sha256>` dan `verify_slice` constant-time |
| Random salt | `rand_core` 0.6.4 (fitur `getrandom`, `getrandom` 0.2.17) | Menyediakan `OsRng` untuk salt Argon2id |
| Input rahasia | `rpassword` 7.5.5 | Menyembunyikan input password/secret key di terminal |
| Error handling | `anyhow` 1.0.105 dan `thiserror` 2.0.21 | Error aplikasi dan error domain yang jelas |
| Pengujian | `cargo test` dan `tempfile` 3.27.0 (dev-dependency) | Unit test dan integration test |

Tidak ada framework CLI berat seperti `clap` atau `dialoguer`; menu interaktif, parsing argumen CLI, dan tampilan terminal dibuat langsung agar project tetap sederhana dan mudah dipahami. Fitur kriptanalisis dan benchmark tidak menambah dependency crate baru.

---

## Struktur Project

```text
SafeLogin/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
├── docs/
│   ├── CARA_MENJALANKAN.md   # Panduan instalasi, build, benchmark, dan menjalankan aplikasi
│   ├── PANDUAN_PENGGUNAAN.md # Panduan lengkap setiap menu dan validasi
│   ├── DEMO_PRESENTASI.md    # Skenario demo presentasi tugas akhir
│   ├── PERTANYAAN_DOSEN.md   # Bank pertanyaan dosen dan jawaban berbasis implementasi
│   ├── BUKTI_PENGUJIAN.md    # Ringkasan bukti verifikasi aktual
│   ├── DIAGRAM_ALUR.md       # Diagram alur Mermaid
│   ├── SKRIP_VIDEO_DEMO.md   # Skrip video demonstrasi 3–5 menit
│   ├── CHECKLIST_LAMPIRAN.md # Checklist kelengkapan lampiran
│   └── bukti/                # Log mentah cargo test, benchmark, clippy, build, smoke test
├── src/
│   ├── main.rs              # Entry point binary `safelogin` (parsing argumen CLI)
│   ├── lib.rs               # Deklarasi modul library untuk integration test
│   ├── cli.rs               # Parsing `--benchmark`, `--help`, `--version`
│   ├── benchmark.rs         # Pengukuran kinerja non-interaktif tanpa database
│   ├── app.rs               # Alur menu dan aksi CLI
│   ├── auth/
│   │   └── mod.rs           # AuthService, validasi, login/logout, ubah akun
│   ├── crypto/
│   │   ├── mod.rs           # Utilitas encode hex
│   │   ├── argon2id.rs      # Hash & verifikasi Argon2id
│   │   ├── sha256.rs        # Hash teks, byte, dan file streaming
│   │   ├── hmac.rs          # Generate & verifikasi HMAC-SHA-256
│   │   └── vigenere.rs      # Enkripsi, dekripsi, dan kriptanalisis Vigenère
│   ├── database/
│   │   └── mod.rs           # Skema SQLite, query parameterized, transaksi
│   ├── models/
│   │   └── mod.rs           # Struct User, ActivityLog, konstanta label aktivitas
│   └── ui/
│       └── mod.rs           # Banner, menu, warna opsional, input tersembunyi
└── tests/
    ├── crypto.rs            # Integration test Argon2id, SHA-256, HMAC, Vigenère & kriptanalisis
    └── auth_database.rs     # Integration test autentikasi, isolasi, persistensi
```

---

## Instalasi dan Menjalankan Aplikasi

### 1. Prasyarat

1. **Rust dan Cargo** (stable). Jika belum terpasang, install melalui <https://rustup.rs>, lalu buka terminal baru dan periksa:

   ```bash
   rustc --version
   cargo --version
   ```

2. **C compiler / linker** untuk mengompilasi SQLite bawaan (`rusqlite` fitur `bundled`):
   - **Windows**: pasang *Visual Studio Build Tools* dengan workload **Desktop development with C++**. Toolchain Rust yang dipakai adalah `stable-x86_64-pc-windows-msvc`.
   - **Linux (Debian/Ubuntu)**: `sudo apt install build-essential`
   - **macOS**: `xcode-select --install`

3. **Koneksi internet hanya saat build pertama** untuk mengunduh crate dari crates.io. Setelah semua dependensi terunduh dan aplikasi sudah dibangun, aplikasi dapat dijalankan **tanpa internet**.

### 2. Build dan Jalankan

Dari folder root project (folder yang berisi `Cargo.toml`):

```bash
# Build versi debug
cargo build

# Jalankan langsung (mode debug)
cargo run
```

Untuk pengalaman terbaik, gunakan versi release:

```bash
cargo run --release
```

Atau build lalu jalankan executable hasil build (lihat bagian berikut).

> **Windows PowerShell:** jika muncul pesan `running scripts is disabled` saat memakai `cargo`, itu bukan error project. Jalankan `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass` pada jendela PowerShell tersebut, atau gunakan Command Prompt / Windows Terminal.

---

## Build Release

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

**Linux / macOS**

```bash
./target/release/safelogin
```

Database default `safelogin.db` akan dibuat di **folder aktif (current working directory)** saat executable dijalankan. Jika aplikasi dijalankan dari root project, file database berada di `./safelogin.db`.

---

## Benchmark Kinerja

Mode benchmark berjalan **non-interaktif**, **tidak membuka database**, dan tidak memerlukan data akun:

```powershell
.\target\release\safelogin.exe --benchmark
```

```bash
./target/release/safelogin --benchmark
```

Operasi yang diukur:

- Argon2id hash dan verifikasi password.
- SHA-256 hash teks/byte dan SHA-256 hash file streaming (64 KiB per blok).
- HMAC-SHA-256 generate dan verifikasi.
- Vigenère enkripsi dan dekripsi.

Setiap baris menampilkan jumlah iterasi, **rata-rata**, **median**, dan **throughput** (total byte dibagi total waktu). Hasil benchmark bergantung pada perangkat keras dan profil build; gunakan build release untuk angka yang representatif.

Contoh hasil aktual pada lingkungan pengembangan (Rust 1.100.1, Windows x86_64, build release) tersimpan di [`docs/bukti/benchmark_release.txt`](docs/bukti/benchmark_release.txt). Ringkasan hasil verifikasi lainnya ada di [`docs/BUKTI_PENGUJIAN.md`](docs/BUKTI_PENGUJIAN.md).

Flag CLI yang tersedia:

| Perintah | Fungsi |
|---|---|
| `safelogin` | Menjalankan aplikasi interaktif |
| `safelogin --benchmark` | Menjalankan benchmark tanpa membuka database |
| `safelogin --help` / `-h` | Menampilkan bantuan |
| `safelogin --version` / `-V` | Menampilkan versi aplikasi (`1.0.0`) |

Argumen yang tidak dikenal atau lebih dari satu argumen akan menampilkan pesan error dan keluar dengan kode `2`.

---

## Cara Penggunaan Setiap Menu

Aplikasi memakai menu bernomor. Ketik angka pilihan lalu tekan **Enter**.

> Pada terminal interaktif, input password, secret key, dan kunci Vigenère tidak ditampilkan saat diketik. Ini normal. Pada mode input dialihkan (pipe/redirection), input dibaca dari stdin tanpa masking karena tidak ada terminal yang menampilkannya. Label menu di aplikasi memakai `Vigenere` (ASCII).

### Menu Utama (belum login)

```text
[1] Registrasi
[2] Login
[3] Help & About
[4] Keluar
```

| Pilihan | Langkah |
|---|---|
| **1. Registrasi** | Masukkan username, password, dan konfirmasi password. Jika valid dan username belum dipakai, akun dibuat dan password langsung di-hash dengan Argon2id. Setelah berhasil, Anda kembali ke menu utama untuk login. |
| **2. Login** | Masukkan username dan password. Jika berhasil, aplikasi mencatat aktivitas `Login` dan membuka Menu Pengguna. Jika gagal, muncul pesan umum dan Anda tetap di menu utama. |
| **3. Help & About** | Menampilkan penjelasan Argon2id, SHA-256, HMAC-SHA-256, Vigenère Cipher (termasuk kriptanalisis), catatan keamanan, versi aplikasi, dan lokasi database. |
| **4. Keluar** | Keluar dari aplikasi dengan aman. |

> Username dinormalisasi menjadi huruf kecil. Mendaftar dengan `Budi_01` akan menyimpan username `budi_01`; login dengan `BUDI_01` tetap bisa.

### Menu Pengguna (setelah login)

```text
[1] Account Management
[2] Cryptography Tools
[3] Activity History
[4] Logout
```

| Pilihan | Fungsi |
|---|---|
| **1. Account Management** | Membuka submenu profil dan pengubahan akun. |
| **2. Cryptography Tools** | Membuka submenu empat alat kriptografi. |
| **3. Activity History** | Menampilkan riwayat aktivitas milik akun yang sedang login, terbaru di atas, dengan waktu UTC. |
| **4. Logout** | Mencatat aktivitas `Logout`, menghapus sesi dari memori, lalu kembali ke Menu Utama. |

### Account Management

```text
[1] Lihat Profil
[2] Ubah Username
[3] Ubah Password
[4] Kembali
```

- **Lihat Profil** menampilkan ID pengguna, username, waktu dibuat (UTC), dan waktu diperbarui (UTC).
- **Ubah Username** meminta username baru dan password saat ini. Username baru harus valid dan belum dipakai pengguna lain.
- **Ubah Password** meminta password saat ini, password baru, dan konfirmasi password baru. Password baru tidak boleh sama dengan password saat ini. Setelah berhasil, gunakan password baru pada login berikutnya.
- **Kembali** kembali ke Menu Pengguna.

### Cryptography Tools

```text
[1] Argon2id
[2] SHA-256
[3] HMAC-SHA-256
[4] Vigenere Cipher
[5] Kembali
```

#### 1. Argon2id

```text
[1] Hash password
[2] Verifikasi password
[3] Kembali
```

- **Hash password**: masukkan password (tersembunyi), lalu aplikasi menampilkan encoded hash Argon2id. Hash ini dapat disalin untuk diuji pada menu verifikasi.
- **Verifikasi password**: masukkan password (tersembunyi) dan encoded hash Argon2id. Aplikasi menampilkan `COCOK` atau `TIDAK COCOK`, atau pesan error jika format hash tidak valid. Verifikasi yang berhasil diproses (baik `COCOK` maupun `TIDAK COCOK`) dicatat ke Activity History.

#### 2. SHA-256

```text
[1] Hash teks
[2] Hash file (streaming)
[3] Kembali
```

- **Hash teks**: masukkan teks tidak kosong, lalu aplikasi menampilkan 64 karakter hexadecimal.
  Contoh: `abc` menghasilkan `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`.
- **Hash file (streaming)**: masukkan lokasi file (boleh diapit tanda kutip ganda atau tunggal, misalnya hasil *drag and drop* di Windows Terminal). File dibaca bertahap 64 KiB; file kosong tetap valid dan menghasilkan hash file kosong standar SHA-256.

#### 3. HMAC-SHA-256

```text
[1] Generate HMAC
[2] Verifikasi HMAC
[3] Kembali
```

- **Generate HMAC**: masukkan pesan (terlihat) dan secret key (tersembunyi), lalu aplikasi menampilkan HMAC 64 karakter hexadecimal.
- **Verifikasi HMAC**: masukkan pesan, secret key (tersembunyi), dan nilai HMAC yang diharapkan (64 karakter hexadecimal). Aplikasi menampilkan `HMAC VALID` atau `HMAC TIDAK VALID`. Kedua hasil tersebut sama-sama dicatat ke Activity History selama format input valid; input kosong atau nilai HMAC yang bukan 64 karakter hex tidak dicatat.

Contoh pengujian:

```text
Pesan      : what do ya want for nothing?
Secret key : Jefe
HMAC       : 5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843
```

#### 4. Vigenère Cipher

Label menu di aplikasi: **`Vigenere Cipher`**.

```text
[1] Enkripsi teks
[2] Dekripsi teks
[3] Kriptanalisis ciphertext
[4] Kembali
```

- **Enkripsi teks**: masukkan plaintext dan kunci (tersembunyi, hanya huruf).
- **Dekripsi teks**: masukkan ciphertext dan kunci yang sama.
- **Kriptanalisis ciphertext**: masukkan ciphertext (minimal 50 huruf alfabet; disarankan 200+). Aplikasi menampilkan jumlah huruf, panjang kunci, kunci terdeteksi, model bahasa (Indonesia/Inggris), dan plaintext hasil dekripsi. Proses memakai Kasiski examination, Index of Coincidence, dan chi-square.

Contoh enkripsi/dekripsi:

```text
Plaintext  : Attack at dawn!
Kunci      : LEMON
Ciphertext : Lxfopv ef rnhr!
```

Mendekripsi `Lxfopv ef rnhr!` dengan kunci `LEMON` menghasilkan `Attack at dawn!`.

Contoh kriptanalisis: ciphertext 373 huruf dari plaintext bahasa Inggris dengan kunci `KRIPTOGRAFI` menghasilkan:

```text
Kunci terdeteksi : KRIPTOGRAFI
Panjang kunci    : 11
Model bahasa     : Inggris
```

### Alur Demonstrasi Singkat untuk Presentasi

1. Registrasi `budi_01` dengan password `Rahasia123` (8+ karakter, ada huruf dan angka).
2. Login sebagai `budi_01`.
3. Buka **Account Management → Lihat Profil**.
4. Buka **Cryptography Tools** dan demonstrasikan:
   - Argon2id: hash `ContohHash123`, salin hash, lalu verifikasi password yang sama.
   - SHA-256: hash teks `abc` dan hash sebuah file.
   - HMAC-SHA-256: generate lalu verifikasi contoh `Jefe` di atas, dan opsional uji HMAC tidak valid.
   - Vigenère: enkripsi `Attack at dawn!` dengan `LEMON`, dekripsi hasilnya, lalu jalankan **Kriptanalisis ciphertext** pada ciphertext panjang.
5. Buka **Activity History** untuk menunjukkan riwayat milik `budi_01` (verifikasi HMAC valid dan tidak valid sama-sama tercatat).
6. Logout, registrasi pengguna kedua (`siti_02`), login, lalu tunjukkan bahwa riwayat `siti_02` terpisah dari `budi_01`.
7. Buka **Help & About**, lalu **Keluar**.
8. Di terminal terpisah, jalankan `.\target\release\safelogin.exe --benchmark` untuk menunjukkan hasil benchmark release.

---

## Aturan Validasi Input

| Input | Aturan |
|---|---|
| Username | Setelah trim dan huruf kecil: 3–30 karakter, diawali huruf, hanya boleh huruf, angka, dan underscore (`_`). Unik tanpa membedakan huruf besar/kecil. |
| Password akun | 8–128 karakter, minimal satu huruf dan satu angka. Tidak di-trim. Konfirmasi harus sama saat registrasi dan ubah password. |
| Password saat ini | Wajib benar untuk mengubah username atau password. |
| Password baru | Tidak boleh sama dengan password saat ini dan harus memenuhi kebijakan password. |
| Password alat Argon2id | Tidak boleh kosong. Alat ini tidak menerapkan kebijakan password akun karena merupakan alat demonstrasi umum. |
| Teks SHA-256 | Tidak boleh kosong. |
| Lokasi file SHA-256 | Tidak boleh kosong dan file harus dapat dibuka/dibaca. |
| Pesan & secret key HMAC | Keduanya tidak boleh kosong. Secret key tidak ditampilkan saat diketik. |
| Nilai HMAC yang diverifikasi | Tepat 64 karakter hexadecimal (0-9, a-f, A-F); spasi awal/akhir diabaikan. |
| Teks Vigenère (enkripsi/dekripsi) | Tidak boleh kosong. |
| Kunci Vigenère | Tidak boleh kosong dan hanya boleh berisi huruf `A-Z`/`a-z`; spasi, angka, dan simbol ditolak. |
| Ciphertext kriptanalisis Vigenère | Minimal 50 huruf alfabet (`A-Z`/`a-z`); disarankan 200 huruf atau lebih. Karakter non-alfabet diabaikan saat menghitung. |

---

## Database

### Lokasi

- Default: `safelogin.db` di folder aktif saat aplikasi dijalankan.
- Dapat diubah dengan variabel lingkungan `SAFELOGIN_DB_PATH`.

**Windows PowerShell**

```powershell
$env:SAFELOGIN_DB_PATH = "C:\data\safelogin.db"
.\target\release\safelogin.exe
```

**Linux / macOS**

```bash
SAFELOGIN_DB_PATH="$HOME/data/safelogin.db" ./target/release/safelogin
```

Jika `SAFELOGIN_DB_PATH` tidak diisi atau kosong, aplikasi memakai `safelogin.db`.

### Skema

```sql
CREATE TABLE IF NOT EXISTS users (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    username      TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now')),
    updated_at    TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now'))
);

CREATE TABLE IF NOT EXISTS activity_logs (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id    INTEGER NOT NULL,
    activity   TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%d %H:%M:%f', 'now')),
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);
```

- Semua waktu disimpan dalam UTC dengan format `YYYY-MM-DD HH:MM:SS.mmm`.
- `password_hash` berisi encoded hash Argon2id, bukan password asli.
- `activity_logs` hanya berisi `user_id`, label jenis aktivitas, dan waktu.
- Query selalu memakai parameter terikat (`?1`, `?2`, ...).
- Registrasi, ubah username, dan ubah password beserta pencatatan aktivitasnya dijalankan dalam satu transaksi.
- `PRAGMA foreign_keys = ON` diaktifkan setiap kali database dibuka.

### Mengulang Demonstrasi dari Awal

Untuk menghapus seluruh data demo: keluar dari aplikasi, hapus file database, lalu jalankan lagi. Skema akan dibuat otomatis.

```powershell
# Windows PowerShell (pastikan aplikasi sudah ditutup)
Remove-Item .\safelogin.db
```

```bash
# Linux / macOS
rm -f safelogin.db
```

> Menghapus file database berarti menghapus semua akun dan riwayat di dalamnya secara permanen. File `*.db` sudah masuk `.gitignore` agar data akun tidak sengaja di-commit.

---

## Pengujian

Project memiliki **39 automated test** yang semuanya lulus: **9 unit test** di dalam crate dan **30 integration test** (21 test `tests/crypto.rs` + 9 test `tests/auth_database.rs`).

```bash
cargo test
```

Cakupan pengujian:

- Parsing argumen CLI (`--benchmark`, `--help`, `--version`, argumen tidak dikenal) dan statistik benchmark (rata-rata, median, throughput, format ukuran).
- Registrasi akun dan normalisasi username.
- Login berhasil, login gagal (password salah, username tidak ada, input kosong).
- Penolakan username duplikat tanpa membedakan huruf besar/kecil.
- Validasi username dan kebijakan password.
- Hash dan verifikasi Argon2id, salt acak unik, input kosong, format hash tidak valid/terpotong.
- SHA-256 terhadap test vector standar (`abc`, string kosong, dua vektor NIST lainnya).
- SHA-256 file streaming untuk file 200.000 byte, file kosong, dan file tidak ditemukan.
- HMAC-SHA-256 terhadap test vector RFC 4231 (Test Case 1, 2, 3, dan 6, termasuk kunci biner dan kunci lebih panjang dari block size).
- Verifikasi HMAC: case-insensitive, mendeteksi perubahan pesan/kunci/HMAC, format tidak valid, dan input kosong.
- Vigenère Cipher: vektor klasik `ATTACKATDAWN` + `LEMON`, pelestarian huruf besar/kecil dan non-alfabet, validasi kunci, input kosong, round-trip teks dengan angka/tanda baca/Unicode.
- Kriptanalisis Vigenère: pemulihan kunci dan plaintext bahasa Inggris (`KRIPTOGRAFI`) dan Indonesia (`RAHASIA`, `KUNCI`), ciphertext huruf kecil, pelestarian kapitalisasi/tanda baca, penolakan input kosong dan teks di bawah 50 huruf.
- Isolasi akses: riwayat aktivitas tiap pengguna hanya memuat aktivitasnya sendiri.
- Persistensi database: akun dan riwayat tetap ada setelah database ditutup dan dibuka ulang dari file.
- Pemeriksaan isi mentah SQLite: password tidak tersimpan sebagai plaintext dan hash berformat Argon2id.

Pemeriksaan kualitas tambahan:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release
.\target\release\safelogin.exe --benchmark
```

Hasil aktual verifikasi (exit code, ringkasan test, benchmark release, dan smoke test dengan database sementara) terdokumentasi di [`docs/BUKTI_PENGUJIAN.md`](docs/BUKTI_PENGUJIAN.md) beserta log mentah di [`docs/bukti/`](docs/bukti/). Smoke test tidak menyentuh `safelogin.db` milik pengguna karena memakai `SAFELOGIN_DB_PATH` ke file sementara.

---

## Keterbatasan Keamanan

Aplikasi ini adalah proyek edukasi lokal, bukan sistem autentikasi produksi. Keterbatasan yang perlu diketahui:

1. **Database tidak dienkripsi.** File SQLite menyimpan username, hash password, dan riwayat aktivitas dalam bentuk yang dapat dibaca. Siapa pun yang memiliki akses filesystem ke file database dapat membaca data dan **memodifikasi** database (misalnya mengganti `password_hash` atau menghapus log). Integritas database tidak dilindungi oleh aplikasi.
2. **Tidak ada rate limiting atau penguncian akun.** Percobaan login dan verifikasi password tidak dibatasi. Argon2id memperlambat brute-force, tetapi tidak menghentikannya.
3. **Tidak ada penyamaan waktu untuk username yang tidak ditemukan.** Login dengan username yang tidak ada akan gagal lebih cepat dibanding password yang salah. Pesan error tetap dibuat sama, tetapi perbedaan waktu secara teori dapat diamati.
4. **Tidak ada pemulihan password, 2FA, atau peran admin.** Jika password lupa, satu-satunya cara adalah menghapus database demo.
5. **Sesi hanya ada di memori proses.** Menutup aplikasi berarti logout; tidak ada token sesi yang disimpan.
6. **Secret dan password tidak di-zeroize secara eksplisit dari memori.** String password/secret key dapat tetap berada di memori sampai proses berakhir atau dialokasikan ulang.
7. **Input tersembunyi hanya berlaku di terminal interaktif.** Jika input dialirkan melalui pipe/file, aplikasi membaca stdin apa adanya. Riwayat terminal, clipboard, atau screenshot tetap dapat memuat output yang ditampilkan di layar.
8. **Vigenère Cipher tidak aman untuk data modern.** Algoritma ini hanya untuk demonstrasi konsep klasik. Kriptanalisis otomatis bersifat statistik: dibatasi minimal 50 huruf dan panjang kunci maksimal 20, serta tidak dijamin berhasil untuk teks yang sangat pendek, teks acak, atau kunci yang sangat panjang.
9. **SQLite adalah penyimpanan single-file lokal.** Aplikasi tidak memiliki server, multi-device sync, enkripsi transport, atau backup otomatis.
10. **Belum ada migrasi skema database.** Jika struktur tabel diubah pada versi pengembangan berikutnya, database demo lama mungkin perlu dihapus.
11. **Verifikasi otomatis dijalankan di Windows x86_64.** Source code dirancang portabel untuk Windows, Linux, dan macOS, tetapi pengujian otomatis dan smoke test pada project ini dijalankan pada Windows x86_64 dengan Rust 1.100.1 (detail toolchain ada di [Bukti Pengujian](docs/BUKTI_PENGUJIAN.md)).

Untuk data sensitif di dunia nyata, gunakan sistem autentikasi yang dikelola server, koneksi terenkripsi (HTTPS/TLS), rate limiting, pemantauan, dan mekanisme pemulihan akun yang aman.

---

## Troubleshooting

| Gejala | Penyebab umum | Solusi |
|---|---|---|
| `linker 'link.exe' not found` atau error `cc` saat build | Visual Studio Build Tools / C compiler belum terpasang | Pasang Build Tools dengan workload **Desktop development with C++** (Windows), `build-essential` (Linux), atau Xcode Command Line Tools (macOS), lalu buka terminal baru. Alternatif di Windows: gunakan toolchain Rust GNU (`stable-x86_64-pc-windows-gnu`) dengan compiler MinGW-w64. |
| `Ciphertext terlalu pendek untuk kriptanalisis otomatis` | Ciphertext memiliki kurang dari 50 huruf alfabet | Gunakan ciphertext yang lebih panjang (disarankan 200 huruf atau lebih). |
| `--benchmark` terasa lambat beberapa detik | Benchmark menjalankan Argon2id (memory-hard) beberapa iterasi | Normal; gunakan build release dan tunggu hingga selesai. |
| `error: no matching package` / gagal mengunduh crate | Tidak ada koneksi internet saat build pertama | Sambungkan internet, jalankan `cargo build --release`, setelah itu aplikasi bisa offline. |
| Warna/escape ANSI tidak muncul atau tampilan polos di Windows | Terminal lama belum mendukung ANSI | Gunakan **Windows Terminal** atau PowerShell 7. Aplikasi otomatis menonaktifkan warna pada terminal yang tidak terdeteksi mendukung ANSI. |
| Warna mengganggu | Preferensi pribadi | Set `NO_COLOR=1` sebelum menjalankan aplikasi. |
| Lupa password akun demo | Tidak ada fitur reset password | Hapus file database demo (lihat bagian [Database](#database)), lalu registrasi ulang. |
| Database tidak ditemukan di folder project | Aplikasi dijalankan dari folder lain | Lihat folder aktif saat aplikasi dijalankan, atau set `SAFELOGIN_DB_PATH` ke lokasi absolut. |
| `database is locked` | File database sedang dipakai proses lain | Tutup aplikasi/proses lain yang membuka file database yang sama, lalu coba lagi. |

---

## Referensi

- Argon2: RFC 9106 — <https://www.rfc-editor.org/rfc/rfc9106>
- crate `argon2` — <https://crates.io/crates/argon2>
- SHA-256: FIPS PUB 180-4 — <https://csrc.nist.gov/pubs/fips/180-4/upd1/final>
- HMAC: RFC 2104 dan test vector RFC 4231 — <https://www.rfc-editor.org/rfc/rfc4231>
- crate `hmac` — <https://crates.io/crates/hmac>
- crate `sha2` — <https://crates.io/crates/sha2>
- crate `rusqlite` — <https://crates.io/crates/rusqlite>
- crate `rpassword` — <https://crates.io/crates/rpassword>
- Vigenère Cipher (materi klasik kriptografi) — <https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher>
- Rust & Cargo — <https://www.rust-lang.org/tools/install>
