# Bank Pertanyaan Dosen dan Jawaban — SafeLogin Kampus

Dokumen ini berisi kemungkinan pertanyaan penting dosen/penguji berdasarkan **implementasi aktual** project **SafeLogin Kampus versi 1.0.0**, lengkap dengan jawaban ringkas, alasan desain, dan rujukan ke kode/bukti di repository.

> Kembali ke [README utama](../README.md) · Lihat [Bukti Pengujian](BUKTI_PENGUJIAN.md) · [Diagram Alur](DIAGRAM_ALUR.md) · [Skenario Demo](DEMO_PRESENTASI.md)

> **Catatan penulisan:** Di kode dan label menu aplikasi, nama cipher ditulis **`Vigenere`** (ASCII). Di dokumen ini dipakai **`Vigenère`** pada teks penjelasan.

> **Cara memakai dokumen ini:** Jangan menghafal mentah-mentah. Pahami *mengapa* setiap keputusan diambil, lalu biasakan membuka file kode yang dirujuk saat menjawab. Jika dosen bertanya di luar daftar ini, jawab sesuai yang terverifikasi di repository; jangan mengklaim fitur atau jaminan keamanan yang tidak ada di kode.

---

## 0. Ringkasan 30–60 Detik Jika Diminta Menjelaskan Project

> **SafeLogin Kampus** adalah aplikasi CLI berbahasa Indonesia yang berjalan offline, ditulis dengan **Rust** dan menyimpan data akun ke **SQLite** lokal. Aplikasi ini memiliki autentikasi multi-user (registrasi, login, logout, ubah username/password), riwayat aktivitas per pengguna, dan empat alat kriptografi: **Argon2id** untuk password hashing, **SHA-256** untuk hash teks/file streaming, **HMAC-SHA-256** untuk autentikasi pesan, serta **Vigenère Cipher** untuk enkripsi, dekripsi, dan **kriptanalisis otomatis** berbasis Kasiski examination, Index of Coincidence, dan chi-square dengan model bahasa Indonesia–Inggris. Ada juga mode non-interaktif `safelogin --benchmark` yang mengukur delapan operasi kriptografi tanpa membuka database. Project ini sudah diverifikasi dengan **39 automated test** yang lulus, `cargo fmt --check`, `cargo clippy -D warnings`, build release, benchmark, flag CLI, dan smoke test end-to-end memakai database sementara. Project ini ditujukan untuk edukasi, **bukan sistem autentikasi produksi**; keterbatasan utamanya adalah database SQLite yang tidak dienkripsi dan belum ada rate limiting.

---

## Daftar Isi

- [A. Identitas, Tujuan, dan Ruang Lingkup](#a-identitas-tujuan-dan-ruang-lingkup)
- [B. Arsitektur dan Alur Program](#b-arsitektur-dan-alur-program)
- [C. Autentikasi, Akun, Multi-user, Activity History, dan Database](#c-autentikasi-akun-multi-user-activity-history-dan-database)
- [D. Argon2id](#d-argon2id)
- [E. SHA-256](#e-sha-256)
- [F. HMAC-SHA-256](#f-hmac-sha-256)
- [G. Vigenère Cipher](#g-vigenère-cipher)
- [H. Kriptanalisis Vigenère](#h-kriptanalisis-vigenère)
- [I. Benchmark](#i-benchmark)
- [J. CLI, Tampilan, Label, dan Lingkungan](#j-cli-tampilan-label-dan-lingkungan)
- [K. Pengujian, Kualitas, Bukti, dan Lingkungan Verifikasi](#k-pengujian-kualitas-bukti-dan-lingkungan-verifikasi)
- [L. Keamanan, Keterbatasan, dan Etika](#l-keamanan-keterbatasan-dan-etika)
- [M. Demo, Operasional, dan Troubleshooting](#m-demo-operasional-dan-troubleshooting)
- [N. Peta Cepat: Pertanyaan "Tunjukkan Kodenya"](#n-peta-cepat-pertanyaan-tunjukkan-kodenya)
- [O. Lembar Jawaban Cepat](#o-lembar-jawaban-cepat)
- [Referensi dan Dokumen Terkait](#referensi-dan-dokumen-terkait)

---

## A. Identitas, Tujuan, dan Ruang Lingkup

### A1. Apa itu SafeLogin Kampus?

SafeLogin Kampus adalah aplikasi CLI interaktif berbahasa Indonesia untuk demonstrasi autentikasi multi-user dan empat algoritma kriptografi: **Argon2id**, **SHA-256**, **HMAC-SHA-256**, dan **Vigenère Cipher** (termasuk kriptanalisis). Aplikasi berjalan offline saat digunakan, menyimpan akun dan riwayat aktivitas ke SQLite lokal, dan menyediakan mode non-interaktif `safelogin --benchmark`. Versi yang dikunci di `Cargo.toml` adalah **1.0.0**.

### A2. Apa tujuan utama project ini?

Tujuan yang tertulis di [README](../README.md) adalah:

1. Menunjukkan autentikasi multi-user yang tidak pernah menyimpan password sebagai plaintext.
2. Memakai crate kriptografi Rust yang terpelihara untuk primitive modern, bukan implementasi dari nol.
3. Membedakan fungsi empat algoritma melalui menu interaktif, termasuk kriptanalisis Vigenère untuk membuktikan kelemahan cipher klasik.
4. Menyediakan benchmark bawaan untuk mengukur latensi dan throughput.
5. Menjadi proyek tugas akhir yang bisa dijalankan, diuji, dan dipresentasikan.

### A3. Apakah seluruh implementasi memakai Rust? Bagian mana yang memakai crate?

Ya, logika aplikasi, antarmuka CLI, autentikasi, akses database, benchmark, dan kriptanalisis Vigenère ditulis dalam **Rust**. Primitive kriptografi modern memakai crate Rust: `argon2` 0.5.3, `sha2` 0.10.9, `hmac` 0.12.1, dan `rand_core` 0.6.4 (`OsRng`). SQLite diakses lewat `rusqlite` 0.32.1 dengan fitur `bundled`, sehingga kode C SQLite ikut dikompilasi ke binary. Tidak ada komponen Python, layanan jaringan, atau model AI eksternal.

### A4. Kenapa memakai crate untuk algoritma modern, tetapi Vigenère dan kriptanalisis ditulis sendiri?

- **Argon2id, SHA-256, HMAC** adalah primitive modern yang implementasinya rawan kesalahan halus (misalnya pengelolaan memori, padding, perbandingan constant-time). Memakai crate yang sudah teruji jauh lebih aman dan sesuai praktik baik.
- **Vigenère Cipher** sederhana dan justru menjadi bahan edukasi; menulisnya sendiri memperlihatkan aturan pergeseran, pelestarian kapitalisasi, dan karakter non-alfabet.
- **Kriptanalisis Vigenère** tidak disediakan oleh crate standar dan merupakan fitur analisis project, sehingga diimplementasikan penuh di `src/crypto/vigenere.rs` tanpa dependency baru.

### A5. Kenapa memilih Rust, SQLite, dan CLI? Kenapa tidak memakai framework seperti `clap`?

- **Rust** memberi keamanan memori, error handling eksplisit (`Result`), tooling `cargo fmt`/`clippy`/`test`, dan binary native yang bisa berjalan offline.
- **SQLite** tidak membutuhkan server, cukup satu file lokal, cocok untuk aplikasi CLI demo; fitur `bundled` membuat proyek tidak memerlukan instalasi SQLite terpisah.
- **CLI** mudah didemonstrasikan di terminal, ramah untuk mahasiswa, dan bisa diotomatiskan dengan input dialihkan untuk smoke test.
- **Tanpa `clap`/`dialoguer`:** hanya ada empat perintah CLI (`interactive`, `--benchmark`, `--help`, `--version`), sehingga parser manual di `src/cli.rs` cukup, mudah dipahami, mudah diuji, dan tidak menambah dependency.

### A6. Apakah aplikasi benar-benar offline? Kenapa versi 1.0.0 dan `Cargo.lock` penting?

Saat **berjalan**, aplikasi tidak melakukan koneksi jaringan sama sekali. Internet hanya dibutuhkan pada **build pertama** untuk mengunduh crate dari crates.io; setelah itu binary dapat dijalankan offline. Versi `1.0.0` dikunci di `Cargo.toml` dan ditampilkan di `--version`, banner, serta Help & About. `Cargo.lock` mengunci versi exact dependency (misalnya `anyhow 1.0.105`, `argon2 0.5.3`, `hmac 0.12.1`, `rusqlite 0.32.1`, `sha2 0.10.9`, `thiserror 2.0.21`). Fitur kriptanalisis dan benchmark **tidak menambah dependency** di `Cargo.toml`.

---

## B. Arsitektur dan Alur Program

### B1. Bagaimana alur eksekusi dari `main`?

`src/main.rs` memanggil `cli::parse_args`:

| Argumen | Aksi | Exit code normal/gagal |
|---|---|---|
| tidak ada | `app::run()` — buka database, tampilkan menu interaktif | `0` / `1` jika error runtime |
| `--benchmark` | `benchmark::run()` — tanpa membuka database | `0` / `1` jika benchmark gagal |
| `--help` atau `-h` | cetak `cli::usage(&program)` | `0` |
| `--version` atau `-V` | cetak `safelogin 1.0.0 (SafeLogin Kampus)` | `0` |
| argumen tidak dikenal / lebih dari satu | pesan `[GAGAL]` + usage ke stderr | `2` |

### B2. Bagaimana pembagian modul dan tanggung jawabnya?

| Lokasi | Tanggung jawab |
|---|---|
| `src/main.rs` | Entry point binary, dispatch perintah CLI, pemetaan exit code |
| `src/cli.rs` | Enum `Command`, parser argumen, teks bantuan, unit test parser |
| `src/app.rs` | Seluruh alur menu, aksi pengguna, pemanggilan layanan, pencatatan aktivitas |
| `src/auth/mod.rs` | `AuthService`: registrasi, login, logout, ubah akun, validasi username/password |
| `src/crypto/` | `argon2id.rs`, `sha256.rs`, `hmac.rs`, `vigenere.rs` (enkripsi, dekripsi, kriptanalisis), utilitas hex |
| `src/database/mod.rs` | Skema SQLite, query parameterized, transaksi, pemetaan error |
| `src/models/mod.rs` | Struct `User`, `ActivityLog`, konstanta label aktivitas |
| `src/ui/mod.rs` | Banner, menu, warna opsional, input baris, input rahasia |
| `src/benchmark.rs` | Pengukuran delapan operasi, statistik, laporan, unit test statistik |
| `tests/` | Integration test `crypto.rs` (21) dan `auth_database.rs` (9) |

### B3. Bagaimana alur menu utama dan menu pengguna?

Saat belum login, menu utama berisi `[1] Registrasi`, `[2] Login`, `[3] Help & About`, `[4] Keluar`. Setelah login berhasil, `current_user` berisi `Some(User)` dan menu berubah menjadi `[1] Account Management`, `[2] Cryptography Tools`, `[3] Activity History`, `[4] Logout`. Logout mencatat aktivitas, mengosongkan `current_user`, lalu kembali ke menu utama.

### B4. Bagaimana error handling dilakukan?

Ada dua lapis:

- **Error domain** memakai `thiserror`: `AuthError`, `DbError`, `Argon2Error`, `Sha256FileError`, `HmacError`, dan `VigenereError`. Pesannya berbahasa Indonesia dan ditampilkan lewat `ui::error`.
- **Error alur/aplikasi** memakai `anyhow::Result` dengan konteks (misalnya gagal membuka database atau input berakhir sebelum proses selesai). `main` menangkap error runtime, menampilkan `[GAGAL] Terjadi kesalahan: ...`, dan mengembalikan exit code gagal.
- Kesalahan input yang bisa dipulihkan (misalnya password lemah atau pilihan menu salah) tidak membuat aplikasi crash; pengguna kembali ke menu.

### B5. Di mana state sesi login disimpan? Apakah logout benar-benar menghapus sesi?

State sesi hanya berupa variabel `current_user: Option<User>` di memori proses `app::run()`. Tidak ada token sesi yang ditulis ke database atau file. Logout memanggil `auth.logout(user.id)` untuk mencatat aktivitas `Logout`, lalu mengatur `current_user = None`. Menutup aplikasi juga menghilangkan sesi karena tidak ada sesi persisten.

### B6. Kenapa logika dipisah ke `lib.rs` dan bagaimana aplikasi diuji tanpa UI?

`src/lib.rs` mengekspor modul publik (`auth`, `database`, `crypto`, `benchmark`, `cli`, `models`, `ui`, `app`) agar integration test di folder `tests/` dapat memanggil API publik seperti `AuthService`, `Database`, `vigenere::cryptanalyze`, dan `cli::parse_args` tanpa harus menjalankan menu interaktif. `main.rs` tetap tipis sebagai binary `safelogin`. Dengan pemisahan ini, 30 integration test dapat berjalan cepat dan deterministik; alur menu end-to-end diverifikasi terpisah lewat smoke test executable release.

---

## C. Autentikasi, Akun, Multi-user, Activity History, dan Database

### C1. Jelaskan alur registrasi.

1. Pengguna memilih `[1] Registrasi`, memasukkan username, password, dan konfirmasi password.
2. Aplikasi memeriksa konfirmasi sama.
3. `AuthService::register` memvalidasi dan menormalisasi username, memvalidasi kebijakan password, lalu mengecek apakah username sudah ada.
4. Password di-hash dengan Argon2id (salt acak baru).
5. Dalam satu transaksi, aplikasi menyisipkan baris `users` dan mencatat `Registrasi akun` di `activity_logs`; jika gagal, transaksi di-rollback.
6. Pengguna kembali ke menu utama dan harus login.

### C2. Jelaskan alur login. Apakah login gagal dicatat?

`AuthService::login` men-trim dan menormalkan username ke huruf kecil, menolak input kosong dengan `InvalidCredentials`, mengambil `(User, password_hash)` berdasarkan username, lalu memverifikasi password dengan Argon2id. Jika cocok, aplikasi mencatat `Login` dan mengembalikan `User`. Jika username tidak ada atau password salah, hasilnya sama-sama `InvalidCredentials` (`Username atau password salah.`) dan **tidak ada log aktivitas** yang ditambahkan. Integration test `login_rejects_wrong_password_unknown_user_and_empty_input` memverifikasi bahwa riwayat tetap hanya berisi registrasi setelah login gagal.

### C3. Kenapa pesan login gagal dibuat umum? Apakah itu menutup celah timing?

Pesan umum mencegah **username enumeration** lewat pesan error: penyerang tidak bisa membedakan "username tidak ada" dari "password salah". Namun ini **belum** menutup celah timing: jika username tidak ada, aplikasi langsung mengembalikan error tanpa menjalankan Argon2id; jika username ada tetapi password salah, Argon2id dijalankan (sekitar 24 ms pada mesin verifikasi). Perbedaan waktu secara teori dapat diamati. Keterbatasan ini dicatat eksplisit di README bagian Keterbatasan Keamanan.

### C4. Apa aturan validasi username dan password? Kenapa password tidak di-trim?

| Input | Aturan |
|---|---|
| Username | Setelah `trim` dan huruf kecil: 3–30 karakter, diawali huruf ASCII, hanya huruf/angka/underscore (`_`), unik tanpa membedakan huruf besar/kecil |
| Password akun | 8–128 karakter, minimal satu huruf ASCII dan satu angka ASCII, tidak di-trim; konfirmasi harus sama |
| Password baru | Wajib lolos kebijakan, tidak boleh sama dengan password saat ini, dan harus dikonfirmasi |
| Password alat Argon2id | Cukup tidak kosong (alat demonstrasi umum, bukan kebijakan akun) |

Password tidak di-trim karena spasi bisa menjadi bagian sah dari password dan memangkasnya diam-diam akan mengubah rahasia yang dimaksud pengguna. Username boleh di-trim karena bersifat identitas publik dan dinormalisasi untuk konsistensi.

### C5. Bagaimana ubah username dan password diamankan?

- **Ubah username:** meminta username baru dan password saat ini; memvalidasi username baru, menolak jika sama dengan username sekarang (setelah normalisasi) atau sudah dipakai pengguna lain, dan memverifikasi password saat ini dengan Argon2id sebelum update + log `Ubah username` dalam satu transaksi. Sesi diperbarui dengan data pengguna terbaru.
- **Ubah password:** meminta password saat ini, password baru, dan konfirmasi; memeriksa konfirmasi, kebijakan password, password saat ini, dan menolak password baru yang sama dengan password saat ini. Password baru di-hash ulang dengan salt baru, lalu update + log `Ubah password` dalam satu transaksi.

### C6. Bagaimana isolasi data antar pengguna dijamin?

Sesi menyimpan `User` yang sedang login. Semua aksi pengguna memakai `user.id` dari sesi itu: profil diambil lewat `get_user(user_id)`, riwayat lewat `get_activity_logs(user_id)` dengan query `WHERE user_id = ?1`, dan pencatatan alat kriptografi memakai `user.id` tersebut. Tidak ada menu untuk memilih atau mengetik ID pengguna lain. Integration test `activity_logs_and_data_access_are_isolated_per_user` membuktikan riwayat Alice dan Bob tidak saling tercampur. Perlu dicatat: ini isolasi di **level aplikasi**; siapa pun yang membuka file database langsung tetap bisa membaca data semua pengguna.

### C7. Apakah ada peran admin? Apakah pengguna bisa melihat data pengguna lain?

Tidak ada peran admin, superuser, atau panel manajemen pengguna. Aplikasi hanya membedakan "belum login" dan "sedang login sebagai satu pengguna". Tidak ada fitur untuk melihat daftar pengguna, mengganti password pengguna lain, atau melihat riwayat pengguna lain dari dalam aplikasi.

### C8. Apa saja yang dicatat di Activity History? Kapan verifikasi valid/tidak valid dicatat?

Tabel `activity_logs` hanya menyimpan `user_id`, label `activity`, dan `created_at` (UTC). Label yang didefinisikan di `src/models/mod.rs`:

- Akun: `Registrasi akun`, `Login`, `Logout`, `Ubah username`, `Ubah password`.
- Alat kriptografi: `Argon2id (hash)`, `Argon2id (verifikasi)`, `SHA-256 (teks)`, `SHA-256 (file)`, `HMAC-SHA-256 (generate)`, `HMAC-SHA-256 (verifikasi)`, `Vigenere Cipher (enkripsi)`, `Vigenere Cipher (dekripsi)`, `Vigenere Cipher (kriptanalisis)` — semuanya berawalan `Alat kriptografi: `.

Aturan pencatatan:

- Operasi yang **berhasil** dicatat (hash, generate, enkripsi/dekripsi, kriptanalisis, hash teks/file).
- Verifikasi Argon2id dan verifikasi HMAC dicatat untuk **hasil `Ok(true)` maupun `Ok(false)`** selama format input valid — jadi `COCOK`/`TIDAK COCOK` dan `HMAC VALID`/`HMAC TIDAK VALID` sama-sama menambah satu log.
- Input kosong, format hash tidak valid, format HMAC bukan 64 hex, atau operasi yang gagal karena error validasi **tidak dicatat**.

### C9. Kenapa data sensitif tidak boleh masuk log? Apa yang sengaja tidak dicatat?

Activity History dimaksudkan sebagai jejak audit ringan, bukan tempat menyimpan rahasia. Label aktivitas bersifat tetap dan tidak pernah memuat password, secret key, pesan, plaintext, ciphertext, kunci Vigenère, encoded hash, nilai HMAC, atau output kriptografi. Dengan begitu, siapa pun yang bisa melihat Activity History atau file database tidak mendapat rahasia tambahan dari log. Ini juga sebabnya verifikasi yang gagal format tidak dicatat: aplikasi tidak menyimpan nilai inputnya.

### C10. Jelaskan skema SQLite, foreign key, dan index.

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

CREATE INDEX IF NOT EXISTS idx_activity_logs_user_id
    ON activity_logs(user_id, id DESC);
```

- `users.username` memiliki constraint `UNIQUE`; karena aplikasi selalu menormalkan username ke huruf kecil, keunikan menjadi tidak sensitif huruf besar/kecil.
- `password_hash` menyimpan encoded hash Argon2id, bukan password asli.
- `activity_logs.user_id` merujuk `users.id` dengan `ON DELETE CASCADE`.
- `PRAGMA foreign_keys = ON;` dijalankan setiap kali koneksi dibuka (`Database::from_connection`), karena SQLite tidak mengaktifkan foreign key secara default.
- Index `(user_id, id DESC)` mempercepat query riwayat milik satu pengguna yang diurutkan terbaru lebih dulu.

### C11. Bagaimana SQL injection dicegah?

Semua query yang melibatkan nilai dari pengguna memakai **parameter terikat** (`?1`, `?2`, ...) melalui `rusqlite::params!`, misalnya `WHERE username = ?1`, `INSERT INTO users (username, password_hash) VALUES (?1, ?2)`, dan `INSERT INTO activity_logs (user_id, activity) VALUES (?1, ?2)`. Tidak ada nilai pengguna yang disisipkan dengan konkatenasi string ke SQL. Teks skema adalah konstanta statis.

### C12. Kenapa operasi akun memakai transaksi? Bagaimana jika pencatatan log gagal?

Registrasi, ubah username, dan ubah password mengubah tabel `users` sekaligus menambah baris di `activity_logs`. Keduanya dibungkus transaksi agar atomik: jika salah satu gagal, perubahan dibatalkan dan database tidak berada dalam keadaan "akun berubah tetapi log hilang" atau sebaliknya. Untuk aktivitas alat kriptografi, operasi kriptografinya tidak berada di database; setelah berhasil, `record_crypto_activity` mencoba mencatat log. Jika pencatatan gagal, aplikasi menampilkan peringatan `Aktivitas berhasil, tetapi riwayat aktivitas gagal dicatat.` Logout juga tetap mengosongkan sesi meskipun pencatatan `Logout` gagal, dengan peringatan.

### C13. Bagaimana waktu disimpan? Apa yang terjadi jika database dihapus atau password lupa?

Waktu memakai default SQLite `strftime('%Y-%m-%d %H:%M:%f', 'now')` yang menghasilkan timestamp UTC berformat `YYYY-MM-DD HH:MM:SS.mmm`; UI memberi label `(UTC)`. Untuk mengulang demo dari awal, tutup aplikasi lalu hapus file database (atau pakai `SAFELOGIN_DB_PATH` ke file lain); saat dijalankan lagi, skema dibuat otomatis. Tidak ada fitur lupa password atau reset password — satu-satunya cara adalah menghapus database demo. Aplikasi juga belum memiliki migrasi skema berversi.

---

## D. Argon2id

### D1. Apa itu Argon2id dan kenapa cocok untuk password?

Argon2id adalah fungsi derivasi kunci/fungsi hash password pemenang Password Hashing Competition dan direkomendasikan untuk penyimpanan password (RFC 9106). Argon2id adalah varian hibrida: sebagian pass pertama data-independent (seperti Argon2i, lebih tahan side-channel) dan sisanya data-dependent (seperti Argon2d, lebih tahan terhadap serangan tradeoff GPU). Sifat pentingnya: **satu arah**, **memory-hard**, **salted**, dan sengaja mahal secara komputasi sehingga memperlambat brute-force.

### D2. Parameter apa yang dipakai dan bagaimana keamanannya?

`Argon2::default()` dari crate `argon2` 0.5 menghasilkan Argon2id v1.3 (`v=19`) dengan:

| Parameter | Nilai |
|---|---|
| Memori (`m`) | 19.456 KiB (19 MiB) |
| Iterasi (`t`) | 2 |
| Paralelisme (`p`) | 1 |
| Panjang output | 32 byte (256 bit) |
| Salt | 16 byte acak dari `OsRng` |
| Format simpan | encoded PHC `$argon2id$v=19$m=19456,t=2,p=1$<salt>$<hash>` |

Parameter ini adalah default crate dan sejalan dengan salah satu opsi minimum yang direkomendasikan OWASP untuk Argon2id. Pada mesin verifikasi, satu hash memakan sekitar **24 ms**. Untuk produksi, parameter sebaiknya dikalibrasi ke target waktu yang lebih tinggi (misalnya ratusan milidetik) sesuai kemampuan server.

### D3. Apa fungsi salt? Kenapa hash password yang sama selalu berbeda?

Salt adalah nilai acak yang ditambahkan ke password sebelum hashing. Fungsinya:

- membuat hash password yang sama **berbeda** setiap kali dibuat, sehingga tidak bisa dibandingkan langsung antar pengguna;
- menggagalkan **rainbow table** yang dibuat sebelumnya;
- memaksa penyerang menghitung ulang per salt.

Di aplikasi, salt 16 byte dihasilkan dari `OsRng` setiap pemanggilan `hash_password`. Test `argon2id_uses_unique_random_salt_for_each_hash` memverifikasi dua hash dari `"PasswordSama1"` berbeda, tetapi keduanya tetap lolos verifikasi untuk password yang sama.

### D4. Bagaimana verifikasi bisa berhasil jika salt berbeda tiap hash?

Salt, parameter (`m`, `t`, `p`), versi, dan digest disimpan di dalam **encoded hash** PHC. Saat verifikasi, `verify_password` mem-parse encoded hash, mengambil salt dan parameter dari situ, lalu menjalankan Argon2id atas password yang dimasukkan dan membandingkan hasilnya dengan digest. Jadi aplikasi tidak perlu menyimpan salt di kolom terpisah.

### D5. Kenapa password tidak boleh di-hash dengan SHA-256? Bandingkan dengan Argon2id.

| Aspek | SHA-256 | Argon2id |
|---|---|---|
| Kecepatan | Sangat cepat, miliaran/dijutaan hash per detik di GPU | Sengaja lambat dan butuh memori |
| Salt bawaan | Tidak ada | Ada, acak per password |
| Ketahanan brute-force/GPU | Rendah untuk password lemah | Tinggi karena memory-hard |
| Kegunaan di project | Sidik jari data (teks/file) | Menyimpan & memverifikasi password |

SHA-256 tidak salah secara kriptografis; ia hanya dirancang untuk cepat. Untuk password, kecepatan justru merugikan karena penyerang dapat mencoba banyak tebakan dengan cepat. Karena itu password akun selalu memakai Argon2id; SHA-256 hanya tersedia sebagai alat hash data.

### D6. Kenapa Argon2id lambat? Apakah lamanya bisa diatur?

Argon2id harus mengisi dan mengakses memori 19 MiB sebanyak 2 iterasi per hash. Kebutuhan memori inilah yang membuat serangan paralel massal di GPU/ASIC menjadi mahal dan tidak hemat biaya. Lamanya bisa diatur lewat parameter `m`, `t`, `p`, dan panjang output. Project ini memakai default crate `argon2` 0.5; jika ingin lebih kuat, parameter dapat dinaikkan, dengan konsekuensi login dan benchmark menjadi lebih lambat. Di benchmark release, Argon2id hash rata-rata **24,418 ms** dan verifikasi **23,192 ms** pada mesin verifikasi.

### D7. Apa yang divalidasi saat verifikasi hash? Apa pelajaran dari bug hash terpotong?

`verify_password` di `src/crypto/argon2id.rs`:

1. Menolak password kosong (`EmptyPassword`).
2. Men-trim encoded hash; jika kosong atau gagal di-parse sebagai encoded PHC → `InvalidHash`.
3. Memastikan algoritma adalah **`argon2id`** (bukan varian Argon2 lain).
4. Memastikan panjang digest hasil parse **tepat 32 byte**.
5. Memverifikasi password memakai `Argon2::default().verify_password`; password salah → `Ok(false)`, error lain → `InvalidHash`.

Pelajaran dari bug: test `argon2id_rejects_empty_and_invalid_input` sempat gagal karena encoded hash yang dipotong satu karakter di ujung masih diterima crate `argon2` sebagai hash valid (base64 padding bits). Perbaikannya adalah pemeriksaan eksplisit algoritma dan panjang digest 32 byte di atas. Ini menunjukkan pentingnya validasi format di lapisan aplikasi, bukan hanya mengandalkan parser library.

### D8. Apakah password/secret dihapus dari memori (zeroize)? Apakah Argon2id menjamin akun aman?

Tidak. Rust `String` untuk password/secret tidak di-zeroize secara eksplisit; isinya bisa bertahan di memori sampai proses berakhir atau dialokasikan ulang, dan secara teori bisa terbaca lewat swap/core dump. Input tersembunyi hanya mencegah tampilan di terminal. Argon2id juga bukan jaminan mutlak: ia memperlambat brute-force jika database bocor, tetapi tidak menghentikan password lemah, phishing, malware, atau akses ke memori proses. Aplikasi belum memiliki rate limiting, 2FA, atau penguncian akun.

---

## E. SHA-256

### E1. Apa itu SHA-256 dan apa sifat-sifatnya?

SHA-256 adalah fungsi hash kriptografis yang menghasilkan digest 256-bit (32 byte) dari input byte apa pun. Sifat utamanya:

- **Deterministik:** input sama → digest sama.
- **Satu arah (preimage resistant):** tidak bisa dibalik menjadi input asli.
- **Sensitif (avalanche effect):** perubahan kecil pada input mengubah digest secara drastis.
- **Cepat** dan tidak membutuhkan kunci.
- **Collision resistant** untuk kebutuhan praktis saat ini; tidak ada collision praktis yang diketahui untuk SHA-256.

### E2. Kenapa output SHA-256 berupa 64 karakter hexadecimal?

Setiap byte direpresentasikan oleh dua digit hex (0–9, a–f). Karena digest 32 byte, panjangnya 32 × 2 = **64 karakter hex lowercase**. Utilitas `encode_hex` di `src/crypto/mod.rs` melakukan konversi ini. Format lowercase menjadikan output konsisten dan mudah dibandingkan.

### E3. Bagaimana hash file streaming bekerja dan kenapa tidak dimuat sekaligus?

`sha256::hash_file` membuka file, membungkusnya dengan `BufReader`, lalu membaca ke buffer `[u8; 64 * 1024]` (64 KiB) dalam loop dan memanggil `hasher.update(&buffer[..bytes_read])` sampai EOF. File **tidak pernah dimuat seluruhnya ke memori**, sehingga file besar tetap hemat RAM. Teks di-hash lewat `hash_text` sebagai byte UTF-8 (`hash_bytes`). Test `sha256_file_hashes_streaming_large_file` membandingkan hash file 200.000 byte dengan `hash_bytes` atas data yang sama.

### E4. Kenapa file kosong valid? Kenapa `abc` dan `abc\n` menghasilkan hash berbeda?

File kosong adalah input byte yang sah sepanjang 0 byte; hash-nya adalah nilai standar SHA-256 dari string kosong: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`. Hash bekerja atas **byte mentah**, sehingga `abc` (3 byte) dan `abc\n` (4 byte) adalah input berbeda dan menghasilkan digest berbeda. Saat demo, `contoh.txt` harus dibuat dengan `-NoNewline` (PowerShell) atau `printf 'abc'` agar isinya persis `abc` dan hash-nya sama dengan hash teks `abc`: `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`.

### E5. Apakah SHA-256 dipakai untuk menyimpan password atau menjaga integritas database?

Tidak keduanya. Password akun memakai Argon2id. SHA-256 hanya dipakai sebagai alat di menu Cryptography Tools, di benchmark, dan di test. Database SQLite tidak diberi checksum atau tanda tangan SHA-256; integritas file database tidak dilindungi aplikasi. Ini keterbatasan yang didokumentasikan.

### E6. Seberapa cepat SHA-256 di benchmark?

Pada benchmark release di mesin verifikasi (`docs/bukti/benchmark_release.txt`):

| Operasi | Ukuran | Iterasi | Rata-rata | Median | Throughput |
|---|---:|---:|---:|---:|---:|
| SHA-256 teks/byte | 1,0 MiB | 20 | 0,680 ms | 0,675 ms | 1470,22 MiB/s |
| SHA-256 file (streaming) | 8,0 MiB | 3 | 11,528 ms | 7,466 ms | 693,96 MiB/s |

Angka ini spesifik untuk perangkat keras tersebut dan tidak boleh dianggap konstanta. Kategori "teks/byte" di benchmark sebenarnya memanggil `hash_bytes` atas buffer 1 MiB; kategori file melibatkan I/O disk/cache sehingga lebih lambat dan bervariasi.

---

## F. HMAC-SHA-256

### F1. Apa itu HMAC-SHA-256 dan bedanya dengan SHA-256?

HMAC (Hash-based Message Authentication Code) adalah kode autentikasi pesan yang menggabungkan fungsi hash (di sini SHA-256) dengan **secret key**. HMAC-SHA-256 membuktikan dua hal: pesan tidak berubah (**integritas**) dan pihak yang membuat HMAC mengetahui secret key yang sama (**autentisitas**). Berbeda dengan SHA-256 biasa yang hanya menghasilkan sidik jari tanpa kunci, HMAC membutuhkan secret key. Secara ringkas:

```text
HMAC(K, m) = H( (K' XOR opad) || H( (K' XOR ipad) || m ) )
```

dengan `H = SHA-256`, `K'` adalah key yang dinormalisasi ke ukuran blok, dan `opad`/`ipad` adalah konstanta padding.

### F2. Apa bedanya HMAC dengan enkripsi?

HMAC **tidak menyembunyikan pesan**; pesan asli tetap bisa dibaca. HMAC hanya memberi bukti integritas dan keaslian. Enkripsi (seperti Vigenère atau cipher modern) menyembunyikan isi pesan. Di aplikasi, HMAC dipakai untuk generate dan verifikasi nilai autentikasi; tidak ada fitur enkripsi data akun.

### F3. Bagaimana alur generate dan verifikasi HMAC di aplikasi? Apa format nilai HMAC?

- **Generate HMAC:** pengguna memasukkan pesan (terlihat) dan secret key (tersembunyi di terminal interaktif). Aplikasi menolak pesan atau key kosong, menghitung HMAC-SHA-256 dengan `Hmac<Sha256>`, lalu menampilkan 64 karakter hex lowercase. Aktivitas `Alat kriptografi: HMAC-SHA-256 (generate)` dicatat.
- **Verifikasi HMAC:** pengguna memasukkan pesan, secret key, dan nilai HMAC yang diharapkan. Nilai yang diharapkan di-trim, harus **tepat 64 karakter hex** (0–9, a–f, A–F; huruf besar/kecil diterima), lalu di-decode menjadi 32 byte. Aplikasi menghitung HMAC dan membandingkannya dengan `Mac::verify_slice`; hasilnya `Ok(true)` → `HMAC VALID`, `Ok(false)` → `HMAC TIDAK VALID`. Input kosong atau format salah menghasilkan error dan tidak dicatat; hasil valid/tidak valid sama-sama dicatat sebagai `Alat kriptografi: HMAC-SHA-256 (verifikasi)`.

Contoh RFC 4231 Test Case 2: pesan `what do ya want for nothing?`, secret key `Jefe` → `5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843`.

### F4. Kenapa verifikasi HMAC perlu constant-time?

Jika perbandingan HMAC dilakukan dengan `==` biasa atau loop yang berhenti di byte pertama yang berbeda, waktu eksekusi bisa membocorkan seberapa banyak byte awal yang cocok. Penyerang yang bisa mengukur waktu respons secara teori dapat menebak HMAC byte demi byte (timing attack). Aplikasi memakai `Mac::verify_slice` dari crate `hmac` yang membandingkan digest secara **constant-time** di atas 32 byte hasil decode.

### F5. Apakah verifikasi HMAC yang tidak valid tetap dicatat? Kenapa?

Ya. Selama format input valid (pesan dan secret key tidak kosong, nilai HMAC 64 karakter hex), `hmac_verify_action` mencatat `Alat kriptografi: HMAC-SHA-256 (verifikasi)` untuk hasil `HMAC VALID` maupun `HMAC TIDAK VALID`. Alasannya: riwayat aktivitas mencatat bahwa pengguna **menjalankan verifikasi**, bukan hanya hasil yang sukses. Yang dicatat hanya label dan waktu; pesan, secret key, dan nilai HMAC tidak pernah disimpan. Smoke test di `docs/bukti/smoke_test.txt` menunjukkan dua baris `HMAC-SHA-256 (verifikasi)` untuk satu uji valid dan satu uji tidak valid.

### F6. Bagaimana HMAC diuji dan seberapa kuat buktinya?

Pengujian HMAC memakai test vector resmi **RFC 4231**:

- Test Case 1 (key 20 byte `0x0b`, data `"Hi There"`) — `tests/crypto.rs`.
- Test Case 2 (key `"Jefe"`, data `"what do ya want for nothing?"`) — `tests/crypto.rs` dan contoh UI.
- Test Case 3 (key biner 20 byte `0xaa`, data 50 byte `0xdd`) — unit test di `src/crypto/hmac.rs`.
- Test Case 6 (key 131 byte, lebih panjang dari block size 64 byte) — unit test di `src/crypto/hmac.rs`.

Selain itu diuji: case-insensitive dan spasi pada nilai HMAC, deteksi perubahan pesan/key/HMAC, penolakan input kosong, dan format yang bukan 64 hex/karakter non-hex. Ini bukti kuat bahwa implementasi pemanggilan crate HMAC dan penanganan format sudah benar.

### F7. Apakah HMAC mencegah replay attack? Apakah secret key disimpan di database?

HMAC **tidak** mencegah replay attack: siapa pun yang menangkap pasangan pesan dan HMAC yang valid dapat mengirimkannya ulang, dan verifikasi akan tetap `VALID`. Untuk mencegah replay, protokol harus menambahkan nonce, timestamp, atau nomor urut yang dicek satu kali di sisi penerima — fitur itu tidak ada di SafeLogin Kampus. Secret key juga tidak disimpan di database; pengguna memasukkannya setiap kali memakai alat HMAC, input disembunyikan di terminal interaktif, tidak dicatat di log, dan tidak ditulis ke file. Benchmark memakai key dummy tetap `benchmark-secret-key` yang bukan rahasia pengguna.

---

## G. Vigenère Cipher

### G1. Apa itu Vigenère Cipher dan bagaimana rumusnya?

Vigenère Cipher adalah cipher substitusi polialfabetik klasik. Setiap huruf plaintext digeser sesuai huruf kunci yang berulang. Dengan huruf A=0, B=1, ..., Z=25:

```text
Enkripsi: C_i = (P_i + K_(i mod L)) mod 26
Dekripsi: P_i = (C_i - K_(i mod L) + 26) mod 26
```

dengan `L` adalah panjang kunci. Kunci berulang untuk setiap huruf alfabet; karakter non-alfabet tidak menggeser posisi kunci.

### G2. Bagaimana aturan implementasi di SafeLogin Kampus?

- Hanya huruf `A-Z` dan `a-z` yang digeser.
- Huruf besar/kecil dipertahankan: `A` tetap huruf besar, `a` tetap huruf kecil.
- Spasi, angka, tanda baca, dan karakter non-ASCII (misalnya `é`) tidak diubah dan **tidak memajukan posisi kunci**.
- Kunci tidak boleh kosong dan hanya boleh berisi huruf `A-Z`/`a-z`; spasi, angka, dan simbol ditolak (`InvalidKey`).
- Kunci tidak peka huruf besar/kecil (`LEMON` sama dengan `lemon`).
- Teks kosong ditolak (`EmptyText`).
- Untuk input Unicode, hanya karakter ASCII alfabet yang diubah; karakter lain diteruskan apa adanya.

### G3. Buktikan `Attack at dawn!` + `LEMON` menjadi `Lxfopv ef rnhr!`.

Ambil huruf alfabet saja dan posisinya: `A t t a c k a t d a w n` dengan kunci berulang `L E M O N L E M O N L E M` (A=0, L=11 → 0+11=11=L; t=19, E=4 → 23=x; t=19, M=12 → 31 mod 26=5=f; dan seterusnya). Spasi dan `!` disalin apa adanya tanpa memajukan kunci. Hasilnya `Lxfopv ef rnhr!`. Vektor klasik standar juga diuji: `ATTACKATDAWN` + `LEMON` → `LXFOPVEFRNHR` di `vigenere_matches_standard_vector`.

### G4. Apa aturan kunci? Apakah enkripsi membatasi panjang kunci 20?

Kunci enkripsi/dekripsi: tidak kosong, hanya huruf ASCII, tidak peka huruf besar/kecil, dan **tidak dibatasi 20 karakter** — selama hanya huruf, kunci sepanjang apa pun diterima. Batas 20 karakter hanya berlaku untuk **kriptanalisis otomatis**, karena analisis statistik membutuhkan cukup banyak huruf per kolom. Jika kunci enkripsi lebih panjang dari batas yang dicari kriptanalisis, fitur kriptanalisis tidak dijamin menemukannya.

### G5. Apakah Vigenère Cipher aman? Kenapa masih dipakai di project ini?

Tidak aman untuk melindungi data modern. Vigenère adalah cipher klasik yang dapat dipecahkan dengan Kasiski examination dan analisis frekuensi karena kunci berulang; pola statistik bahasa tetap muncul di tiap kolom. Di project ini Vigenère dipakai **untuk edukasi** dan justru dilengkapi kriptanalisis otomatis untuk membuktikan kelemahannya. Vigenère tidak dipakai untuk menyimpan password atau melindungi database.

### G6. Kenapa label UI memakai `Vigenere` (tanpa aksen)?

Agar aman di semua terminal dan lingkungan Windows yang encoding-nya bisa berbeda; karakter `è` bisa menampilkan mojibake atau bermasalah pada terminal tertentu. Karena itu seluruh label di `src/` dan menu aplikasi memakai ASCII `Vigenere`. Dokumen penjelasan boleh memakai `Vigenère` dengan catatan penulisan seperti di README.

### G7. Apakah enkripsi/dekripsi yang gagal dicatat? Bagaimana dengan teks dengan angka/Unicode?

Enkripsi/dekripsi hanya dicatat ke Activity History jika **berhasil** (`Ok`); jika teks kosong atau kunci tidak valid, aplikasi menampilkan `[GAGAL] Gagal memproses teks: ...` dan tidak mencatat aktivitas. Teks dengan angka, tanda baca, dan Unicode diuji di `vigenere_roundtrip_with_digits_punctuation_and_unicode`: `07:30`, `A-12!`, dan `é` tetap utuh, sedangkan huruf ASCII berubah dan bisa didekripsi kembali ke teks asal.

---

## H. Kriptanalisis Vigenère

### H1. Apa fitur kriptanalisis dan di mana menunya?

Fitur ini memulihkan kunci dan plaintext dari ciphertext Vigenère **tanpa mengetahui kunci terlebih dahulu**. Menu: **Cryptography Tools → [4] Vigenere Cipher → [3] Kriptanalisis ciphertext**. Output menampilkan `Jumlah huruf`, `Panjang kunci`, `Kunci terdeteksi`, `Model bahasa` (`Indonesia` atau `Inggris`), dan plaintext hasil dekripsi. Jika berhasil, aktivitas `Alat kriptografi: Vigenere Cipher (kriptanalisis)` dicatat tanpa menyimpan ciphertext, kunci, atau plaintext.

### H2. Kenapa disebut implementasi penuh di Rust? Apakah memakai Python/AI?

Seluruh algoritma kriptanalisis ada di `src/crypto/vigenere.rs` dalam Rust murni: penghitungan huruf, Kasiski examination, Index of Coincidence, chi-square, model frekuensi bahasa, penalti panjang kunci, dan dekripsi akhir. Tidak ada pemanggilan `classic.py`, tidak ada Python, tidak ada layanan jaringan, tidak ada model bahasa statistik eksternal/ML, dan tidak ada dependency crate baru. Model "bahasa" yang dipakai hanyalah dua tabel frekuensi huruf statis (Indonesia dan Inggris) di file yang sama.

### H3. Jelaskan gambaran besar tahapan kriptanalisis.

1. **Ekstraksi huruf:** ambil semua huruf ASCII `A-Z`/`a-z`, ubah ke huruf besar, petakan ke angka 0–25. Karakter lain diabaikan untuk statistik tetapi tetap dipertahankan saat dekripsi akhir.
2. **Validasi panjang:** tolak teks kosong dan ciphertext dengan huruf alfabet < 50.
3. **Kandidat panjang kunci:** hitung Index of Coincidence per panjang kunci dan skor Kasiski; kumpulkan kandidat panjang kunci hingga `min(20, huruf/4)`.
4. **Pemulihan kunci per kandidat & model bahasa:** untuk setiap model (Indonesia, Inggris) dan setiap panjang kunci kandidat, cari pergeseran terbaik tiap kolom dengan chi-square, bentuk kunci, lalu kecilkan ke periode minimalnya.
5. **Penilaian akhir:** dekripsi huruf dengan kunci kandidat, hitung chi-square plaintext terhadap model, tambahkan penalti panjang kunci `(panjang_kunci - 1) × ln(jumlah_huruf)`, pilih skor terkecil.
6. **Dekripsi output:** dekripsi ciphertext **asli** dengan kunci terbaik memakai fungsi `decrypt` yang sama, sehingga kapitalisasi dan karakter non-alfabet dipertahankan.

### H4. Apa itu Kasiski examination dan bagaimana implementasinya?

Kasiski examination memanfaatkan fakta bahwa pada Vigenère, kemunculan berulang trigram (atau fragmen) yang sama sering berada pada jarak yang merupakan kelipatan panjang kunci. Implementasi di `kasiski_scores`:

- Menyimpan posisi semua trigram (jendela 3 huruf) dalam `HashMap<(u8,u8,u8), Vec<usize>>`.
- Untuk pasangan kemunculan **berurutan** dari trigram yang sama, menghitung jarak `distance = posisi_berikut - posisi_sekarang`.
- Untuk setiap panjang kunci kandidat `L` (2..=`max_key_length`), skor `L` bertambah jika `distance` habis dibagi `L`.

Panjang kunci yang skornya > 0 dimasukkan sebagai kandidat. Skor ini bersifat petunjuk, bukan kepastian; karena itu kandidat dari IoC juga selalu diuji.

### H5. Apa itu Index of Coincidence? Tuliskan rumusnya.

Index of Coincidence (IoC) mengukur peluang dua huruf acak dari teks (diambil tanpa pengembalian) identik. Untuk satu kolom berisi `N` huruf dengan frekuensi `n_i` untuk huruf ke-i:

```text
IoC = Σ n_i (n_i - 1) / (N (N - 1))
```

Nilai IoC teks acak seragam 26 huruf sekitar 1/26 ≈ 0,0385; teks bahasa alami (Inggris) sekitar 0,0667; bahasa Indonesia cenderung lebih tinggi karena distribusi hurufnya lebih timpang. Jika panjang kunci benar, kolom berisi huruf-huruf yang telah digeser dengan pergeseran tetap, sehingga distribusinya mirip bahasa asli dan IoC-nya tinggi. Implementasi `average_column_ioc` memecah teks menjadi `key_length` kolom dan merata-ratakan IoC kolom yang panjangnya ≥ 2.

### H6. Bagaimana Kasiski dan IoC dipakai memilih kandidat panjang kunci?

`candidate_key_lengths` menggabungkan:

1. panjang 1 (selalu dicoba),
2. **6 panjang teratas** berdasarkan rata-rata IoC kolom,
3. semua panjang dengan skor Kasiski > 0 (dari 2 hingga `max_key_length`).

Daftar lalu diurutkan dan diduplikasi. Semua kandidat dievaluasi dengan skor akhir chi-square + penalti, bukan langsung dipilih dari IoC/Kasiski saja. Kandidat dibatasi `max_key_length = min(20, max(1, jumlah_huruf / 4))`; pada ciphertext demo 373 huruf, batasnya 20.

### H7. Bagaimana chi-square memulihkan pergeseran tiap kolom?

Untuk kolom ke-`j` pada panjang kunci `L`, aplikasi menghitung frekuensi huruf ciphertext di kolom tersebut (huruf pada indeks `j, j+L, j+2L, ...`). Lalu untuk setiap kemungkinan pergeseran `s` dari 0 sampai 25:

```text
χ²(s) = Σ_{p=0..25} (O_p - E_p)² / E_p
```

dengan `O_p = count_cipher[(p + s) mod 26]` (jumlah huruf ciphertext yang jika digeser balik `s` menjadi plaintext `p`) dan `E_p = probabilitas_model[p] × panjang_kolom`. Pergeseran dengan chi-square terkecil dipilih sebagai huruf kunci kolom itu. Karena ciphertext = plaintext + pergeseran, menggeser balik dengan `s` yang benar membuat distribusi kolom mendekati distribusi bahasa.

### H8. Bagaimana model bahasa Indonesia dan Inggris dipilih?

Terdapat dua tabel frekuensi huruf 26 huruf: `INDONESIAN_FREQUENCIES` dan `ENGLISH_FREQUENCIES`, masing-masing dinormalisasi agar totalnya 1. Untuk **setiap** model, aplikasi mengulang seluruh kandidat panjang kunci: memulihkan kunci memakai model itu, mendekripsi huruf, lalu menghitung chi-square seluruh plaintext terhadap model tersebut dan menambahkan penalti panjang kunci. Pasangan (model, kunci) dengan skor terkecil dipilih; label `Model bahasa` yang ditampilkan adalah model pemenang. Jadi pemilihan bahasa dan kunci dilakukan bersama berdasarkan kecocokan statistik, bukan deteksi bahasa semantik.

### H9. Apa itu penalti BIC dan kenapa diperlukan?

Skor akhir kandidat adalah:

```text
skor = chi_square(plaintext, model) + (panjang_kunci - 1) × ln(jumlah_huruf)
```

Makin panjang kunci, makin banyak parameter (huruf kunci) yang dipakai, sehingga model lebih fleksibel dan chi-square bisa turun hanya karena **overfitting** terhadap noise, bukan karena kunci benar. Penalti `(panjang_kunci - 1) × ln(N)` mengikuti gagasan Bayesian Information Criterion (BIC): menghukum kompleksitas tambahan. Jika skor dua kandidat sama dalam toleransi `1e-9`, kandidat dengan panjang kunci lebih pendek dipilih. Perlu jujur: ini **penalti bergaya BIC**, bukan klaim likelihood statistik penuh; tujuannya praktis untuk menekan overfitting.

### H10. Kenapa panjang kunci diminimalkan? Contohnya?

Setelah kunci mentah sepanjang `L` dipulihkan, `minimal_period` mencari periode terkecil `p` yang membagi habis `L` dan memenuhi `key[i] == key[i mod p]` untuk semua posisi. Contoh: kunci mentah `ABCABC` (L=6) memiliki periode minimal 3 → `ABC`; `AAAA` → `A`. Ini mencegah kandidat panjang kunci berlebih (misalnya 12) yang sebenarnya hanya pengulangan kunci 6, dan panjang setelah diminimalkan dipakai untuk menghitung penalti serta ditampilkan sebagai `Panjang kunci`.

### H11. Kenapa minimal 50 huruf dan disarankan 200+? Bagaimana batas panjang kunci dihitung?

Kriptanalisis frekuensi butuh cukup banyak sampel per kolom. Dengan 50 huruf dan kunci 20 huruf, hanya ada 2–3 huruf per kolom — terlalu sedikit untuk statistik yang andal. Karena itu:

- Minimal **50 huruf alfabet** agar fitur bisa berjalan; input di bawah itu ditolak dengan `TooShortForAnalysis(n)` yang menyebut jumlah hurufnya.
- Disarankan **200 huruf atau lebih** untuk hasil yang stabil; ciphertext demo 373 huruf.
- `max_key_length = min(20, max(1, jumlah_huruf / 4))`. Artinya pada 50 huruf batasnya 12; mulai 80 huruf batasnya 20; di atas itu tetap 20. Pembagian 4 memberi rata-rata minimal sekitar 4 huruf per kolom.

### H12. Bagaimana kapitalisasi, spasi, dan tanda baca dipertahankan? Kenapa ciphertext lowercase menghasilkan plaintext lowercase?

Tahap statistik hanya memakai daftar huruf hasil filter ASCII; namun output akhir tidak dibangun dari daftar itu. Output akhir adalah `decrypt(ciphertext_asli, &best.key)` yang memproses karakter asli satu per satu: huruf ASCII digeser dengan mempertahankan besar/kecil, karakter non-alfabet disalin apa adanya dan tidak memajukan kunci. Karena dekripsi mempertahankan kapitalisasi **ciphertext masukan**, ciphertext yang semuanya huruf kecil menghasilkan plaintext huruf kecil; kunci yang ditampilkan tetap huruf besar. Ini diuji di `vigenere_cryptanalysis_accepts_lowercase_ciphertext_and_short_key`.

### H13. Apakah kriptanalisis dijamin berhasil? Kapan bisa gagal?

Tidak dijamin. Ini metode statistik, bukan pembuktian matematis. Kemungkinan gagal meningkat pada:

- ciphertext sangat pendek (dekat batas 50 huruf) atau kolom terlalu sedikit;
- kunci lebih panjang dari `min(20, huruf/4)` (misalnya kunci 15 huruf pada ciphertext 50 huruf) atau > 20 huruf;
- plaintext acak/tidak mengikuti distribusi bahasa alami, teks sangat pendek, atau campuran bahasa yang membingungkan model;
- teks dengan banyak singkatan/nama khusus yang menggeser frekuensi;
- kunci yang setelah diminimalkan periodenya tetap sulit dibedakan dari kandidat lain.

Untuk ciphertext normal berbahasa Indonesia/Inggris dengan panjang memadai dan kunci wajar (≤ 20), hasilnya andal. Bila hasil tidak tepat, UI tetap menampilkan kandidat terbaik yang ditemukan algoritme.

### H14. Apakah "Model bahasa: Inggris" berarti aplikasi memahami bahasa atau memakai kamus?

Bukan. Aplikasi tidak memiliki kamus, model n-gram, jaringan saraf, atau pemahaman semantik. Ia hanya membandingkan chi-square plaintext terhadap dua tabel frekuensi huruf statis (Indonesia dan Inggris) dan memilih yang skornya lebih rendah. Teks pendek atau campuran bisa saja diberi label bahasa yang kurang tepat. Label `Inggris` pada ciphertext demo 373 huruf berarti model frekuensi Inggris memberi kecocokan lebih baik daripada model Indonesia untuk kandidat kunci tersebut.

### H15. Bagaimana kriptanalisis diuji? Apakah pengujiannya cukup?

Ada 4 integration test di `tests/crypto.rs`:

1. `vigenere_cryptanalysis_recovers_english_key_and_plaintext` — teks Inggris, kunci `KRIPTOGRAFI`, cek kunci, panjang 11, model `Inggris`, plaintext persis, jumlah huruf.
2. `vigenere_cryptanalysis_recovers_indonesian_key_and_preserves_formatting` — teks Indonesia, kunci `RAHASIA`, cek kunci, model `Indonesia`, plaintext dengan koma dan titik akhir.
3. `vigenere_cryptanalysis_accepts_lowercase_ciphertext_and_short_key` — ciphertext lowercase, kunci `KUNCI`, plaintext lowercase.
4. `vigenere_cryptanalysis_rejects_empty_and_short_text` — input kosong dan < 50 huruf ditolak; tepat 50 huruf diterima.

Selain itu smoke test menjalankan ciphertext demo 373 huruf dan memulihkan `KRIPTOGRAFI`/`Inggris`/plaintext utuh. Keterbatasan pengujian: test ciphertext dibuat dengan `vigenere::encrypt` milik implementasi sendiri (meski enkripsi diuji terhadap vektor klasik standar) dan tidak menguji korpus bahasa besar, kunci > 20, atau teks acak. Untuk skala tugas akhir ini pengujian tersebut memadai sebagai bukti fungsional, bukan jaminan akurasi statistik universal.

### H16. Apa yang terjadi untuk input kosong, < 50 huruf, tepat 50 huruf, atau 50 huruf `A`? Apakah aktivitasnya dicatat?

| Input | Hasil |
|---|---|
| string kosong | `Err(VigenereError::EmptyText)` → UI `[GAGAL] Kriptanalisis gagal: Teks tidak boleh kosong.` |
| 9 huruf (misalnya `halo dunia!`) | `Err(TooShortForAnalysis(9))` → pesan menyebut 9 huruf dan minimal 50 |
| tepat 50 huruf | diterima; test memastikan `Ok` |
| 50 huruf `A` | diterima secara teknis dan mengembalikan suatu hasil, tetapi tidak ada sinyal frekuensi sehingga hasilnya tidak bermakna; test hanya memeriksa `is_ok()` |

Aktivitas hanya dicatat ketika `cryptanalyze` mengembalikan `Ok`; input kosong atau terlalu pendek tidak dicatat. Log hanya berisi label `Alat kriptografi: Vigenere Cipher (kriptanalisis)` dan waktu, tanpa ciphertext/kunci/plaintext.

---

## I. Benchmark

### I1. Bagaimana cara menjalankan benchmark dan apa saja yang diukur?

Jalankan binary release dengan flag `--benchmark`:

```powershell
.\target\release\safelogin.exe --benchmark
```

Mode ini non-interaktif, berjalan tanpa membuka database, dan mengukur delapan operasi: Argon2id hash, Argon2id verifikasi, SHA-256 hash teks/byte, SHA-256 hash file streaming, HMAC-SHA-256 generate, HMAC-SHA-256 verifikasi, Vigenère enkripsi, dan Vigenère dekripsi.

### I2. Kenapa benchmark tidak membuka database? Bagaimana dibuktikan?

`main.rs` merutekan `Command::Benchmark` langsung ke `benchmark::run()` dan tidak pernah memanggil `app::run()` atau `Database::open`. Dengan begitu benchmark tidak membaca/mengubah data akun dan tidak membuat file database. Bukti di `docs/bukti/cli_flags.txt`: `SAFELOGIN_DB_PATH` diarahkan ke file yang belum ada, benchmark dijalankan, hasilnya `exit=0` dan `database_dibuat=tidak`. Benchmark hanya membuat file sementara untuk SHA-256 file di folder temp sistem, lalu menghapusnya.

### I3. Operasi apa saja yang diukur, ukuran, dan jumlah iterasi?

| Operasi | Ukuran data | Iterasi |
|---|---:|---:|
| Argon2id — hash | password `BenchmarkPassword123` | 5 |
| Argon2id — verifikasi | password yang sama terhadap hash acuan | 5 |
| SHA-256 — hash teks/byte | 1 MiB | 20 |
| SHA-256 — hash file (streaming) | 8 MiB | 3 |
| HMAC-SHA-256 — generate | 512 KiB | 20 |
| HMAC-SHA-256 — verifikasi | 512 KiB | 20 |
| Vigenère — enkripsi | sekitar 256,1 KiB teks berulang | 20 |
| Vigenère — dekripsi | ciphertext hasil enkripsi tersebut | 20 |

Benchmark Argon2id verifikasi membuat satu hash acuan di luar pengukuran, lalu mengukur verifikasi berulang terhadap hash yang sama. `black_box` dipakai agar optimizer tidak membuang hasil perhitungan.

### I4. Bagaimana rata-rata, median, dan throughput dihitung? Kenapa Argon2 tanpa throughput?

- **Rata-rata:** jumlah semua durasi iterasi dibagi jumlah iterasi.
- **Median:** durasi diurutkan; untuk jumlah ganjil ambil tengah, untuk jumlah genap rata-rata dua nilai tengah.
- **Throughput:** `total_byte / total_waktu` dalam satuan **MiB/s** (1 MiB = 1024² byte). Total byte = ukuran data × jumlah iterasi; total waktu = jumlah durasi semua iterasi, bukan rata-rata throughput per iterasi.
- **Argon2id:** throughput ditampilkan `-` karena inputnya password yang panjangnya tidak mewakili volume data dan `total_bytes` sengaja `None`. Yang relevan untuk password hashing adalah latensi per operasi (ms), bukan MiB/s.

### I5. Kenapa Argon2id jauh lebih lambat daripada SHA-256/HMAC/Vigenère?

Karena memang dirancang demikian. Argon2id harus mengisi dan mengakses memori 19 MiB sebanyak 2 iterasi per operasi, sehingga satu hash/verifikasi memakan sekitar **23–25 ms** di mesin verifikasi. SHA-256, HMAC, dan Vigenère adalah fungsi cepat yang berjalan di bawah 1 ms untuk data ratusan KiB–1 MiB. Perbandingan ini tidak "apple-to-apple": tujuannya menunjukkan tradeoff bahwa password hashing sengaja mahal untuk menahan brute-force, sedangkan hashing data biasa dan cipher klasik dirancang cepat. Benchmark juga mengukur latensi Argon2 per password, bukan throughput data.

### I6. Kenapa SHA-256 file streaming lebih lambat dan bervariasinya lebih besar?

Contoh hasil di mesin verifikasi: rata-rata **11,528 ms**, median **7,466 ms**, throughput **693,96 MiB/s** untuk 8 MiB × 3 iterasi. Berbeda dari hash teks yang hanya menghitung CPU atas buffer di memori, hash file harus membuka file dan membaca 8 MiB lewat `BufReader` (I/O), yang bisa dipengaruhi cache disk/OS, antivirus, atau beban sistem. Hanya ada 3 iterasi, sehingga satu iterasi yang lambat (outlier) mengangkat rata-rata jauh di atas median. Karena itu median ditampilkan berdampingan dengan rata-rata.

### I7. Kenapa throughput HMAC/Vigenère berbeda dari SHA-256 teks?

Setiap operasi punya karakteristik berbeda: SHA-256 teks menghitung satu pass hash atas buffer memori; HMAC melakukan dua pass hash (inner dan outer) sehingga throughput-nya sedikit di bawah SHA-256 murni untuk data besar; Vigenère memproses teks per karakter di Rust dengan validasi, iterasi karakter, dan alokasi `String`, sehingga lebih lambat dari hash native. Ukuran data dan jumlah iterasi juga berbeda (1 MiB, 512 KiB, 256 KiB), dan pengukuran mikro seperti ini dipengaruhi cache serta overhead alokasi. Jadi angka throughput tidak boleh dibandingkan tanpa memperhatikan ukuran dan jenis operasinya.

### I8. Kenapa harus build release? Apakah benchmark membuat file sementara?

Build debug memiliki optimasi rendah dan batas pemeriksaan tambahan, sehingga angka latensi/throughput tidak representatif; header benchmark mencantumkan `Profil build` dan menyarankan release bila dijalankan dari debug. Untuk SHA-256 file, benchmark membuat file sementara 8 MiB di `std::env::temp_dir()` dengan nama unik berisi PID dan timestamp, lalu menghapusnya setelah pengukuran selesai (termasuk saat terjadi error di tengah pengukuran, file dihapus sebelum error dikembalikan). Tidak ada data pengguna yang ditulis dan database tidak disentuh.

### I9. Apa keterbatasan benchmark dan bolehkah angka dijadikan klaim mutlak?

Ini adalah **microbenchmark** satu mesin dengan iterasi kecil (Argon2 5 kali, file 3 kali, operasi cepat 20 kali), tanpa warm-up formal, tanpa interval kepercayaan, dan tanpa pengujian statistik signifikan. Hasilnya bergantung pada CPU, RAM, disk, antivirus, beban sistem, dan profil build. Angka di `docs/BUKTI_PENGUJIAN.md` adalah bukti aktual untuk lingkungan verifikasi (Windows 11 x86_64, Intel Core i7-14650HX, RAM 15,71 GB, Rust 1.100.1), bukan jaminan performa di mesin lain. Saat presentasi, jalankan ulang di mesin demo dan sebutkan lingkungannya.

---

## J. CLI, Tampilan, Label, dan Lingkungan

### J1. Flag CLI apa saja dan exit code-nya?

| Perintah | Fungsi | Exit code normal |
|---|---|---:|
| `safelogin` | Mode interaktif (membuka/membuat database) | `0` saat keluar normal |
| `safelogin --benchmark` | Benchmark non-interaktif tanpa database, 8 operasi | `0` |
| `safelogin --help` / `-h` | Menampilkan usage, flag, dan info `SAFELOGIN_DB_PATH` | `0` |
| `safelogin --version` / `-V` | Menampilkan `safelogin 1.0.0 (SafeLogin Kampus)` | `0` |
| argumen tidak dikenal | Pesan gagal + usage (stderr) | `2` |
| lebih dari satu argumen | Pesan "Hanya satu argumen yang didukung..." + usage | `2` |
| error runtime (gagal buka DB, benchmark gagal, input berakhir) | Pesan `[GAGAL]` | `1` (`ExitCode::FAILURE`) |

Bukti output `--help`, `--version`, argumen salah, dan benchmark tanpa DB ada di `docs/bukti/cli_flags.txt`.

### J2. Kenapa parsing argumen CLI dibuat manual?

Fitur CLI hanya empat perintah dan aturannya sederhana: tanpa argumen, satu flag yang dikenal, atau error. Parser manual di `src/cli.rs` hanya beberapa puluh baris, tidak menambah dependency baru, mudah diaudit, dan bisa diuji unit tanpa menjalankan proses baru. Jika nanti fitur CLI bertambah banyak (subcommand, opsi bernilai, completion), library seperti `clap` bisa dipertimbangkan, tetapi untuk kebutuhan sekarang manual lebih proporsional.

### J3. Kenapa input password, secret key, dan kunci Vigenère disembunyikan? Bagaimana di mode pipe?

Di terminal interaktif, `read_secret` memakai `rpassword::prompt_password` sehingga input tidak ditampilkan saat diketik (mengurangi risiko shoulder-surfing dan tersimpan di riwayat terminal). Jika stdin **bukan terminal** (input dialihkan dari pipe/file, misalnya smoke test), `read_secret` membaca baris langsung dari stdin tanpa masking karena tidak ada terminal yang menampilkan input. Ini memudahkan pengujian otomatis, dengan catatan keamanan: jangan pernah mengandalkan pipe untuk input rahasia produksi.

### J4. Bagaimana aplikasi mengatur warna dan tampilan terminal?

`src/ui/mod.rs` mengaktifkan warna ANSI hanya jika: `NO_COLOR` tidak diset, stdout adalah terminal, dan di Windows ada indikator terminal mendukung VT (misalnya `WT_SESSION`, `TERM`, `TERM_PROGRAM`, `ANSICON`, `ConEmuANSI`). Jika tidak, output polos tanpa escape ANSI; `clear_screen` juga hanya berjalan saat warna aktif. Dengan begitu output aman untuk terminal lama, proyektor, dan pipe/redirection.

### J5. Apa yang terjadi jika pilihan menu salah atau stdin habis (EOF)?

Pilihan menu di luar angka yang tersedia menampilkan `[PERINGATAN] Pilihan tidak valid. Silakan pilih angka yang tersedia.`, lalu menunggu Enter dan kembali ke menu yang sama. Jika EOF terjadi saat memilih menu, loop menu berakhir dan aplikasi keluar dengan rapi. Jika EOF terjadi saat aplikasi meminta input wajib (misalnya username/password di tengah aksi), helper `require_line`/`require_secret` mengembalikan error `Input berakhir sebelum proses selesai.` yang ditangkap `main` sebagai error runtime (`[GAGAL] Terjadi kesalahan: ...`, exit code `1`).

### J6. Apa fungsi Help & About? Informasi apa yang ditampilkan?

Help & About (menu utama pilihan `[3]`) menjelaskan fungsi singkat dan catatan keempat algoritma (Argon2id, SHA-256, HMAC-SHA-256, Vigenère termasuk kriptanalisis), bagian "Keamanan & Keterbatasan" (database tidak dienkripsi, password tidak disimpan plaintext, password/secret key tidak ditulis ke log, riwayat hanya label + waktu UTC, isolasi per pengguna, tidak ada lupa password/2FA/admin/enkripsi DB), serta "Tentang Aplikasi": nama, versi `1.0.0`, mode CLI interaktif offline, lokasi database yang aktif, info `SAFELOGIN_DB_PATH`, `safelogin --benchmark`, dan `safelogin --help`.

---

## K. Pengujian, Kualitas, Bukti, dan Lingkungan Verifikasi

### K1. Berapa test yang ada dan lulus? Bagaimana rinciannya?

Total **39 test lulus, 0 gagal, 0 ignored** (`cargo test` di `docs/bukti/cargo_test.txt`):

| Suite | Jumlah | Isi |
|---|---:|---|
| Unit test library (`src/lib.rs`) | 9 | 4 test parser CLI (`src/cli.rs`), 3 test statistik/format benchmark (`src/benchmark.rs`), 2 unit test RFC 4231 HMAC (`src/crypto/hmac.rs`) |
| Unit test binary (`src/main.rs`) | 0 | — |
| Integration test `tests/auth_database.rs` | 9 | Registrasi, login, validasi, duplikat username, ubah username/password, isolasi data, profil/logout, persistensi + isi mentah SQLite |
| Integration test `tests/crypto.rs` | 21 | 3 Argon2id, 4 SHA-256, 4 HMAC, 6 Vigenère enkripsi/dekripsi, 4 kriptanalisis Vigenère |
| Doc-test | 0 | — |

### K2. Perintah verifikasi apa saja yang dijalankan dan hasilnya?

| Pemeriksaan | Perintah | Hasil |
|---|---|---|
| Format | `cargo fmt --all -- --check` | exit `0`, tidak ada perubahan |
| Lint | `cargo clippy --all-targets --all-features -- -D warnings` | exit `0`, tanpa warning (`docs/bukti/cargo_clippy.txt`) |
| Test | `cargo test` | `39 passed, 0 failed` (`docs/bukti/cargo_test.txt`) |
| Build release | `cargo build --release` | exit `0`, menghasilkan `target/release/safelogin.exe` (`docs/bukti/cargo_build_release.txt`) |
| Benchmark release | `target\release\safelogin.exe --benchmark` | exit `0`, 8 operasi (`docs/bukti/benchmark_release.txt`) |
| Flag CLI | `--help`, `--version`, argumen salah/dua argumen, benchmark tanpa DB | exit `0`, `0`, `2`, `2`, `0` (`docs/bukti/cli_flags.txt`) |
| Smoke test end-to-end | executable release dengan stdin dialihkan dan `SAFELOGIN_DB_PATH` ke DB sementara | exit `0`, alur registrasi–login–kriptografi–riwayat–logout berhasil (`docs/bukti/smoke_test.txt`) |

### K3. Apa itu test vector RFC/NIST dan mana yang dipakai?

Test vector adalah pasangan input dan output yang ditetapkan standar resmi, sehingga implementasi bisa dicek terhadap nilai yang independen dari kode sendiri.

- **SHA-256:** FIPS 180-4, misalnya `SHA-256("abc") = ba7816bf...f20015ad`, string kosong `e3b0c442...b855`, dua vektor NIST lain (`abcdbcdecdef...`, `The quick brown fox...`).
- **HMAC-SHA-256:** RFC 4231 Test Case 1, 2, 3, dan 6 (termasuk key biner dan key lebih panjang dari block size).
- **Vigenère:** vektor klasik `ATTACKATDAWN` + `LEMON` → `LXFOPVEFRNHR`.

Dengan test vector, kita tidak hanya menguji "encrypt lalu decrypt menghasilkan teks awal" (yang bisa lolos meskipun keduanya sama-sama salah), tetapi juga memastikan hasilnya sesuai standar.

### K4. Kenapa test database memakai in-memory dan file sementara?

Test unit/integration auth memakai `Database::open_in_memory()` agar cepat, terisolasi, dan tidak meninggalkan file. Namun ada test khusus `passwords_are_hashed_and_data_persists_across_database_reopen` yang memakai `tempfile::tempdir()` untuk membuat database file sungguhan, menutup koneksi, membuka ulang, lalu memverifikasi akun dan riwayat tetap ada. Test itu juga membuka koneksi `rusqlite::Connection` mentah untuk memastikan kolom `password_hash` tidak berisi plaintext, berawalan `$argon2id$`, dan log tidak memuat password.

### K5. Bug apa yang pernah ditemukan saat pengujian dan bagaimana diperbaiki?

`argon2id_rejects_empty_and_invalid_input` sempat gagal: hash Argon2id yang dipotong satu karakter terakhir masih dianggap valid oleh crate `argon2` (kemungkinan karena bit padding Base64 yang tidak signifikan). Perbaikannya di `src/crypto/argon2id.rs`: setelah parse, aplikasi memeriksa `parsed_hash.algorithm == "argon2id"` dan panjang digest hasil parse tepat **32 byte**; jika tidak, kembalikan `InvalidHash`. Setelah perbaikan, 39 test lulus dua kali berturut-turut dan semua verifikasi final lulus. Ini contoh nyata mengapa test input tidak valid penting.

### K6. Apa yang belum diverifikasi otomatis atau belum tercakup test?

- Tampilan/masking password di terminal TTY interaktif (smoke test berjalan non-TTY dengan stdin dialihkan); `rpassword` dipakai sesuai API-nya.
- Eksekusi di Linux/macOS: source dirancang portabel, tetapi verifikasi otomatis dan smoke test hanya dijalankan di Windows x86_64.
- Akurasi kriptanalisis pada korpus bahasa besar, kunci > 20, teks acak, campuran bahasa, atau input mendekati 50 huruf.
- Pengujian serangan timing, rate limiting, zeroize, enkripsi database, atau ketahanan terhadap modifikasi file database.
- Screenshot, video demo, data pribadi (nama/NIM/kelas/dosen/kontribusi/pernyataan AI), dan Lampiran B B-01–B-12 — item manual yang daftar checklist-nya ada di [Checklist Lampiran](CHECKLIST_LAMPIRAN.md).

### K7. Kenapa lingkungan verifikasi memakai toolchain GNU + LLVM-MinGW? Apakah kode bergantung pada itu?

Mesin verifikasi adalah Windows 11 x86_64 (Rust 1.100.1, Intel Core i7-14650HX, RAM 15,71 GB) yang **tidak memiliki Visual Studio Build Tools / `link.exe` MSVC**, padahal `rusqlite` bundled butuh linker C. Solusinya memakai toolchain Rust GNU (`stable-x86_64-pc-windows-gnu`) dengan LLVM-MinGW 20261215 (MSVCRT, x86_64) sebagai linker/compiler. Di workspace ini `rustup override` diarahkan ke toolchain GNU agar `cargo test`/`cargo build` langsung bekerja; default rustup tetap MSVC. Ada penyesuaian lingkungan berupa penyediaan `libgcc.a` dan `libgcc_eh.a` di folder `lib` LLVM-MinGW agar linker berhasil — ini murni urusan toolchain, bukan perubahan kode. Kode project tidak bergantung pada GNU/MinGW; di mesin dengan MSVC Build Tools, toolchain default `stable-x86_64-pc-windows-msvc` dapat digunakan. Detail ada di [Bukti Pengujian](BUKTI_PENGUJIAN.md) dan [Cara Menjalankan](CARA_MENJALANKAN.md).

### K8. Apakah verifikasi mengubah `safelogin.db` milik pengguna? Bagaimana smoke test dilakukan?

Tidak. `safelogin.db` di root project tidak dibuka oleh benchmark dan tidak dipakai smoke test. Smoke test menjalankan executable release dengan `SAFELOGIN_DB_PATH=%TEMP%\opencode\smoke_safelogin.db` dan stdin dialihkan dari file. Pada saat verifikasi, ukuran serta waktu file `safelogin.db` dicek sebelum dan sesudah smoke test dan tidak berubah; catatan detailnya ada di [Bukti Pengujian](BUKTI_PENGUJIAN.md) dan [`docs/bukti/smoke_test.txt`](bukti/smoke_test.txt). Untuk demo/pengujian, selalu gunakan database terpisah lewat `SAFELOGIN_DB_PATH` agar database pribadi tidak tersentuh.

### K9. Bagaimana cara mengulang semua verifikasi?

Dari root project (`C:\SPACE\SafeLogin`):

```powershell
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
.\target\release\safelogin.exe --benchmark
.\target\release\safelogin.exe --help
.\target\release\safelogin.exe --version
```

Untuk smoke test dengan database sementara:

```powershell
$env:SAFELOGIN_DB_PATH = "$env:TEMP\opencode\safelogin_smoke.db"
Remove-Item -Force -ErrorAction SilentlyContinue $env:SAFELOGIN_DB_PATH
.\target\release\safelogin.exe
Remove-Item Env:\SAFELOGIN_DB_PATH
```

Jika memakai toolchain GNU di mesin tanpa MSVC, pastikan `PATH` memuat `bin` LLVM-MinGW (atau gunakan `cargo +stable-x86_64-pc-windows-gnu ...`), lalu lihat panduan lengkap di [Cara Menjalankan](CARA_MENJALANKAN.md).

---

## L. Keamanan, Keterbatasan, dan Etika

### L1. Apakah aplikasi ini "aman"? Bagaimana menjawab klaim keamanan secara jujur?

Jawaban yang tepat: **cukup aman secara fundamental untuk demo edukasi lokal, tetapi bukan sistem autentikasi produksi.** Yang sudah dilakukan dengan benar: password di-hash Argon2id dengan salt acak, tidak ada password/secret di database atau log, query SQLite parameterized, verifikasi HMAC constant-time, input rahasia disembunyikan di terminal interaktif, pesan login gagal dibuat umum, Activity History terisolasi per pengguna, dan tidak ada koneksi jaringan saat runtime. Yang belum ada: enkripsi database, rate limiting/lockout, proteksi timing username enumeration, 2FA, pemulihan akun, zeroize memori, dan audit log yang tamper-evident. Jangan pernah mengklaim "tidak bisa diretas" atau "siap produksi".

### L2. Apa risiko utama karena database tidak dienkripsi?

File SQLite menyimpan username, encoded hash Argon2id, dan riwayat aktivitas dalam bentuk yang bisa dibaca. Siapa pun yang punya akses filesystem ke file tersebut bisa:

- membaca daftar pengguna dan riwayat aktivitas;
- menyalin hash password lalu mencoba **offline brute-force/dictionary attack** terhadap password lemah (Argon2id memperlambat, tetapi tidak menghentikan);
- memodifikasi atau menghapus isi database, misalnya mengganti `password_hash` atau menghapus log, tanpa terdeteksi aplikasi;
- memalsukan log aktivitas.

Karena itu jangan pakai database ini untuk data pribadi sensitif/nyata; gunakan database demo terpisah.

### L3. Apakah ada rate limiting atau penguncian akun? Apa dampaknya?

Tidak ada. Percobaan login dan verifikasi password tidak dibatasi jumlah atau frekuensinya, dan tidak ada penguncian akun setelah gagal berkali-kali. Argon2id membuat setiap tebakan mahal (~24 ms di mesin verifikasi), tetapi penyerang dengan akses lokal tetap bisa mencoba banyak password secara perlahan atau membocorkan database lalu menyerang offline. Produksi membutuhkan rate limiting, backoff, captcha/verifikasi tambahan, pemantauan, dan kebijakan password yang lebih kuat.

### L4. Apakah ada kebocoran informasi lewat timing login?

Secara teori ya. Jika username tidak ditemukan, `login` langsung mengembalikan `InvalidCredentials` tanpa Argon2id; jika username ada, Argon2id dijalankan dulu sebelum password salah ditolak. Pesan error sama, tetapi waktu respons berbeda. Ini sudah dicatat di README sebagai keterbatasan. Mitigasi standar adalah menjalankan verifikasi terhadap hash dummy ketika username tidak ada agar waktu relatif setara, ditambah rate limiting; keduanya belum diimplementasikan.

### L5. Apakah password/secret aman di memori?

Tidak sepenuhnya. Password, secret key, dan kunci Vigenère berada di `String` Rust yang tidak di-zeroize setelah dipakai; memori bisa bertahan sampai dialokasikan ulang atau proses berakhir, dan sistem operasi bisa menuliskannya ke swap/core dump. Selain itu, pada mode pipe/file, input rahasia dibaca apa adanya dari stdin. Perlindungan yang ada hanyalah membatasi tampilan di terminal dan tidak menulis rahasia ke database/log. Produksi membutuhkan zeroize, pembatasan core dump, dan praktik penanganan rahasia yang lebih ketat.

### L6. Apakah aplikasi cocok untuk produksi? Apa yang perlu ditambahkan?

Belum. Untuk produksi setidaknya perlu: enkripsi database (misalnya SQLCipher) atau server basis data dengan kontrol akses, TLS/HTTPS jika ada jaringan, rate limiting dan lockout, verifikasi dummy untuk menyamakan timing, 2FA, kebijakan password lebih kuat, mekanisme pemulihan akun yang aman, zeroize memori, audit log yang dilindungi integritas (misalnya hash chain/HMAC), migrasi skema, backup, pemantauan, dan pengujian keamanan. Semua itu di luar ruang lingkup tugas akhir ini dan sudah dinyatakan sebagai keterbatasan.

### L7. Bagaimana etika penggunaan fitur kriptanalisis Vigenère?

Fitur ini dibuat untuk **edukasi**: menunjukkan bahwa cipher klasik dengan kunci berulang tidak aman dan bagaimana analisis frekuensi/Kasiski bekerja. Gunakan hanya pada ciphertext milik sendiri, teks latihan, atau materi yang memang diizinkan untuk dianalisis. Fitur ini tidak menyerang sistem, tidak mengakses jaringan, dan tidak memiliki kemampuan terhadap cipher modern. Jangan memakai Vigenère untuk melindungi data nyata dan jangan mengklaim alat ini sebagai alat pembobol sandi produksi.

### L8. Apakah log aktivitas tamper-proof?

Tidak. `activity_logs` hanyalah tabel SQLite biasa tanpa tanda tangan, hash chain, atau pengiriman ke sistem log eksternal. Siapa pun yang bisa mengedit file database dapat mengubah atau menghapus baris log, dan aplikasi tidak bisa mendeteksinya. Log ini berguna sebagai riwayat fungsional untuk demo dan audit ringan, bukan bukti forensik yang tahan manipulasi.

---

## M. Demo, Operasional, dan Troubleshooting

### M1. Bagaimana langkah tercepat menjalankan aplikasi dan benchmark?

```powershell
cd C:\SPACE\SafeLogin
cargo build --release
.\target\release\safelogin.exe
# di terminal lain:
.\target\release\safelogin.exe --benchmark
```

Langkah demo lengkap 1–27 ada di [Skenario Demo Presentasi](DEMO_PRESENTASI.md); naskah video 3–5 menit ada di [Skrip Video Demo](SKRIP_VIDEO_DEMO.md).

### M2. Di mana database disimpan dan bagaimana memakai DB demo tanpa menyentuh DB pribadi?

Default: `safelogin.db` di **folder aktif saat aplikasi dijalankan** (current working directory). Bisa diganti dengan variabel lingkungan `SAFELOGIN_DB_PATH`; jika tidak diisi atau kosong, fallback ke `safelogin.db`. Untuk demo/verifikasi, buat database terpisah:

```powershell
$env:SAFELOGIN_DB_PATH = "C:\SPACE\SafeLogin\demo.db"
Remove-Item -Force -ErrorAction SilentlyContinue .\demo.db
.\target\release\safelogin.exe
# setelah selesai:
Remove-Item Env:\SAFELOGIN_DB_PATH
```

Benchmark tidak membuka database sama sekali, sehingga tidak terpengaruh `SAFELOGIN_DB_PATH`.

### M3. Bagaimana mengulang demo dari awal?

Tutup aplikasi, hapus file database demo (pastikan bukan database pribadi — cek `SAFELOGIN_DB_PATH` atau nama file), lalu jalankan lagi; skema `users` dan `activity_logs` dibuat otomatis. Jika lupa password akun demo, satu-satunya cara memang menghapus database demo dan registrasi ulang karena tidak ada fitur reset password. Hati-hati: menghapus file database menghapus semua akun dan riwayat secara permanen.

### M4. Kenapa hash file `contoh.txt` berbeda dengan hash teks `abc`?

Kemungkinan besar file berisi `abc\n` (ada newline dari editor atau `Set-Content` tanpa `-NoNewline`). Hash bekerja atas byte mentah sehingga newline ikut di-hash. Buat ulang file:

```powershell
Set-Content -Path .\contoh.txt -Value 'abc' -NoNewline -Encoding ascii
```

atau di Linux/macOS: `printf 'abc' > contoh.txt`. Setelah itu hash file sama dengan `SHA-256("abc") = ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`.

### M5. Berapa aktivitas yang diharapkan di demo?

- `budi_01` pada jalur demo utama (tanpa langkah opsional uji HMAC tidak valid): **11 aktivitas** — registrasi, login, Argon2id hash, Argon2id verifikasi, SHA-256 teks, SHA-256 file, HMAC generate, HMAC verifikasi (valid), Vigenère enkripsi, Vigenère dekripsi, Vigenère kriptanalisis.
- Jika langkah opsional uji HMAC tidak valid dijalankan: **12 aktivitas** — ada dua log `Alat kriptografi: HMAC-SHA-256 (verifikasi)` (satu valid, satu tidak valid).
- `siti_02` saat pertama kali login: **2 aktivitas** — registrasi dan login.
- Smoke test di `docs/bukti/smoke_test.txt` adalah skenario berbeda (tanpa SHA-256 file dan tanpa verifikasi Argon2id): total **10 aktivitas**, tetap termasuk dua log verifikasi HMAC dan satu log kriptanalisis.

### M6. Apa jawaban cepat untuk nilai-nilai demo penting?

| Item | Nilai benar |
|---|---|
| Akun demo 1 | `budi_01` / `Rahasia123` |
| Akun demo 2 | `siti_02` / `SandiSiti789` |
| Password alat Argon2id (demo) | `ContohHash123` (hash acak, salin dari layar) |
| SHA-256(`abc`) | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| HMAC-SHA-256(`what do ya want for nothing?`, `Jefe`) | `5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843` |
| Vigenère(`Attack at dawn!`, `LEMON`) | `Lxfopv ef rnhr!` |
| Vigenère dekripsi(`Lxfopv ef rnhr!`, `LEMON`) | `Attack at dawn!` |
| Kriptanalisis ciphertext demo 373 huruf | Kunci `KRIPTOGRAFI`, panjang 11, model `Inggris`, plaintext diawali `The quick brown fox jumps over the lazy dog...` |
| Contoh klasik | `ATTACKATDAWN` + `LEMON` → `LXFOPVEFRNHR` |

### M7. Masalah umum saat demo/build dan solusinya?

| Gejala | Penyebab / solusi |
|---|---|
| `linker 'link.exe' not found` / error `cc` | MSVC Build Tools / compiler C belum ada. Pasang Build Tools dengan workload Desktop development with C++, atau gunakan toolchain GNU + MinGW-w64 (lihat [Cara Menjalankan](CARA_MENJALANKAN.md)) |
| `Ciphertext terlalu pendek untuk kriptanalisis otomatis` | Ciphertext < 50 huruf alfabet. Tempel ulang ciphertext demo lengkap 373 huruf |
| Hash Argon2id salah salin | Ulangi menu Hash password dan salin seluruh encoded hash dari `$argon2id$...` sampai akhir; hash yang terpotong sekarang ditolak |
| Hash file beda dengan hash teks | File berisi newline/encoding berbeda. Buat `contoh.txt` berisi tepat `abc` tanpa newline |
| `--benchmark` terasa beberapa detik | Normal karena Argon2id memory-hard; gunakan build release |
| Warna/karakter kotak berantakan | Gunakan Windows Terminal/PowerShell 7, atau set `NO_COLOR=1` untuk tampilan polos |
| `database is locked` | Ada proses lain yang memakai file database yang sama; tutup proses itu |
| Data lama mengganggu demo | Gunakan `SAFELOGIN_DB_PATH` ke `demo.db` baru, atau hapus database demo saat aplikasi tertutup |
| Lupa password akun demo | Tidak ada reset password; hapus database demo lalu registrasi ulang |

---

## N. Peta Cepat: Pertanyaan "Tunjukkan Kodenya"

Jika dosen meminta menunjukkan implementasi, buka file dan fungsi berikut:

| Jika ditanya tentang | Buka | Tunjukkan |
|---|---|---|
| Entry point & exit code | `src/main.rs` | `main`, pemetaan `Command` ke `app::run`/`benchmark::run`/usage, `ExitCode::from(2)` |
| Parser flag CLI | `src/cli.rs` | `parse_args`, `usage`, unit test |
| Menu & alur UI | `src/app.rs` | `run`, `register_action`, `login_action`, `crypto_menu`, `vigenere_cryptanalysis_action`, `record_crypto_activity` |
| Registrasi/login/validasi | `src/auth/mod.rs` | `register`, `login`, `change_username`, `change_password`, `validate_username`, `validate_password` |
| Hash & verifikasi Argon2id | `src/crypto/argon2id.rs` | `hash_password`, `verify_password` (cek algoritma & digest 32 byte) |
| SHA-256 teks & file | `src/crypto/sha256.rs` | `hash_bytes`, `hash_text`, `hash_file` (buffer 64 KiB) |
| HMAC generate & verifikasi | `src/crypto/hmac.rs` | `generate_hmac`, `verify_hmac` (`Mac::verify_slice`), unit test RFC 4231 |
| Vigenère enkripsi/dekripsi | `src/crypto/vigenere.rs` | `transform`, `key_shifts` (aturan huruf/kunci/non-alfabet) |
| Kriptanalisis Vigenère | `src/crypto/vigenere.rs` | `cryptanalyze`, `candidate_key_lengths`, `kasiski_scores`, `average_column_ioc`, `recover_key`, `minimal_period`, `chi_square` |
| Skema & query SQLite | `src/database/mod.rs` | `SCHEMA`, `from_connection` (`PRAGMA foreign_keys = ON`), transaksi `*_with_activity`, `get_activity_logs` (`WHERE user_id = ?1`) |
| Label aktivitas | `src/models/mod.rs` | `activity::*` |
| Tampilan & input rahasia | `src/ui/mod.rs` | `colors_enabled`, `read_line`, `read_secret` (`rpassword`), `strip_line_ending` |
| Benchmark | `src/benchmark.rs` | `collect_rows`, `BenchmarkRow::{average_ms, median_ms, throughput_mb_s}`, `benchmark_*`, `create_temp_file` |
| Test kriptografi | `tests/crypto.rs` | 21 test, termasuk 4 kriptanalisis dan test vector |
| Test auth/DB | `tests/auth_database.rs` | 9 test, termasuk persistensi & isi mentah SQLite |
| Bukti hasil | `docs/bukti/` | `cargo_test.txt`, `cargo_clippy.txt`, `cargo_build_release.txt`, `benchmark_release.txt`, `cli_flags.txt`, `smoke_test.txt` |

---

## O. Lembar Jawaban Cepat

| Pertanyaan singkat | Jawaban singkat |
|---|---|
| Versi aplikasi | `1.0.0` (di `Cargo.toml`, `--version`, banner, Help & About) |
| Bahasa & database | Rust (edition 2021) + SQLite via `rusqlite` bundled |
| Argon2id | Argon2id v1.3, `m=19456 KiB`, `t=2`, `p=1`, output 32 byte, salt 16 byte `OsRng` |
| SHA-256 | 256-bit = 64 hex lowercase; teks UTF-8; file streaming 64 KiB |
| HMAC | HMAC-SHA-256, output 64 hex; verifikasi `Mac::verify_slice` constant-time; nilai expected 64 hex (case-insensitive) |
| Vigenère | Hanya `A-Z`/`a-z` digeser; kapitalisasi & non-alfabet dipertahankan; non-alfabet tidak memajukan kunci |
| Kriptanalisis | Kasiski + IoC + chi-square + model Indonesia/Inggris + penalti BIC; minimal 50 huruf, disarankan 200+; batas kunci `min(20, huruf/4)` |
| Ciphertext demo | 373 huruf, kunci `KRIPTOGRAFI`, panjang 11, model `Inggris`, plaintext diawali `The quick brown fox...` |
| Label menu cipher | `Vigenere` (ASCII) di `src/`; dokumen memakai `Vigenère` dengan catatan |
| Jumlah test | 39 lulus (9 unit + 9 `auth_database` + 21 `crypto`), 0 gagal |
| Lint & format | `cargo fmt --all -- --check` exit 0; `cargo clippy --all-targets --all-features -- -D warnings` exit 0 tanpa warning |
| Flag CLI | `--benchmark`, `--help`/`-h`, `--version`/`-V`; argumen salah exit 2 |
| Benchmark | 8 operasi, non-interaktif, tanpa membuka DB; Argon2id ~24 ms, SHA-256 teks 1 MiB ~0,68 ms |
| Aktivitas demo `budi_01` | 11 (jalur utama) atau 12 (dengan uji HMAC tidak valid) |
| Aktivitas `siti_02` awal | 2 (registrasi, login) |
| Database default | `safelogin.db` di current working directory; bisa diubah via `SAFELOGIN_DB_PATH` |
| Verifikasi final | Windows 11 x86_64, Rust 1.100.1, toolchain GNU + LLVM-MinGW karena tidak ada MSVC Build Tools |
| Keterbatasan utama | DB tidak terenkripsi, tanpa rate limiting, timing enumeration, tanpa zeroize, tanpa reset password/2FA/admin, Vigenère tidak aman untuk data modern |

---

## Referensi dan Dokumen Terkait

- [README utama](../README.md) — dokumentasi lengkap fitur, algoritma, benchmark, batasan, troubleshooting.
- [Bukti Pengujian](BUKTI_PENGUJIAN.md) — ringkasan verifikasi aktual dan tautan log di [`docs/bukti/`](bukti/).
- [Cara Menjalankan](CARA_MENJALANKAN.md) — instalasi, build, flag CLI, database, troubleshooting.
- [Panduan Penggunaan](PANDUAN_PENGGUNAAN.md) — penjelasan menu, contoh output, pesan error.
- [Skenario Demo Presentasi](DEMO_PRESENTASI.md) — urutan demo 10–15 menit dan lembar jawaban.
- [Diagram Alur](DIAGRAM_ALUR.md) — diagram Mermaid alur CLI, autentikasi, kriptografi, benchmark, ER database.
- [Skrip Video Demo](SKRIP_VIDEO_DEMO.md) — naskah video 3–5 menit.
- [Checklist Lampiran](CHECKLIST_LAMPIRAN.md) — status kelengkapan dan item manual.
- Argon2: RFC 9106 — <https://www.rfc-editor.org/rfc/rfc9106>
- SHA-256: FIPS PUB 180-4 — <https://csrc.nist.gov/pubs/fips/180-4/upd1/final>
- HMAC: RFC 2104 dan test vector RFC 4231 — <https://www.rfc-editor.org/rfc/rfc4231>
- Vigenère Cipher (materi klasik) — <https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher>
