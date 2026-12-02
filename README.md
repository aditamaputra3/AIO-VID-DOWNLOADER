# YTDLP Downloader

Aplikasi desktop untuk download video pakai **yt-dlp**, tanpa perlu ngetik perintah di terminal. Bisa download video **membership**, download **banyak video sekaligus**, dan rekam **live stream** (YouTube, Kick, Twitch, dan lainnya).

Jalan di Windows, macOS, dan Linux.

## Fitur

- Download satu video, atau banyak sekaligus (playlist, channel, daftar URL, atau file `.txt`)
- Video membership lewat cookies: dari file `cookies.txt`, tempel langsung, atau ambil dari browser
- Pilih kualitas: terbaik, maksimal 1080p / 720p / 480p / 360p, atau audio saja (MP3, M4A, Opus). Bisa juga isi kode format sendiri
- Rekam live stream, termasuk menunggu live dimulai
- Subtitle, thumbnail, metadata, dan daftar `archive.txt` supaya video yang sudah pernah diunduh tidak diunduh lagi
- Tombol Stop, progress bar, dan log. Kalau ada error umum, log langsung memberi saran
- Tema gelap atau terang mengikuti sistem

## Download aplikasinya

Aplikasi dibuild otomatis oleh GitHub Actions untuk tiga OS sekaligus.

1. Buka repo ini di GitHub, lalu klik tab **Actions**.
2. Pilih **Build (Windows, macOS, Linux)**, klik **Run workflow**, dan tunggu sekitar 10-20 menit.
3. Buka tab **Releases**, lalu klik release yang berstatus *Draft*.
4. Di bagian **Assets**, download file sesuai OS Anda:

| OS | File |
|---|---|
| Windows | `.msi` atau `.exe` |
| macOS | `.dmg` |
| Linux | `.AppImage` (paling gampang), `.deb`, atau `.rpm` |

Anda tidak perlu install Python, Node, atau Rust untuk memakainya.

### Menjalankan AppImage di Linux

```bash
chmod +x YTDLP.Downloader_*.AppImage
./YTDLP.Downloader_*.AppImage
```

AppImage tidak perlu diinstal, tapi juga tidak otomatis muncul di menu aplikasi. Kalau ingin muncul di menu, buat file `.desktop` di `~/.local/share/applications/`.

Di Arch Linux, kalau AppImage tidak mau jalan: `sudo pacman -S fuse2 webkit2gtk-4.1`.

### Muncul peringatan saat install?

Installer belum ditandatangani, jadi Windows dan macOS akan memberi peringatan. Itu normal.
- **Windows:** klik *More info*, lalu *Run anyway*.
- **macOS:** klik kanan aplikasinya, lalu pilih *Open*.

## Cara pakai

1. **Siapkan tools.** Di pojok kanan atas ada tiga label: yt-dlp, ffmpeg, dan deno. Kalau ada yang merah, klik **Install / Update tools**. Tools akan diunduh ke folder data aplikasi dan tidak mengubah sistem Anda. Deno dibutuhkan untuk YouTube.
2. **Isi cookies** di tab **Cookies (Membership)**, kalau videonya khusus member atau butuh login.
3. **Download.** Di tab **Download**, tempel URL (satu per baris), pilih kualitas dan folder simpan, lalu klik **Mulai Download**.

Mau coba dulu tanpa download banyak? Tempel satu URL lalu klik **Lihat format (-F)**. Kalau daftar format muncul, berarti cookies dan koneksinya sudah beres.

### Cara ekspor cookies YouTube

Kalau cookies diekspor dari browser yang masih terbuka, YouTube akan mengganti cookies itu dan cepat tidak berlaku lagi. Supaya awet:

1. Buka jendela **Incognito** (atau Private), lalu login ke akun yang jadi member.
2. Di tab baru pada jendela itu, buka `https://www.youtube.com/robots.txt`.
3. Ekspor cookies dari tab tersebut pakai ekstensi **Get cookies.txt LOCALLY** (Chrome/Edge) atau **cookies.txt** buatan Lennon Hill (Firefox). Pilih format **Netscape**, bukan JSON.
4. **Langsung tutup** jendela Incognito-nya, lalu pilih file hasil ekspor di aplikasi.

File yang benar diawali baris `# Netscape HTTP Cookie File`.

Cara lain: pilih **Ambil langsung dari browser**. Tutup dulu browsernya sebelum download. Firefox biasanya paling lancar di Linux.

### Download dari Kick

Buka tab **Situs / Live**, lalu set **Impersonate browser** ke `chrome`. Untuk konten khusus subscriber, isi juga cookies.

## Build sendiri

Kalau Anda mengubah kode, bisa build lewat GitHub Actions seperti di atas. Pastikan folder tersembunyi `.github` ikut ter-upload. Kalau build gagal dengan pesan `Resource not accessible by integration`, buka **Settings → Actions → General → Workflow permissions**, lalu pilih **Read and write permissions**.

Build di komputer sendiri, contoh untuk Arch Linux:

```bash
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
    appmenu-gtk-module libappindicator-gtk3 librsvg nodejs npm rustup
rustup default stable

npm install
npx tauri icon app-icon.png          # cukup sekali, untuk membuat folder icons
npm run tauri dev                    # mode coba
npm run tauri build -- --no-bundle   # hasilnya berupa satu binary
./src-tauri/target/release/ytdlp-downloader
```

Di Windows, siapkan Rust, Node, dan Microsoft C++ Build Tools. Di macOS, siapkan Rust, Node, dan Xcode Command Line Tools. Untuk membuat installer, jalankan `npm run tauri build`.

## Masalah umum

| Masalah | Solusi |
|---|---|
| Jendela putih/kosong di Linux (NVIDIA atau Wayland) | Jalankan dengan `WEBKIT_DISABLE_DMABUF_RENDERER=1` di depan perintah |
| `No module named 'encodings'` saat memakai AppImage | Terjadi di versi lama. Download AppImage terbaru, atau klik **Install / Update tools** |
| `Cookies are no longer valid` | Cookies sudah diganti YouTube. Ekspor ulang dengan cara Incognito di atas |
| `does not look like a Netscape format cookies file` | Format ekspor salah (JSON atau ekstensi lain). Pakai ekstensi yang disebut di atas |
| `Join this channel to get access to members-only content` | Cookies bukan dari akun yang jadi member di channel itu |
| Error 403 | Aktifkan Impersonate browser, dan/atau isi cookies |
| ffmpeg gagal terpasang | Pasang manual: `sudo pacman -S ffmpeg`, `brew install ffmpeg`, atau `winget install ffmpeg` |
| ffmpeg tidak jalan di Mac Apple Silicon | Versi otomatisnya butuh Rosetta. Lebih baik pakai `brew install ffmpeg` |

## Catatan

- Pengaturan tersimpan otomatis. Isi cookies yang Anda tempel tidak disimpan, dan file sementaranya dihapus setelah selesai.
- Cookies sama dengan akses ke akun Anda. Jangan dibagikan ke siapa pun.
- Pakai hanya untuk konten yang memang boleh diakses akun Anda, dan untuk keperluan pribadi. Video yang dilindungi DRM (Netflix, Disney+, dan sejenisnya) tidak bisa diunduh.

## Isi project

```
src/                       Tampilan (HTML, CSS, JS)
src-tauri/src/lib.rs       Bagian Rust: menjalankan yt-dlp, menampilkan log, tombol Stop, install tools
src-tauri/tauri.conf.json  Pengaturan aplikasi
.github/workflows/         Build otomatis untuk 3 OS
app-icon.png               Sumber ikon
```
