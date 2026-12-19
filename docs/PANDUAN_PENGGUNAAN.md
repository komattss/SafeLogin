# Panduan Penggunaan SafeLogin Kampus

Panduan ini menjelaskan fungsi setiap menu, input yang diminta, aturan validasi, dan contoh output yang benar.

> **Catatan penulisan:** Label menu di aplikasi memakai **`Vigenere`** (ASCII) agar aman di semua terminal, sedangkan dokumen ini memakai **`Vigenère`** pada teks penjelasan.

> Kembali ke [README utama](../README.md) · Belum bisa menjalankan aplikasi? Baca [Cara Menjalankan](CARA_MENJALANKAN.md).

---

## 1. Konvensi dan Kebiasaan Dasar

- Menu dipilih dengan mengetik **angka** lalu menekan **Enter**.
- Pilihan **Kembali** membawa kamu ke menu sebelumnya.
- Input **password**, **secret key HMAC**, dan **kunci Vigenère** tidak ditampilkan saat diketik di terminal interaktif. Ini normal. Ciphertext untuk kriptanalisis dan teks biasa ditampilkan seperti biasa saat diketik.
- Jika salah memasukkan pilihan menu, aplikasi menampilkan peringatan dan kembali ke menu yang sama.
- Semua waktu yang ditampilkan memakai zona **UTC**.
- Untuk keluar dari aplikasi dengan rapi, gunakan menu **Keluar** setelah logout.
- Benchmark dijalankan dari terminal (bukan dari menu) dengan `safelogin --benchmark`; lihat [Cara Menjalankan](CARA_MENJALANKAN.md).

---

## 2. Mulai Cepat

1. Jalankan aplikasi, lalu pilih **1. Registrasi**.
   - Username: `budi_01`
   - Password: `Rahasia123`
   - Konfirmasi password: `Rahasia123`
2. Pilih **2. Login**, masukkan `budi_01` dan `Rahasia123`.
3. Setelah masuk Menu Pengguna, coba **1. Account Management → 1. Lihat Profil**.
4. Buka **2. Cryptography Tools** untuk mencoba Argon2id, SHA-256, HMAC-SHA-256, dan Vigenère Cipher (enkripsi, dekripsi, dan kriptanalisis).
5. Buka **3. Activity History** untuk melihat riwayat akun.
6. Pilih **4. Logout**, lalu **4. Keluar** dari menu utama.
7. (Opsional, dari terminal) jalankan `safelogin --benchmark` untuk melihat hasil benchmark.

---

## 3. Menu Utama (Belum Login)

```text
[1] Registrasi
[2] Login
[3] Help & About
[4] Keluar
```

### 1. Registrasi

Aplikasi meminta:

1. **Username**
2. **Password** (tersembunyi)
3. **Konfirmasi password** (tersembunyi)

Aturan username:

- Panjang 3–30 karakter.
- Diawali huruf.
- Hanya boleh berisi huruf, angka, dan underscore (`_`).
- Tidak boleh mengandung spasi atau simbol lain.
- Otomatis diubah ke huruf kecil dan di-trim. Contoh: `  Budi_01  ` disimpan sebagai `budi_01`.
- Harus unik; `budi_01`, `BUDI_01`, dan `Budi_01` dianggap username yang sama.

Aturan password akun:

- Panjang 8–128 karakter.
- Mengandung minimal satu huruf dan satu angka.
- Tidak di-trim (spasi di awal/akhir ikut dihitung).
- Konfirmasi password harus sama persis.

Jika berhasil:

```text
[BERHASIL] Registrasi berhasil untuk username 'budi_01'. Silakan login.
```

Jika gagal, aplikasi menampilkan alasannya, misalnya:

```text
[GAGAL] Registrasi gagal: Username sudah digunakan.
[GAGAL] Registrasi gagal: Password harus 8-128 karakter.
[GAGAL] Registrasi gagal: Password harus mengandung minimal satu huruf dan satu angka.
[GAGAL] Registrasi gagal: Password dan konfirmasi password tidak sama.
```

### 2. Login

Aplikasi meminta username dan password (tersembunyi).

- Username tidak peka huruf besar/kecil dan spasi awal/akhir diabaikan.
- Jika berhasil, aktivitas `Login` dicatat dan Menu Pengguna terbuka.
- Jika gagal (username tidak ada, password salah, atau input kosong), aplikasi menampilkan pesan umum:

```text
[GAGAL] Login gagal: Username atau password salah.
```

Pesan yang sama dipakai untuk username tidak ditemukan dan password salah agar tidak membocorkan username mana yang terdaftar.

### 3. Help & About

Menampilkan:

- Penjelasan singkat Argon2id, SHA-256, HMAC-SHA-256, dan Vigenère Cipher (termasuk kriptanalisis, syarat minimal 50 huruf, dan metode Kasiski/IoC/chi-square).
- Catatan keamanan dan keterbatasan aplikasi.
- Nama, versi, mode, dan lokasi database yang sedang dipakai.
- Informasi tentang environment variable `SAFELOGIN_DB_PATH`.
- Info perintah `safelogin --benchmark` dan `safelogin --help`.

Tekan Enter untuk kembali ke menu utama.

### 4. Keluar

Menutup aplikasi. Jika sedang login, logout terlebih dahulu melalui Menu Pengguna agar aktivitas logout tercatat.

---

## 4. Menu Pengguna (Setelah Login)

```text
[1] Account Management
[2] Cryptography Tools
[3] Activity History
[4] Logout
```

Header menu menampilkan username yang sedang login, misalnya `Login sebagai: budi_01`.

---

## 5. Account Management

```text
[1] Lihat Profil
[2] Ubah Username
[3] Ubah Password
[4] Kembali
```

### 1. Lihat Profil

Menampilkan data akun yang sedang login:

```text
── Profil Pengguna ──
  ID Pengguna      : 1
  Username         : budi_01
  Dibuat (UTC)     : 2026-12-17 01:00:00.000
  Diperbarui (UTC) : 2026-12-17 01:00:00.000
```

`Diperbarui (UTC)` berubah ketika username atau password diubah.

### 2. Ubah Username

Aplikasi meminta:

1. **Username baru**
2. **Password saat ini** (tersembunyi)

Aturan:

- Username baru mengikuti aturan yang sama seperti saat registrasi.
- Username baru tidak boleh sama dengan username saat ini (tanpa membedakan huruf besar/kecil).
- Username baru tidak boleh sudah dipakai pengguna lain.
- Password saat ini harus benar.

Jika berhasil, username di sesi langsung diperbarui dan aktivitas `Ubah username` dicatat. Gunakan username baru pada login berikutnya.

Pesan error yang mungkin muncul:

```text
[GAGAL] Gagal mengubah username: Password saat ini salah.
[GAGAL] Gagal mengubah username: Username sudah digunakan.
[GAGAL] Gagal mengubah username: Username baru sama dengan username saat ini.
```

### 3. Ubah Password

Aplikasi meminta:

1. **Password saat ini** (tersembunyi)
2. **Password baru** (tersembunyi)
3. **Konfirmasi password baru** (tersembunyi)

Aturan:

- Password saat ini harus benar.
- Password baru harus memenuhi kebijakan password akun (8–128 karakter, ada huruf dan angka).
- Konfirmasi harus sama dengan password baru.
- Password baru tidak boleh sama dengan password saat ini.

Jika berhasil, aktivitas `Ubah password` dicatat dan password baru langsung dipakai untuk login berikutnya. Sesi saat ini tetap login.

Pesan error yang mungkin muncul:

```text
[GAGAL] Gagal mengubah password: Password saat ini salah.
[GAGAL] Gagal mengubah password: Password dan konfirmasi password tidak sama.
[GAGAL] Gagal mengubah password: Password harus 8-128 karakter.
[GAGAL] Gagal mengubah password: Password baru tidak boleh sama dengan password saat ini.
```

### 4. Kembali

Kembali ke Menu Pengguna.

---

## 6. Cryptography Tools

```text
[1] Argon2id
[2] SHA-256
[3] HMAC-SHA-256
[4] Vigenere Cipher
[5] Kembali
```

Setiap alat yang berhasil diproses akan dicatat ke Activity History **hanya sebagai label aktivitas**, tanpa pesan, password, secret key, plaintext, ciphertext, kunci, atau output kriptografi.

> **Penting:** Verifikasi Argon2id yang menghasilkan `COCOK` maupun `TIDAK COCOK`, serta verifikasi HMAC yang menghasilkan `HMAC VALID` maupun `HMAC TIDAK VALID`, **sama-sama dicatat** selama format input valid. Input kosong atau format hash/HMAC yang tidak valid menghasilkan error dan tidak dicatat.

### 6.1 Argon2id

```text
[1] Hash password
[2] Verifikasi password
[3] Kembali
```

#### Hash password

1. Pilih `1`.
2. Masukkan password yang akan di-hash (tersembunyi, tidak boleh kosong).
3. Aplikasi menampilkan encoded hash Argon2id, contoh format:

```text
[BERHASIL] Hash Argon2id berhasil dibuat:
  $argon2id$v=19$m=19456,t=2,p=1$<salt_base64>$<hash_base64>
```

Catatan:

- Hash yang dihasilkan berbeda setiap kali dijalankan, walaupun password-nya sama, karena salt acak selalu baru.
- Ini normal dan justru merupakan fitur keamanan Argon2id.
- Alat ini menerima password tidak kosong apa pun; kebijakan password akun (8–128 karakter, huruf + angka) hanya berlaku untuk akun.

#### Verifikasi password

1. Pilih `2`.
2. Masukkan password yang akan diverifikasi (tersembunyi).
3. Tempel encoded hash Argon2id (terlihat di layar; boleh diawali/diakhiri spasi).
4. Hasil:

```text
[BERHASIL] COCOK: Password sesuai dengan hash Argon2id.
[PERINGATAN] TIDAK COCOK: Password tidak sesuai dengan hash Argon2id.
```

Jika format hash bukan Argon2id yang valid atau password kosong, aplikasi menampilkan pesan gagal dan tidak mencatat aktivitas alat.

### 6.2 SHA-256

```text
[1] Hash teks
[2] Hash file (streaming)
[3] Kembali
```

#### Hash teks

1. Pilih `1`.
2. Masukkan teks tidak kosong (spasi di awal/akhir dipertahankan; hanya Enter kosong yang ditolak).
3. Aplikasi menampilkan 64 karakter hexadecimal lowercase.

Contoh:

| Input | Output |
|---|---|
| `abc` | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| `abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq` | `248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1` |

#### Hash file (streaming)

1. Pilih `2`.
2. Masukkan lokasi file, misalnya:

   ```text
   C:\SPACE\SafeLogin\contoh.txt
   ```

   Kamu juga boleh mengapit path dengan tanda kutip ganda atau tunggal, misalnya hasil *drag and drop*:

   ```text
   "C:\SPACE\SafeLogin\contoh.txt"
   ```

3. Aplikasi membaca file bertahap 64 KiB per blok lalu menampilkan hash-nya.

Catatan:

- File kosong tetap valid dan menghasilkan hash file kosong standar SHA-256.
- Path kosong, file tidak ada, atau file tidak dapat dibaca akan menghasilkan pesan gagal.
- Jika file berisi teks `abc` tanpa newline, hash file sama dengan hash teks `abc`.

### 6.3 HMAC-SHA-256

```text
[1] Generate HMAC
[2] Verifikasi HMAC
[3] Kembali
```

#### Generate HMAC

1. Pilih `1`.
2. Masukkan **pesan** (terlihat, tidak boleh kosong).
3. Masukkan **secret key** (tersembunyi, tidak boleh kosong).
4. Aplikasi menampilkan 64 karakter hexadecimal.

Contoh:

```text
Pesan      : what do ya want for nothing?
Secret key : Jefe
HMAC       : 5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843
```

#### Verifikasi HMAC

1. Pilih `2`.
2. Masukkan pesan.
3. Masukkan secret key (tersembunyi).
4. Masukkan nilai HMAC yang diharapkan: tepat 64 karakter hexadecimal. Huruf besar/kecil diterima dan spasi di awal/akhir diabaikan.
5. Hasil:

```text
[BERHASIL] HMAC VALID: pesan dan secret key cocok dengan nilai HMAC.
[PERINGATAN] HMAC TIDAK VALID: pesan, secret key, atau nilai HMAC tidak cocok.
```

Jika format nilai HMAC salah (bukan 64 karakter hexadecimal), aplikasi menampilkan:

```text
[GAGAL] Verifikasi HMAC gagal: Nilai HMAC harus berupa 64 karakter hexadecimal (32 byte).
```

Verifikasi dilakukan secara **constant-time** menggunakan `Mac::verify_slice` dari crate `hmac`.

Baik hasil `HMAC VALID` maupun `HMAC TIDAK VALID` dicatat ke Activity History sebagai `Alat kriptografi: HMAC-SHA-256 (verifikasi)` selama format input valid. Jika pesan/secret key kosong atau nilai HMAC bukan 64 karakter hexadecimal, aktivitas **tidak** dicatat.

### 6.4 Vigenère Cipher

Label menu di aplikasi: **`Vigenere Cipher`** (tanpa aksen).

```text
[1] Enkripsi teks
[2] Dekripsi teks
[3] Kriptanalisis ciphertext
[4] Kembali
```

Aturan:

- Teks tidak boleh kosong.
- Kunci tidak boleh kosong dan hanya boleh berisi huruf `A-Z`/`a-z`. Spasi, angka, dan simbol pada kunci ditolak.
- Kunci tidak peka huruf besar/kecil.
- Huruf besar/kecil pada teks dipertahankan.
- Spasi, angka, tanda baca, dan karakter non-alfabet lain tidak diubah serta tidak memajukan posisi kunci.

#### Enkripsi teks

1. Pilih `1`.
2. Masukkan plaintext.
3. Masukkan kunci Vigenère (tersembunyi).
4. Aplikasi menampilkan ciphertext.

#### Dekripsi teks

1. Pilih `2`.
2. Masukkan ciphertext.
3. Masukkan kunci yang sama (tersembunyi).
4. Aplikasi menampilkan plaintext.

Contoh:

| Plaintext | Kunci | Ciphertext |
|---|---|---|
| `ATTACKATDAWN` | `LEMON` | `LXFOPVEFRNHR` |
| `Attack at dawn!` | `LEMON` | `Lxfopv ef rnhr!` |

Mendekripsi `Lxfopv ef rnhr!` dengan kunci `LEMON` menghasilkan `Attack at dawn!`.

Pesan error yang mungkin muncul untuk enkripsi/dekripsi:

```text
[GAGAL] Gagal memproses teks: Teks tidak boleh kosong.
[GAGAL] Gagal memproses teks: Kunci tidak boleh kosong.
[GAGAL] Gagal memproses teks: Kunci hanya boleh berisi huruf A-Z atau a-z (tanpa spasi, angka, atau simbol).
```

#### Kriptanalisis ciphertext

1. Pilih `3`.
2. Masukkan ciphertext yang akan dianalisis (minimal **50 huruf alfabet**; disarankan **200 huruf atau lebih**).
3. Aplikasi menampilkan jumlah huruf, panjang kunci, kunci terdeteksi, model bahasa yang dipilih (Indonesia atau Inggris), dan plaintext hasil dekripsi.

Contoh ciphertext (373 huruf, enkripsi teks bahasa Inggris dengan kunci `KRIPTOGRAFI`):

```text
Dym fnwib bwwge ndq xadpx wfvz ias rrzd lyx ewbzk khj keiqdng irt bidtptl txfm ypo nqcwcc rni eyeltkg cyy ypo uwv bg gcwfgc zv hnqn r hzzbp mkxfe jisovv udkboeg gmpfzt ufkrkkick. Kgrdzfgwizyg xl hnv pwimkqrx otu sycnp wu msiynnyeva uhf yvczzo twbfitzcfbsfv xg hnv pwmcvvrx cl rdambjigbor semifzwg, tbj tlfaczkpe qoghjzc jcra oy khj Dsxmcxfk tiupoi igx sdteqtoeb hnppvcya pfz jgrkisyixuqcz vun fwmalmcvm geaqgcza rtb hiefs gviz xbiiyubsfv hvvkdex.
```

Hasil yang diharapkan:

```text
[BERHASIL] Kriptanalisis berhasil:
  Jumlah huruf     : 373
  Panjang kunci    : 11
  Kunci terdeteksi : KRIPTOGRAFI
  Model bahasa     : Inggris
  Plaintext hasil dekripsi:
  The quick brown fox jumps over the lazy dog while the curious cat watches from the window and wonders why the dog is always in such a hurry every single morning before breakfast. Cryptography is the practice and study of techniques for secure communication in the presence of adversarial behavior, and classical ciphers such as the Vigenere cipher are excellent subjects for understanding how frequency analysis can break weak encryption schemes.
```

Cara kerja singkat: aplikasi memakai **Kasiski examination** dan **Index of Coincidence** untuk menyaring kandidat panjang kunci (maksimal 20), lalu **frequency analysis (chi-square)** untuk memulihkan pergeseran tiap kolom. Model bahasa Indonesia dan Inggris diuji otomatis, dan skor diberi penalti panjang kunci (BIC) agar tidak memilih kunci yang terlalu panjang. Plaintext dihasilkan memakai fungsi dekripsi yang sama, sehingga kapitalisasi dan karakter non-alfabet dipertahankan.

Pesan error yang mungkin muncul:

```text
[GAGAL] Kriptanalisis gagal: Ciphertext terlalu pendek untuk kriptanalisis otomatis: 24 huruf (minimal 50 huruf; disarankan 200 huruf atau lebih).
```

Catatan:

- Input kosong ditolak dengan pesan `Kriptanalisis gagal: Teks tidak boleh kosong.`
- Hanya huruf `A-Z`/`a-z` yang dihitung dan dianalisis; spasi, angka, dan tanda baca tidak diubah.
- Jika ciphertext huruf kecil, plaintext yang ditampilkan juga huruf kecil; kapitalisasi ciphertext dipertahankan.
- Kriptanalisis bersifat statistik sehingga tidak dijamin berhasil untuk ciphertext sangat pendek, teks acak, atau kunci sangat panjang.
- Kriptanalisis yang berhasil dicatat sebagai `Alat kriptografi: Vigenere Cipher (kriptanalisis)` tanpa menyimpan ciphertext, kunci, atau plaintext.

> Vigenère Cipher hanya untuk edukasi. Cipher ini tidak aman untuk melindungi data modern.

---

## 7. Activity History

Menu **3. Activity History** menampilkan riwayat aktivitas milik akun yang sedang login saja, diurutkan dari yang terbaru.

Contoh tampilan:

```text
── Activity History - budi_01 ──
  No   Waktu (UTC)              Aktivitas
  ----------------------------------------------------------------------------
  1    2026-12-17 01:05:00.000  Alat kriptografi: SHA-256 (teks)
  2    2026-12-17 01:04:00.000  Alat kriptografi: Argon2id (hash)
  3    2026-12-17 01:03:00.000  Login
  4    2026-12-17 01:02:00.000  Registrasi akun

[INFO] Total 4 aktivitas. Hanya riwayat milik akun Anda yang ditampilkan.
```

Label aktivitas yang mungkin muncul:

- `Registrasi akun`
- `Login`
- `Logout`
- `Ubah username`
- `Ubah password`
- `Alat kriptografi: Argon2id (hash)`
- `Alat kriptografi: Argon2id (verifikasi)`
- `Alat kriptografi: SHA-256 (teks)`
- `Alat kriptografi: SHA-256 (file)`
- `Alat kriptografi: HMAC-SHA-256 (generate)`
- `Alat kriptografi: HMAC-SHA-256 (verifikasi)`
- `Alat kriptografi: Vigenere Cipher (enkripsi)`
- `Alat kriptografi: Vigenere Cipher (dekripsi)`
- `Alat kriptografi: Vigenere Cipher (kriptanalisis)`

Yang **tidak** dicatat:

- Password atau hash password.
- Secret key HMAC.
- Pesan, plaintext, ciphertext, kunci Vigenère, atau output hash/HMAC.
- Login yang gagal.
- Verifikasi Argon2id/HMAC atau kriptanalisis yang gagal karena input kosong atau format tidak valid.

Isolasi data: riwayat pengguna lain tidak pernah muncul di akun kamu, dan akun lain tidak bisa membuka profil atau riwayatmu melalui menu aplikasi.

---

## 8. Logout

Memilih **4. Logout** akan:

1. Mencatat aktivitas `Logout` untuk akun yang sedang login.
2. Menghapus sesi dari memori aplikasi.
3. Mengembalikan tampilan ke Menu Utama.

Jika pencatatan log gagal, aplikasi tetap mengeluarkan kamu dari sesi dan menampilkan peringatan.

---

## 9. Ringkasan Validasi Input

| Input | Aturan |
|---|---|
| Username | 3–30 karakter, diawali huruf, hanya huruf/angka/underscore, unik tanpa membedakan huruf besar/kecil |
| Password akun | 8–128 karakter, minimal satu huruf dan satu angka, konfirmasi harus sama |
| Password saat ini | Wajib benar untuk ubah username/password |
| Password baru | Valid sesuai kebijakan dan tidak sama dengan password saat ini |
| Password alat Argon2id | Tidak boleh kosong |
| Teks SHA-256 | Tidak boleh kosong |
| Lokasi file SHA-256 | Tidak boleh kosong, file harus bisa dibuka/dibaca |
| Pesan & secret key HMAC | Keduanya tidak boleh kosong |
| Nilai HMAC | 64 karakter hexadecimal; spasi awal/akhir diabaikan |
| Teks Vigenère | Tidak boleh kosong |
| Kunci Vigenère | Tidak boleh kosong, hanya huruf A-Z/a-z |
| Ciphertext kriptanalisis Vigenère | Minimal 50 huruf alfabet A-Z/a-z; disarankan 200+; karakter non-alfabet diabaikan saat menghitung |

---

## 10. Catatan Keamanan

- Database SQLite **tidak dienkripsi**. Siapa pun yang bisa mengakses file database dapat membaca atau memodifikasi isinya.
- Password akun tidak pernah disimpan sebagai plaintext; yang disimpan hanya encoded hash Argon2id.
- HMAC bukan enkripsi: pesan asli tetap terlihat.
- SHA-256 bukan pengganti Argon2id untuk menyimpan password.
- Aplikasi ini adalah proyek edukasi lokal, bukan sistem autentikasi produksi.

Daftar lengkap keterbatasan ada di [README utama](../README.md#keterbatasan-keamanan).

---

## Langkah Berikutnya

- Ikuti [Skenario Demo Presentasi](DEMO_PRESENTASI.md) untuk memperlihatkan semua fitur dalam satu alur.
- Baca [Cara Menjalankan](CARA_MENJALANKAN.md) jika mengalami kendala instalasi atau build.
