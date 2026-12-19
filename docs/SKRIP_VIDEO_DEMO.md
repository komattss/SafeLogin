# Skrip Video Demo SafeLogin Kampus (3–5 Menit)

Dokumen ini berisi naskah, urutan layar, dan narasi untuk merekam video demonstrasi **SafeLogin Kampus 1.0.0**. Durasi target: **4–5 menit** (bisa dipadatkan menjadi 3 menit dengan melewati bagian bertanda *opsional*).

> Kembali ke [README utama](../README.md) · Lihat [Skenario Demo Presentasi](DEMO_PRESENTASI.md) · [Panduan Penggunaan](PANDUAN_PENGGUNAAN.md)

---

## 1. Persiapan Rekaman

1. Build release dan siapkan database demo terpisah agar `safelogin.db` milikmu tidak tersentuh:

   ```powershell
   cd C:\SPACE\SafeLogin
   cargo build --release
   $env:SAFELOGIN_DB_PATH = "C:\SPACE\SafeLogin\demo_video.db"
   Remove-Item -Force -ErrorAction SilentlyContinue .\demo_video.db
   ```

2. Buat `contoh.txt` berisi `abc` tanpa newline:

   ```powershell
   Set-Content -Path .\contoh.txt -Value 'abc' -NoNewline -Encoding ascii
   ```

3. Siapkan ciphertext untuk kriptanalisis di file `ciphertext.txt` (salin dari [Demo Presentasi bagian 1.d](DEMO_PRESENTASI.md#d-siapkan-ciphertext-untuk-kriptanalisis-vigen%C3%A8re)), lalu buka file tersebut di Notepad agar mudah di-copy.

4. Siapkan terminal berukuran besar (font minimal 14–16 pt), gunakan **Windows Terminal** atau PowerShell 7, dan tutup notifikasi lain.

5. Rekam dengan **OBS Studio** (gratis) atau **Xbox Game Bar** (`Win+G`). Pastikan resolusi minimal 720p dan suara narasi jelas.

> **Privasi:** Jangan menampilkan nama/NIM asli di layar jika tidak diminta. Gunakan username demo `budi_01` dan `siti_02`. Password yang diketik tidak terlihat di terminal interaktif, tetapi tetap pastikan tidak ada data pribadi lain di layar.

---

## 2. Alur dan Timeline

| Waktu | Adegan | Layar / Aksi | Narasi |
|---|---|---|---|
| 0:00–0:20 | **Pembuka** | Tampilkan judul video (bisa slide sederhana): "SafeLogin Kampus 1.0.0 — Autentikasi Multi-User & Alat Kriptografi Offline". Lalu tampilkan terminal di folder project. | "Halo, ini demonstrasi SafeLogin Kampus versi 1.0.0. Aplikasi CLI berbahasa Indonesia ini dibuat dengan Rust, berjalan offline, dan menyimpan akun di SQLite lokal. Di dalamnya ada autentikasi multi-user, empat alat kriptografi, kriptanalisis Vigenère, dan benchmark kinerja." |
| 0:20–0:50 | **Registrasi dan login** | Jalankan `.\target\release\safelogin.exe`. Pilih `1`, isi username `budi_01`, password `Rahasia123`, konfirmasi `Rahasia123`. Lalu pilih `2`, login dengan kredensial yang sama. | "Pertama, kita registrasi akun. Password tidak disimpan sebagai teks biasa, melainkan di-hash dengan Argon2id dan salt acak. Setelah berhasil, kita login dan masuk ke Menu Pengguna." |
| 0:50–1:25 | **Argon2id** | Pilih `2` (Cryptography Tools), lalu `1` (Argon2id), lalu `1` (Hash password), masukkan `ContohHash123`. Tunjukkan hash `$argon2id$...` dan jelaskan bahwa hash berbeda setiap kali. *Opsional:* tekan Enter, pilih `2` untuk verifikasi, tempel hash, masukkan password yang sama, tunjukkan `COCOK`. | "Argon2id adalah fungsi satu arah yang lambat dan membutuhkan memori, sehingga cocok untuk password. Perhatikan format encoded hash dan salt acaknya. Verifikasi dengan password yang sama menghasilkan COCOK." |
| 1:25–1:55 | **SHA-256** | Kembali ke menu SHA-256 dengan `3`, lalu pilih `2` (SHA-256), `1` (Hash teks), masukkan `abc`; tunjukkan `ba7816bf...f20015ad`. Tekan Enter, pilih `2` (Hash file), masukkan `contoh.txt`; tunjukkan hash yang sama. Kembali dengan `3`. | "SHA-256 menghasilkan sidik jari 256-bit yang deterministik. Teks abc dan file contoh.txt yang berisi abc menghasilkan hash yang sama. Hash file dibaca streaming per 64 KiB, sehingga aman untuk file besar. SHA-256 cepat, jadi bukan pengganti Argon2id untuk password." |
| 1:55–2:30 | **HMAC-SHA-256** | Pilih `3` (HMAC-SHA-256), `1` (Generate), pesan `what do ya want for nothing?`, secret key `Jefe`; tunjukkan nilai `5bdcc146...ec3843`. Tekan Enter, pilih `2` (Verifikasi), masukkan input yang sama dan nilai HMAC tadi; tunjukkan `HMAC VALID`. Tekan Enter, ulangi verifikasi dengan satu karakter HMAC diubah menjadi `0`; tunjukkan `HMAC TIDAK VALID`. Kembali dengan `3`. | "HMAC membuktikan keaslian dan integritas pesan dengan secret key. Nilai yang benar menghasilkan HMAC VALID. Jika satu karakter saja diubah, hasilnya HMAC TIDAK VALID. Keduanya akan tercatat di riwayat aktivitas, tanpa menyimpan pesan atau secret key-nya." |
| 2:30–3:35 | **Vigenère: enkripsi, dekripsi, kriptanalisis** | Pilih `4` (Vigenere Cipher). Pilih `1`, plaintext `Attack at dawn!`, kunci `LEMON`; tunjukkan `Lxfopv ef rnhr!`. Tekan Enter, pilih `2`, ciphertext `Lxfopv ef rnhr!`, kunci `LEMON`; tunjukkan `Attack at dawn!`. Tekan Enter, pilih `3` (Kriptanalisis ciphertext), tempel ciphertext 373 huruf dari `ciphertext.txt`; tunjukkan `Jumlah huruf: 373`, `Panjang kunci: 11`, `Kunci terdeteksi: KRIPTOGRAFI`, `Model bahasa: Inggris`, dan plaintext Inggris utuh. | "Vigenère menggeser tiap huruf sesuai kunci berulang; spasi dan tanda baca tidak berubah. Yang menarik, tersedia kriptanalisis otomatis. Tanpa memberi kunci, aplikasi memakai Kasiski examination, Index of Coincidence, dan chi-square dengan model bahasa Indonesia dan Inggris. Dari ciphertext 373 huruf, kunci KRIPTOGRAFI berhasil dipulihkan dan plaintext terbaca utuh. Ini membuktikan Vigenère tidak aman untuk data modern." |
| 3:35–4:15 | **Activity History dan isolasi multi-user** | Kembali dengan `4`, lalu `5` ke Menu Pengguna. Pilih `3` (Activity History); sorot daftar 12 aktivitas (termasuk dua log verifikasi HMAC dan log kriptanalisis). Tekan Enter, pilih `4` (Logout). Registrasi `siti_02` / `SandiSiti789`, login, lalu pilih `3`; tunjukkan hanya 2 aktivitas. Logout dengan `4`, lalu pilih `4` (Keluar) di Menu Utama. | "Activity History hanya menampilkan metadata aktivitas milik pengguna yang login. Verifikasi HMAC yang valid maupun tidak valid sama-sama tercatat. Lalu kita buat akun kedua, siti_02. Riwayatnya hanya berisi registrasi dan login, tidak ada aktivitas budi_01. Inilah isolasi data per pengguna. Database SQLite-nya sendiri tidak dienkripsi, sehingga ini penting untuk diketahui." |
| 4:15–4:45 | **Benchmark** | Di terminal, jalankan `.\target\release\safelogin.exe --benchmark`. Tunjukkan tabel 8 operasi: Argon2id, SHA-256 teks, SHA-256 file, HMAC generate/verifikasi, Vigenère enkripsi/dekripsi, lengkap dengan rata-rata, median, throughput. | "Sebagai pendukung analisis kinerja, tersedia mode benchmark non-interaktif. Benchmark ini tidak membuka database. Terlihat Argon2id memakan waktu puluhan milidetik karena sengaja lambat, sedangkan SHA-256, HMAC, dan Vigenère jauh lebih cepat. Hasil lengkap dan log pengujian ada di folder docs." |
| 4:45–5:00 | **Penutup** | Tampilkan ringkasan fitur di layar atau slide: "39 automated test lulus • build release • benchmark • kriptanalisis Vigenère". | "Semua fitur telah diuji dengan 39 automated test yang lulus, build release, benchmark, dan smoke test. Terima kasih." |

> Kalau ingin versi **3 menit**, lewati bagian verifikasi Argon2id opsional, persingkat penjelasan SHA-256/file, dan tampilkan benchmark hanya 5–7 detik terakhir.

---

## 3. Catatan Teknis untuk Perekam

- Input password, secret key, dan kunci Vigenère **tidak terlihat** saat diketik di terminal interaktif. Itu perilaku normal; jelaskan sekilas bila perlu.
- Setiap selesai satu aksi, aplikasi menampilkan `Tekan Enter untuk melanjutkan...`; tekan **Enter** sebelum memilih menu berikutnya.
- Jika kriptanalisis gagal karena ciphertext terpotong, salin ulang ciphertext lengkap 373 huruf dari `ciphertext.txt`.
- Saat demo memakai `SAFELOGIN_DB_PATH=...demo_video.db`, jangan lupa menghapus variabel setelah selesai (`Remove-Item Env:\SAFELOGIN_DB_PATH`) dan hapus `demo_video.db` bila ingin mengulang dari awal.
- Rekaman tidak perlu menampilkan seluruh layar output yang panjang; fokus pada baris kunci (hash, HMAC, kunci terdeteksi, tabel benchmark).
- Jika ingin menampilkan bukti pengujian, buka `docs/BUKTI_PENGUJIAN.md` atau `docs/bukti/benchmark_release.txt` beberapa detik di akhir video.

---

## 4. Daftar Nilai yang Benar (untuk verifikasi saat editing)

| Item | Nilai |
|---|---|
| Akun demo | `budi_01` / `Rahasia123`; `siti_02` / `SandiSiti789` |
| SHA-256(`abc`) | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
| HMAC(`what do ya want for nothing?`, `Jefe`) | `5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843` |
| Vigenère(`Attack at dawn!`, `LEMON`) | `Lxfopv ef rnhr!` |
| Kriptanalisis ciphertext 373 huruf | Kunci `KRIPTOGRAFI`, panjang 11, model `Inggris`, plaintext diawali `The quick brown fox jumps over the lazy dog...` |
| Jumlah aktivitas `budi_01` dengan 1 uji HMAC tidak valid | 12 aktivitas |
| Jumlah aktivitas `siti_02` | 2 aktivitas (registrasi, login) |

---

## 5. Setelah Video Selesai

- Simpan video sebagai `video_demo_safelogin.mp4` (atau unggah ke YouTube/Google Drive dan catat tautannya).
- Lampirkan tautan/file video dan tangkapan layar pendukung di laporan sesuai format naskah.
- Perbarui [Checklist Lampiran](CHECKLIST_LAMPIRAN.md) dan isi bagian data pribadi.
