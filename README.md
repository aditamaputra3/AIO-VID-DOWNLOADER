# AIO Vid Downloader

Aplikasi desktop untuk mengunduh video memakai **yt-dlp** sebagai mesinnya, tanpa perlu mengetik perintah di terminal. Bisa mengunduh video khusus member, banyak video sekaligus, dan merekam siaran langsung (YouTube, Kick, Twitch, dan situs lain).

Berjalan di Windows, macOS, dan Linux.

## Fitur

- Mengunduh satu video, atau banyak sekaligus dari playlist, channel, daftar URL, maupun file `.txt`
- Video khusus member lewat cookies: dari file `cookies.txt`, ditempel langsung, atau diambil dari browser
- Pilihan kualitas: terbaik, maksimal 1080p / 720p / 480p / 360p, atau hanya audio (MP3, M4A, Opus). Kode format juga bisa diisi sendiri
- Merekam siaran langsung, termasuk menunggu siaran dimulai
- Subtitle, thumbnail, metadata, dan daftar `archive.txt` supaya video yang sudah diunduh tidak diunduh lagi
- Tombol Stop, bilah kemajuan, dan log. Kalau terjadi kesalahan yang umum, log langsung memberi saran
- Tampilan gelap atau terang mengikuti pengaturan sistem

## Mengunduh aplikasi

Ambil file yang sesuai dengan sistem operasi Anda dari halaman **Releases** di repo ini:

| Sistem operasi | File |
|---|---|
| Windows | `.msi` atau `.exe` |
| macOS | `.dmg` |
| Linux | `.AppImage` (paling mudah), `.deb`, atau `.rpm` |

Anda tidak perlu memasang Python, Node, atau Rust untuk memakainya.

### Menjalankan AppImage di Linux

```bash
chmod +x *.AppImage
./*.AppImage
```

AppImage tidak perlu dipasang. Saat pertama kali dibuka, aplikasi otomatis menambahkan dirinya ke menu aplikasi (tanpa hak root), jadi berikutnya bisa dibuka dari menu seperti aplikasi biasa. Kalau belum muncul, keluar lalu masuk lagi ke sesi desktop Anda.

Beberapa hal yang perlu diketahui:
- Letakkan file AppImage di folder tetap, misalnya `~/Applications/`. Menu mengarah ke lokasi file saat dibuka.
- Kalau file dipindah, buka sekali dari lokasi barunya. Entri menu diperbarui otomatis.
- Untuk menghapus dari menu, hapus `~/.local/share/applications/aio-vid-downloader.desktop`. Entri tidak akan dibuat ulang.

Di Arch Linux, bila AppImage tidak mau berjalan: `sudo pacman -S fuse2 webkit2gtk-4.1`.

### Muncul peringatan saat memasang?

Installer belum ditandatangani, jadi Windows dan macOS akan menampilkan peringatan. Ini normal.

- **Windows:** klik *More info*, lalu *Run anyway*.
- **macOS:** klik kanan aplikasinya, lalu pilih *Open*.

## Cara memakai

1. **Siapkan alat bantu.** Di pojok kanan atas ada tiga label: yt-dlp, ffmpeg, dan deno. Bila ada yang merah, klik tombol **Install / Update tools**. Alat-alat itu diunduh ke folder data aplikasi dan tidak mengubah sistem Anda. Deno dibutuhkan untuk YouTube.
2. **Isi cookies** di tab **Cookies (Membership)** bila videonya khusus member atau perlu login.
3. **Unduh.** Di tab **Download**, tempel URL (satu per baris), pilih kualitas dan folder simpan, lalu klik **Mulai Download**.

Ingin mencoba dulu tanpa mengunduh banyak video? Tempel satu URL lalu klik **Lihat format (-F)**. Kalau daftar format muncul, cookies dan koneksi Anda sudah beres.

### Cara mengekspor cookies YouTube

Cookies yang diekspor dari browser yang masih terbuka akan diganti oleh YouTube, sehingga cepat tidak berlaku lagi. Agar awet:

1. Buka jendela **Incognito** (atau Private), lalu masuk ke akun yang berstatus member.
2. Di tab baru pada jendela itu, buka `https://www.youtube.com/robots.txt`.
3. Ekspor cookies dari tab tersebut dengan ekstensi **Get cookies.txt LOCALLY** (Chrome/Edge) atau **cookies.txt** buatan Lennon Hill (Firefox). Pilih format **Netscape**, bukan JSON.
4. **Langsung tutup** jendela Incognito itu, lalu pilih file hasil ekspor di aplikasi.

File yang benar diawali dengan baris `# Netscape HTTP Cookie File`.

Cara lain: pilih **Ambil langsung dari browser**. Tutup dulu browsernya sebelum mengunduh. Di Linux, Firefox biasanya paling lancar.

### Mengunduh dari Kick

Buka tab **Situs / Live**, lalu atur **Impersonate browser** ke `chrome`. Untuk konten khusus pelanggan, isi juga cookies.

## Membuat aplikasi dari kode sumber

Contoh untuk Arch Linux:

```bash
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
    appmenu-gtk-module libappindicator-gtk3 librsvg nodejs npm rustup
rustup default stable

npm install
npx tauri icon app-icon.png          # cukup sekali, untuk membuat folder icons
npm run tauri dev                    # mode percobaan
npm run tauri build -- --no-bundle   # hasilnya satu file program
./src-tauri/target/release/aio-vid-downloader
```

Di Windows, siapkan Rust, Node, dan Microsoft C++ Build Tools. Di macOS, siapkan Rust, Node, dan Xcode Command Line Tools. Untuk membuat installer, jalankan `npm run tauri build`.

## Masalah yang sering terjadi

| Masalah | Penyelesaian |
|---|---|
| Jendela putih atau kosong di Linux (NVIDIA atau Wayland) | Jalankan dengan `WEBKIT_DISABLE_DMABUF_RENDERER=1` di depan perintah |
| `No module named 'encodings'` saat memakai AppImage | Terjadi di versi lama. Unduh AppImage terbaru, atau klik **Install / Update tools** |
| `Cookies are no longer valid` | Cookies sudah diganti oleh YouTube. Ekspor ulang dengan cara Incognito di atas |
| `does not look like a Netscape format cookies file` | Format ekspor salah (JSON atau ekstensi lain). Pakai ekstensi yang disebut di atas |
| `Join this channel to get access to members-only content` | Cookies bukan dari akun yang menjadi member di channel itu |
| Error 403 | Aktifkan Impersonate browser, dan/atau isi cookies |
| ffmpeg gagal terpasang | Pasang sendiri: `sudo pacman -S ffmpeg`, `brew install ffmpeg`, atau `winget install ffmpeg` |
| ffmpeg tidak berjalan di Mac Apple Silicon | Versi otomatisnya membutuhkan Rosetta. Lebih baik pakai `brew install ffmpeg` |

## Catatan

- Proyek ini tidak berafiliasi dengan yt-dlp, Google/YouTube, Kick, atau situs lain yang disebut di sini.
- Pengaturan tersimpan otomatis. Isi cookies yang Anda tempel tidak disimpan, dan file sementaranya dihapus setelah selesai.
- Cookies setara dengan akses ke akun Anda. Jangan dibagikan kepada siapa pun.
- Gunakan hanya untuk konten yang memang boleh diakses oleh akun Anda, dan untuk keperluan pribadi. Video yang dilindungi DRM (Netflix, Disney+, dan sejenisnya) tidak bisa diunduh.

## Isi proyek

```
src/                       Tampilan (HTML, CSS, JS)
src-tauri/src/lib.rs       Bagian Rust: menjalankan yt-dlp, menampilkan log, tombol Stop, memasang alat bantu
src-tauri/tauri.conf.json  Pengaturan aplikasi
app-icon.png               Sumber ikon
```
