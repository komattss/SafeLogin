# Diagram Alur SafeLogin Kampus

Dokumen ini berisi diagram [Mermaid](https://mermaid.js.org/) yang menggambarkan alur utama aplikasi. Diagram dapat dirender di GitHub, VS Code (dengan ekstensi Markdown Mermaid), Obsidian, atau <https://mermaid.live>. Untuk laporan Word/PDF, ekspor diagram dari Mermaid Live menjadi PNG/SVG.

> Kembali ke [README utama](../README.md) · Lihat [Bukti Pengujian](BUKTI_PENGUJIAN.md)

---

## 1. Alur Start CLI

```mermaid
flowchart TD
    A[Mulai: safelogin] --> B{Argumen CLI?}
    B -->|tidak ada| C[Buka database SQLite<br/>safelogin.db atau SAFELOGIN_DB_PATH]
    C --> D[Tampilkan Menu Utama]
    B -->|"--benchmark"| E[Jalankan benchmark<br/>tanpa membuka database]
    E --> F[Cetak tabel 8 operasi]
    F --> Z[Exit 0]
    B -->|"--help" atau "-h"| G[Cetak cara pakai]
    B -->|"--version" atau "-V"| H[Cetak versi 1.0.0]
    G --> Z
    H --> Z
    B -->|argumen tidak dikenal<br/>atau lebih dari satu| I[Cetak pesan GAGAL + usage]
    I --> J[Exit 2]
```

---

## 2. Alur Autentikasi dan Menu Utama

```mermaid
flowchart TD
    M0[Menu Utama<br/>Status: Belum login] --> P{Pilihan}
    P -- 1 --> R[Registrasi]
    R --> R1[Validasi username & password]
    R1 -- gagal --> R2[Tampilkan alasan] --> M0
    R1 -- berhasil --> R3[Hash password Argon2id<br/>Simpan user + log 'Registrasi akun'<br/>dalam satu transaksi] --> M0
    P -- 2 --> L[Login]
    L --> L1{Username ada &<br/>password cocok?}
    L1 -- tidak --> L2[Pesan umum:<br/>Username atau password salah.] --> M0
    L1 -- ya --> L3[Catat log 'Login'<br/>set sesi di memori] --> MU[Menu Pengguna]
    P -- 3 --> H[Help & About] --> M0
    P -- 4 --> X[Keluar aplikasi]

    MU --> Q{Pilihan}
    Q -- 1 --> AM[Account Management]
    Q -- 2 --> CT[Cryptography Tools]
    Q -- 3 --> AH[Activity History milik user login]
    Q -- 4 --> LO[Catat log 'Logout'<br/>hapus sesi] --> M0

    AM --> AM1[Lihat Profil / Ubah Username / Ubah Password / Kembali]
    AM1 --> MU
    CT --> CT1[Argon2id / SHA-256 / HMAC-SHA-256 / Vigenere Cipher / Kembali]
    CT1 --> MU
    AH --> MU
```

---

## 3. Alur Cryptography Tools

```mermaid
flowchart TD
    CT[Menu Cryptography Tools] --> P{Pilihan}
    P -- 1 --> AR[Argon2id]
    P -- 2 --> SH[SHA-256]
    P -- 3 --> HM[HMAC-SHA-256]
    P -- 4 --> VG[Vigenere Cipher]
    P -- 5 --> MU[Kembali ke Menu Pengguna]

    AR --> AR1{Hash atau Verifikasi?}
    AR1 -- hash --> AR2[Hash password dengan salt acak<br/>Catat log Argon2id hash]
    AR1 -- verifikasi --> AR3{Format hash valid?}
    AR3 -- tidak --> AR4[Error, tidak dicatat]
    AR3 -- ya --> AR5[COCOK atau TIDAK COCOK<br/>keduanya dicatat log verifikasi]

    SH --> SH1{Hash teks atau file?}
    SH1 -- teks --> SH2[Tidak kosong<br/>Catat log SHA-256 teks]
    SH1 -- file --> SH3[Baca streaming 64 KiB<br/>Catat log SHA-256 file]

    HM --> HM1{Generate atau Verifikasi?}
    HM1 -- generate --> HM2[Pesan + secret key<br/>Catat log HMAC generate]
    HM1 -- verifikasi --> HM3{Format 64 hex valid?}
    HM3 -- tidak --> HM4[Error, tidak dicatat]
    HM3 -- ya --> HM5[HMAC VALID atau HMAC TIDAK VALID<br/>keduanya dicatat log verifikasi]

    VG --> VG1{Pilihan}
    VG1 -- 1 --> VG2[Enkripsi teks + kunci]
    VG1 -- 2 --> VG3[Dekripsi teks + kunci]
    VG1 -- 3 --> VG4[Kriptanalisis ciphertext]
    VG1 -- 4 --> CT

    VG2 --> VG5[Catat log Vigenere enkripsi]
    VG3 --> VG6[Catat log Vigenere dekripsi]
    VG4 --> VG7[Catat log Vigenere kriptanalisis<br/>jika berhasil]
```

---

## 4. Alur Kriptanalisis Vigenère

```mermaid
flowchart TD
    A[Input ciphertext] --> B{Ada huruf alfabet?}
    B -- tidak --> E1[Error EmptyText]
    B -- ya --> C[Hitung huruf A-Z/a-z<br/>non-alfabet diabaikan]
    C --> D{Jumlah huruf minimal 50?}
    D -- tidak --> E2[Error TooShortForAnalysis<br/>tampilkan jumlah huruf]
    D -- ya --> F[Tentukan panjang kunci maksimal:<br/>min 20, jumlah_huruf / 4]
    F --> G[Kasiski examination:<br/>trigram berulang & jarak kemunculan]
    F --> H[Index of Coincidence:<br/>rata-rata IoC tiap kolom]
    G --> I[Kandidat panjang kunci:<br/>1, 6 IoC teratas, panjang dari Kasiski]
    H --> I
    I --> J[Untuk setiap model bahasa:<br/>Indonesia dan Inggris]
    J --> K[Untuk setiap panjang kunci kandidat:<br/>chi-square per kolom menjadi huruf kunci]
    K --> L[Hitung skor total + penalti BIC<br/>panjang_kunci - 1 dikali ln jumlah_huruf]
    L --> M[Pilih kandidat skor terbaik<br/>minimalkan periode kunci berulang]
    M --> N[Dekripsi ciphertext dengan kunci<br/>mempertahankan kapitalisasi & non-alfabet]
    N --> O[Tampilkan jumlah huruf, panjang kunci,<br/>kunci, model bahasa, plaintext]
    O --> P[Catat log<br/>Alat kriptografi: Vigenere Cipher kriptanalisis]
```

---

## 5. Alur Benchmark `--benchmark`

```mermaid
flowchart TD
    A[safelogin --benchmark] --> B[Tidak membuka database]
    B --> C[Cetak info versi, profil build, platform]
    C --> D[Argon2id hash & verifikasi<br/>5 iterasi]
    C --> E[SHA-256 teks/byte 1 MiB<br/>20 iterasi]
    C --> F[SHA-256 file streaming 8 MiB<br/>3 iterasi, file temp dihapus]
    C --> G[HMAC-SHA-256 generate & verifikasi 512 KiB<br/>20 iterasi]
    C --> H[Vigenere enkripsi & dekripsi 256 KiB<br/>20 iterasi]
    D --> I[Hitung rata-rata, median, throughput]
    E --> I
    F --> I
    G --> I
    H --> I
    I --> J[Cetak tabel 8 operasi]
    J --> K[Exit 0]
```

---

## 6. Skema Database (ER Diagram)

```mermaid
erDiagram
    USERS ||--o{ ACTIVITY_LOGS : "memiliki"
    USERS {
        INTEGER id PK "AUTOINCREMENT"
        TEXT username "UNIQUE, lowercase"
        TEXT password_hash "encoded Argon2id"
        TEXT created_at "UTC YYYY-MM-DD HH:MM:SS.mmm"
        TEXT updated_at "UTC YYYY-MM-DD HH:MM:SS.mmm"
    }
    ACTIVITY_LOGS {
        INTEGER id PK "AUTOINCREMENT"
        INTEGER user_id FK "REFERENCES users(id) ON DELETE CASCADE"
        TEXT activity "label aktivitas"
        TEXT created_at "UTC YYYY-MM-DD HH:MM:SS.mmm"
    }
```

Catatan:

- `activity_logs` hanya menyimpan `user_id`, label aktivitas, dan waktu. Password, secret key, pesan, plaintext, ciphertext, kunci Vigenère, dan output kriptografi tidak pernah disimpan.
- Semua query memakai parameter terikat (`?1`, `?2`, ...).
- `PRAGMA foreign_keys = ON` diaktifkan setiap kali database dibuka.
