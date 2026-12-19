# Skenario Demo Presentasi SafeLogin Kampus

Dokumen ini berisi urutan demonstrasi siap pakai untuk tugas akhir. Estimasi waktu: **10–15 menit**.

> Kembali ke [README utama](../README.md) · Lihat [Panduan Penggunaan](PANDUAN_PENGGUNAAN.md) · [Bank Pertanyaan Dosen](PERTANYAAN_DOSEN.md)

---

## 1. Persiapan Sebelum Presentasi

### a. Build versi release

```powershell
cd C:\SPACE\SafeLogin
cargo build --release
```

### b. Siapkan database demo yang bersih

Tutup aplikasi jika sedang berjalan, lalu hapus database demo lama:

```powershell
Remove-Item -Force -ErrorAction SilentlyContinue .\safelogin.db
```

Alternatif yang lebih aman: gunakan database khusus demo lewat environment variable.

```powershell
$env:SAFELOGIN_DB_PATH = "C:\SPACE\SafeLogin\demo.db"
Remove-Item -Force -ErrorAction SilentlyContinue .\demo.db
.\target\release\safelogin.exe
```

### c. Siapkan file contoh untuk SHA-256 file

Buat file `contoh.txt` yang berisi `abc` **tanpa newline**:

**Windows PowerShell**

```powershell
Set-Content -Path .\contoh.txt -Value 'abc' -NoNewline -Encoding ascii
```

**Linux / macOS**

```bash
printf 'abc' > contoh.txt
```

Jika berhasil, hash file `contoh.txt` akan sama dengan hash teks `abc`, yaitu:

```text
ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad
```

### d. Siapkan ciphertext untuk kriptanalisis Vigenère

Siapkan teks berikut (373 huruf alfabet) agar bisa ditempel saat demo kriptanalisis. Simpan juga di file `ciphertext.txt` sebagai cadangan:

```text
Dym fnwib bwwge ndq xadpx wfvz ias rrzd lyx ewbzk khj keiqdng irt bidtptl txfm ypo nqcwcc rni eyeltkg cyy ypo uwv bg gcwfgc zv hnqn r hzzbp mkxfe jisovv udkboeg gmpfzt ufkrkkick. Kgrdzfgwizyg xl hnv pwimkqrx otu sycnp wu msiynnyeva uhf yvczzo twbfitzcfbsfv xg hnv pwmcvvrx cl rdambjigbor semifzwg, tbj tlfaczkpe qoghjzc jcra oy khj Dsxmcxfk tiupoi igx sdteqtoeb hnppvcya pfz jgrkisyixuqcz vun fwmalmcvm geaqgcza rtb hiefs gviz xbiiyubsfv hvvkdex.
```

Ciphertext ini adalah enkripsi teks bahasa Inggris dengan kunci `KRIPTOGRAFI`. Hasil kriptanalisis yang diharapkan: kunci `KRIPTOGRAFI`, panjang kunci 11, model bahasa `Inggris`.

### e. Gunakan terminal yang nyaman

Gunakan **Windows Terminal** atau PowerShell 7 agar warna dan karakter kotak tampil rapi. Jika presentasi memakai proyektor dengan terminal lama, warna bisa dinonaktifkan dengan `NO_COLOR=1`.

### f. Checklist singkat

- [ ] `target\release\safelogin.exe` ada (hasil `cargo build --release`).
- [ ] Database demo sudah bersih (gunakan `SAFELOGIN_DB_PATH` ke `demo.db` agar `safelogin.db` milikmu tidak tersentuh).
- [ ] File `contoh.txt` berisi `abc` tanpa newline.
- [ ] Ciphertext kriptanalisis sudah siap di clipboard atau file `ciphertext.txt`.
- [ ] Terminal sudah diperbesar agar output mudah dibaca.
- [ ] Catatan hasil yang diharapkan (bagian 4) sudah dibuka.

---

## 2. Alur Demo Utama

Jalankan aplikasi:

```powershell
.\target\release\safelogin.exe
```

Ikuti tabel berikut dari atas ke bawah. Kolom **Input** adalah yang diketikkan saat diminta.

| No | Menu / Aksi | Input | Hasil yang Diharapkan |
|---|---|---|---|
| 1 | Menu Utama → Registrasi | `1`; username `budi_01`; password `Rahasia123`; konfirmasi `Rahasia123` | `Registrasi berhasil untuk username 'budi_01'` |
| 2 | Menu Utama → Login | `2`; username `budi_01`; password `Rahasia123` | `Login berhasil. Selamat datang, budi_01!` |
| 3 | Menu Pengguna → Account Management → Lihat Profil | `1`; `1` | Profil menampilkan ID, username `budi_01`, waktu dibuat dan diperbarui (UTC) |
| 4 | Kembali ke Menu Pengguna | Enter, lalu `4` (Kembali dari Account Management) | Kembali ke Menu Pengguna |
| 5 | Cryptography Tools → Argon2id → Hash password | `2`; `1`; `1`; password `ContohHash123` | Muncul hash `$argon2id$v=19$m=19456,t=2,p=1$...`; **salin hash ini** |
| 6 | Argon2id → Verifikasi password | `2`; password `ContohHash123`; tempel hash dari langkah 5 | `COCOK: Password sesuai dengan hash Argon2id.` |
| 7 | Kembali ke Cryptography Tools | `3` | Kembali ke daftar alat kriptografi |
| 8 | SHA-256 → Hash teks | `2`; `1`; teks `abc` | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| 9 | SHA-256 → Hash file | `2`; path file `contoh.txt` (boleh diapit tanda kutip) | Hash yang sama: `ba7816bf...f20015ad` |
| 10 | Kembali ke Cryptography Tools | `3` | Kembali ke daftar alat |
| 11 | HMAC-SHA-256 → Generate HMAC | `3`; `1`; pesan `what do ya want for nothing?`; secret key `Jefe` | `5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843` |
| 12 | HMAC-SHA-256 → Verifikasi HMAC | `3`; `2`; pesan yang sama; secret key `Jefe`; nilai HMAC dari langkah 11 | `HMAC VALID: pesan dan secret key cocok dengan nilai HMAC.` |
| 13 | (Opsional) Uji HMAC tidak valid | `3`; `2`; pesan yang sama; secret key `Jefe`; ubah satu karakter nilai HMAC (misalnya ganti karakter terakhir menjadi `0`) | `HMAC TIDAK VALID: ...`; tetap menambah 1 log verifikasi |
| 14 | Kembali ke Cryptography Tools | `3` | Kembali ke daftar alat |
| 15 | Vigenère Cipher → Enkripsi | `4`; `1`; plaintext `Attack at dawn!`; kunci `LEMON` | `Lxfopv ef rnhr!` |
| 16 | Vigenère Cipher → Dekripsi | `4`; `2`; ciphertext `Lxfopv ef rnhr!`; kunci `LEMON` | `Attack at dawn!` |
| 17 | Vigenère Cipher → Kriptanalisis ciphertext | `4`; `3`; tempel ciphertext 373 huruf dari bagian 1.d | `Kunci terdeteksi : KRIPTOGRAFI`; `Panjang kunci : 11`; `Model bahasa : Inggris`; plaintext Inggris utuh (diawali `The quick brown fox...`) |
| 18 | Kembali ke Menu Pengguna | `4` (Kembali dari submenu Vigenère), lalu `5` (Kembali dari Cryptography Tools) | Kembali ke Menu Pengguna |
| 19 | Activity History | `3` | Riwayat `budi_01` tampil, terbaru di atas; hanya berisi label aktivitas dan waktu, tanpa password/secret/pesan. Tanpa langkah 13 ada **11 aktivitas**; dengan langkah 13 ada **12 aktivitas** (dua log `HMAC-SHA-256 (verifikasi)`). |
| 20 | Logout | `4` | `Logout berhasil. Sampai jumpa, budi_01!` |
| 21 | Menu Utama → Registrasi pengguna kedua | `1`; username `siti_02`; password `SandiSiti789`; konfirmasi `SandiSiti789` | Registrasi `siti_02` berhasil |
| 22 | Login pengguna kedua | `2`; `siti_02`; `SandiSiti789` | Login berhasil sebagai `siti_02` |
| 23 | Activity History pengguna kedua | `3` | Hanya ada 2 aktivitas: `Login` dan `Registrasi akun`. Aktivitas `budi_01` tidak terlihat → bukti isolasi data |
| 24 | Logout pengguna kedua | `4` | Logout berhasil |
| 25 | Help & About | `3` | Penjelasan empat algoritma (termasuk kriptanalisis), catatan keamanan, versi, dan lokasi database. Tekan Enter untuk kembali. |
| 26 | Keluar | `4` | Aplikasi berhenti dengan pesan terima kasih |
| 27 | (Di terminal terpisah) Benchmark release | `.\target\release\safelogin.exe --benchmark` | Tabel 8 operasi: Argon2id, SHA-256 teks/file, HMAC generate/verifikasi, Vigenère enkripsi/dekripsi, lengkap dengan rata-rata, median, throughput |

> Catatan langkah 4 dan 18: setelah `Lihat Profil` atau aksi lain selesai, tekan **Enter** pada prompt `Tekan Enter untuk melanjutkan...` sebelum mengetik pilihan berikutnya.
>
> Catatan langkah 13: verifikasi HMAC dengan format input valid selalu dicatat, baik hasilnya `HMAC VALID` maupun `HMAC TIDAK VALID`. Ini sengaja ditunjukkan agar terlihat bahwa Activity History mencatat hasil verifikasi, bukan hanya yang berhasil.

---

## 3. Poin yang Bisa Dijelaskan Saat Demo

### Saat registrasi dan login

- Password tidak disimpan sebagai plaintext. Aplikasi menghitung hash Argon2id dengan salt acak, lalu menyimpan encoded hash-nya.
- Username dinormalisasi ke huruf kecil dan harus unik.
- Login yang gagal memakai pesan umum `Username atau password salah.` agar tidak membocorkan apakah username terdaftar.

### Saat Argon2id

- Argon2id adalah fungsi satu arah yang sengaja lambat dan membutuhkan memori (19 MiB, 2 iterasi, paralelisme 1), sehingga mahal untuk brute-force.
- Salt acak membuat hash password yang sama berbeda setiap kali dibuat.
- Verifikasi dilakukan dengan mem-parse encoded hash dan membandingkan hasil turunan password.

### Saat SHA-256

- SHA-256 menghasilkan sidik jari 256-bit (64 karakter hex).
- Teks `abc` dan file `contoh.txt` berisi `abc` menghasilkan hash yang sama karena isi byte-nya sama.
- Hash file dihitung dengan streaming per 64 KiB, jadi file besar tidak perlu dimuat seluruhnya ke RAM.
- SHA-256 cepat dan deterministik, sehingga **tidak cocok** untuk menyimpan password.

### Saat HMAC-SHA-256

- HMAC membutuhkan secret key, sehingga bisa membuktikan keaslian pesan sekaligus integritasnya.
- Mengubah pesan, secret key, atau nilai HMAC satu karakter saja membuat verifikasi gagal.
- HMAC bukan enkripsi: pesan asli tetap terlihat.
- Verifikasi di aplikasi memakai perbandingan constant-time (`Mac::verify_slice`).
- Verifikasi yang formatnya valid selalu dicatat, baik hasilnya `HMAC VALID` maupun `HMAC TIDAK VALID`; input kosong atau HMAC yang bukan 64 karakter hex tidak dicatat.

### Saat Vigenère Cipher dan Kriptanalisis

- Setiap huruf digeser sesuai huruf kunci yang berulang.
- Spasi, angka, dan tanda baca tidak diubah; huruf besar/kecil dipertahankan.
- Kunci hanya boleh berisi huruf.
- Submenu Vigenère punya opsi **3. Kriptanalisis ciphertext** yang memulihkan kunci dan plaintext tanpa mengetahui kunci terlebih dahulu.
- Algoritmanya memakai **Kasiski examination** (trigram berulang dan jarak kemunculannya), **Index of Coincidence** (kerataan frekuensi tiap kolom), dan **frequency analysis chi-square** dengan model bahasa Indonesia dan Inggris. Skor diberi penalti panjang kunci (BIC) agar tidak memilih kunci terlalu panjang.
- Minimal 50 huruf alfabet; ciphertext demo 373 huruf dipilih agar hasilnya andal. Kriptanalisis bersifat statistik dan tidak dijamin berhasil untuk teks sangat pendek, teks acak, atau kunci sangat panjang.
- Kriptanalisis yang berhasil dicatat sebagai `Alat kriptografi: Vigenere Cipher (kriptanalisis)` tanpa menyimpan ciphertext, kunci, atau plaintext.
- Vigenère adalah cipher klasik yang **tidak aman** untuk data modern; di aplikasi ini hanya untuk edukasi.

### Saat Activity History dan multi-user

- Log hanya berisi metadata: jenis aktivitas dan waktu (UTC).
- Tidak ada password, secret key, pesan, plaintext, ciphertext, kunci, atau output kriptografi yang dicatat.
- Verifikasi Argon2id (`COCOK`/`TIDAK COCOK`) dan verifikasi HMAC (`VALID`/`TIDAK VALID`) sama-sama menghasilkan log selama format input valid.
- Setiap pengguna hanya melihat riwayatnya sendiri karena setiap query filter memakai `user_id` milik sesi yang sedang login.
- Database SQLite **tidak dienkripsi**; pihak dengan akses file bisa membaca atau memodifikasi database.

### Saat Benchmark

- `--benchmark` berjalan non-interaktif dan tidak membuka database sama sekali.
- Benchmark mengukur 8 operasi: Argon2id hash/verifikasi, SHA-256 teks 1 MiB, SHA-256 file streaming 8 MiB, HMAC generate/verifikasi 512 KiB, dan Vigenère enkripsi/dekripsi sekitar 256 KiB.
- Angka yang ditampilkan adalah rata-rata, median, dan throughput (total byte / total waktu); hasil bergantung pada perangkat keras dan profil build, sehingga gunakan build release.
- Argon2id jauh lebih lambat (puluhan milidetik) dibanding SHA-256/HMAC/Vigenère karena sengaja dibuat memory-hard untuk password hashing.

---

## 4. Lembar Jawaban Cepat

| Item | Nilai yang Benar |
|---|---|
| Akun pertama | `budi_01` / `Rahasia123` |
| Akun kedua | `siti_02` / `SandiSiti789` |
| Password untuk alat Argon2id | `ContohHash123` (hash-nya acak, harus disalin dari layar) |
| SHA-256(`abc`) | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| SHA-256 file `contoh.txt` berisi `abc` | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| HMAC-SHA-256(`what do ya want for nothing?`, `Jefe`) | `5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843` |
| Vigenère(`Attack at dawn!`, `LEMON`) | `Lxfopv ef rnhr!` |
| Vigenère dekripsi(`Lxfopv ef rnhr!`, `LEMON`) | `Attack at dawn!` |
| Kriptanalisis ciphertext demo (373 huruf) | Kunci `KRIPTOGRAFI`, panjang kunci 11, model bahasa `Inggris`, plaintext diawali `The quick brown fox jumps over the lazy dog...` |
| Aktivitas `budi_01` pada jalur utama (tanpa uji HMAC tidak valid) | 11 aktivitas: registrasi, login, Argon2id hash, Argon2id verifikasi, SHA-256 teks, SHA-256 file, HMAC generate, HMAC verifikasi, Vigenère enkripsi, Vigenère dekripsi, Vigenère kriptanalisis |
| Aktivitas `siti_02` saat pertama kali login | 2 aktivitas: registrasi dan login |

> Jika langkah opsional HMAC tidak valid dijalankan, jumlah aktivitas `budi_01` menjadi 12 karena verifikasi yang diproses juga dicatat sebagai `Alat kriptografi: HMAC-SHA-256 (verifikasi)` (total 2 log verifikasi HMAC: satu valid, satu tidak valid).

---

## 5. Pertanyaan yang Sering Muncul Saat Presentasi

> Bank pertanyaan dosen yang lebih lengkap (mencakup arsitektur, kriptografi, kriptanalisis, benchmark, pengujian, keamanan, dan operasional) tersedia di [Pertanyaan Dosen dan Jawaban](PERTANYAAN_DOSEN.md).

**Kenapa hash Argon2id berbeda setiap kali password yang sama di-hash?**
Karena setiap hash memakai salt acak baru. Salt ikut disimpan di dalam encoded hash, sehingga verifikasi tetap bisa dilakukan.

**Apakah password asli tersimpan di database?**
Tidak. Tabel `users` hanya menyimpan encoded hash Argon2id. Password asli hanya ada di memori saat diproses.

**Apa bedanya SHA-256 dan HMAC-SHA-256?**
SHA-256 tidak memakai kunci dan hanya menghasilkan sidik jari data. HMAC-SHA-256 memakai secret key untuk membuktikan keaslian sekaligus integritas pesan.

**Apa bedanya HMAC dan enkripsi?**
HMAC tidak menyembunyikan pesan; pesan tetap bisa dibaca. HMAC hanya mendeteksi perubahan dan membuktikan kepemilikan secret key.

**Kenapa SHA-256 tidak dipakai untuk password?**
Karena SHA-256 terlalu cepat dan tidak memakai salt secara bawaan, sehingga rentan terhadap brute-force dan rainbow table. Password membutuhkan fungsi lambat seperti Argon2id.

**Apakah Vigenère Cipher aman?**
Tidak. Vigenère adalah cipher klasik yang bisa dipecahkan dengan analisis frekuensi atau metode Kasiski. Di project ini hanya untuk edukasi, dan justru tersedia fitur kriptanalisis otomatis untuk membuktikannya.

**Bagaimana kriptanalisis Vigenère bekerja?**
Aplikasi mencari petunjuk panjang kunci dengan Kasiski examination dan Index of Coincidence, mencoba kandidat panjang kunci hingga 20, lalu memulihkan pergeseran tiap kolom dengan chi-square terhadap model frekuensi bahasa Indonesia dan Inggris. Skor diberi penalti panjang kunci agar tidak overfitting. Karena bersifat statistik, minimal 50 huruf dan hasil terbaik untuk 200+ huruf.

**Apakah verifikasi HMAC yang tidak valid tetap dicatat?**
Ya. Selama format input valid (pesan dan secret key tidak kosong, nilai HMAC 64 karakter hex), hasil `HMAC VALID` maupun `HMAC TIDAK VALID` sama-sama dicatat ke Activity History. Yang dicatat hanya label aktivitas dan waktu, bukan pesan, secret key, atau nilai HMAC-nya. Input yang formatnya tidak valid tidak dicatat.

**Mengapa Argon2id jauh lebih lambat dari SHA-256 di benchmark?**
Karena Argon2id sengaja dirancang memory-hard dan berulang (19 MiB, 2 iterasi) agar mahal untuk brute-force password. SHA-256, HMAC, dan Vigenère dirancang cepat. Karena itu benchmark menampilkan rata-rata, median, dan throughput per operasi.

**Apakah benchmark mengubah database?**
Tidak. `safelogin --benchmark` tidak membuka database sama sekali; file sementara untuk benchmark SHA-256 file dibuat di folder temp sistem lalu dihapus.

**Apakah database terenkripsi?**
Tidak. SQLite menyimpan data tanpa enkripsi. Yang dilindungi adalah password asli melalui hashing Argon2id. Siapa pun yang memiliki akses file database dapat membaca username, hash password, dan riwayat, bahkan memodifikasi database.

**Bagaimana aplikasi memastikan pengguna tidak melihat data pengguna lain?**
Sesi menyimpan `id` pengguna yang login. Profil dan riwayat selalu diambil berdasarkan `id` tersebut, dan query riwayat memakai filter `WHERE user_id = ?`.

**Di mana lokasi database?**
Default `safelogin.db` di folder aktif saat aplikasi dijalankan. Bisa diubah lewat environment variable `SAFELOGIN_DB_PATH`.

**Kenapa aplikasi butuh internet saat build pertama?**
Untuk mengunduh crate Rust dari crates.io. Setelah selesai dibangun, aplikasi berjalan sepenuhnya offline.

---

## 6. Jika Presentasi Terkendala

| Masalah | Tindakan cepat |
|---|---|
| Database sudah berisi data lama | Tutup aplikasi, hapus database demo (atau ganti `SAFELOGIN_DB_PATH`), jalankan lagi. |
| File `contoh.txt` lupa dibuat | Buat file berisi `abc` tanpa newline, lalu ulangi langkah SHA-256 file. |
| Hash Argon2id salah salin | Ulangi **Hash password** dan salin ulang seluruh hash dari `$argon2id$...` sampai akhir. |
| Lupa menyalin ciphertext kriptanalisis | Buka bagian 1.d atau file `ciphertext.txt` cadangan, lalu tempel ulang. |
| `Kriptanalisis gagal: Ciphertext terlalu pendek...` | Ciphertext yang ditempel terpotong atau kurang dari 50 huruf; tempel ulang ciphertext lengkap 373 huruf. |
| Salah ketik password saat registrasi | Ulangi registrasi dengan username lain, atau hapus database demo dan mulai dari awal. |
| Warna/karakter kotak berantakan | Gunakan Windows Terminal, atau jalankan dengan `NO_COLOR=1` untuk tampilan polos. |
| Aplikasi tertutup tanpa logout | Jalankan lagi dan login; aktivitas yang belum tercatat tidak muncul di riwayat. |

---

## Penutup

Dokumen terkait:

- [Cara Menjalankan SafeLogin Kampus](CARA_MENJALANKAN.md)
- [Panduan Penggunaan](PANDUAN_PENGGUNAAN.md)
- [Skrip Video Demo](SKRIP_VIDEO_DEMO.md)
- [Pertanyaan Dosen dan Jawaban](PERTANYAAN_DOSEN.md)
- [Bukti Pengujian](BUKTI_PENGUJIAN.md)
- [README utama](../README.md)
