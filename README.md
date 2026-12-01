# YTDLP Downloader

GUI ringan berbasis **Tauri** untuk **yt-dlp**. Bisa download video **membership** (lewat cookies), **bulk** (banyak URL, playlist, channel), memilih format dan kualitas, serta merekam **live/stream** (Kick, Twitch, dll.).

Jalan di **Windows, macOS, dan Linux**.

## Fitur

- Download video tunggal atau bulk (tempel banyak URL atau muat dari file `.txt`)
- Cookies untuk konten membership: file `cookies.txt`, tempel isi cookies, atau ambil langsung dari browser
- Pilihan format: preset (terbaik, MP4 maks 1080/720/480/360p, audio MP3/M4A/Opus) atau kode format custom, plus tombol **Lihat format (-F)**
- Mode Situs / Live: tunggu live mulai, rekam dari awal, simpan sebagai MPEG-TS, impersonate browser (untuk situs berlindung Cloudflare seperti Kick), Referer dan User-Agent
- Subtitle, thumbnail, metadata, `archive.txt` (lewati yang sudah diunduh), jeda antar video, argumen yt-dlp tambahan
- Tombol Stop yang ikut mematikan ffmpeg, progress bar, dan log dengan saran otomatis untuk error umum
- Tema gelap/terang mengikuti sistem

## Cara mendapatkan aplikasinya

Aplikasi dibuild otomatis oleh GitHub Actions untuk tiga OS sekaligus.

1. Buka repo ini di GitHub, lalu tab **Actions**.
2. Pilih **Build (Windows, macOS, Linux)**, klik **Run workflow**, dan tunggu sekitar 10-20 menit.
3. Buka tab **Releases**. Hasilnya berupa draft, jadi klik release berstatus *Draft* untuk melihat **Assets**.
4. Download file yang sesuai OS Anda:

| OS | File |
|---|---|
| Windows | `.msi` atau `.exe` |
| macOS | `.dmg` (Intel dan Apple Silicon) |
| Linux | `.AppImage` (paling praktis), `.deb`, `.rpm` |

Anda tidak perlu menginstal Python, Node, atau Rust untuk memakai hasilnya.

### Menjalankan di Linux (AppImage)

```bash
chmod +x YTDLP.Downloader_*.AppImage
./YTDLP.Downloader_*.AppImage
```

Di Arch Linux, bila AppImage tidak mau jalan: `sudo pacman -S fuse2 webkit2gtk-4.1`.

### Peringatan keamanan

Installer tidak ditandatangani, jadi sistem akan memperingatkan:
- **Windows (SmartScreen)**: klik *More info* lalu *Run anyway*.
- **macOS (Gatekeeper)**: klik kanan aplikasinya lalu *Open*.

## Cara memakai

1. **Siapkan tools.** Lihat tiga chip di kanan atas (yt-dlp, ffmpeg, deno). Bila ada yang merah, klik **Install / Update tools**. Tools diunduh otomatis ke folder data aplikasi dan tidak mengubah sistem Anda. Deno diperlukan untuk YouTube.
2. **Isi cookies** (khusus konten membership atau login) di tab **Cookies (Membership)**.
3. **Download.** Di tab **Download**, tempel URL (satu per baris), pilih format dan folder simpan, lalu klik **Mulai Download**.

Untuk menguji tanpa mengunduh banyak, tempel satu URL lalu klik **Lihat format (-F)**. Bila daftar format muncul, cookies dan koneksi sudah beres.

### Cookies YouTube membership

Cookies yang diekspor dari sesi browser yang masih aktif akan dirotasi YouTube dan cepat kedaluwarsa. Cara yang benar:

1. Buka jendela **Incognito/Private**, lalu login ke akun yang berstatus member.
2. Di tab baru pada jendela itu, buka `https://www.youtube.com/robots.txt`.
3. Ekspor cookies dari tab tersebut dengan ekstensi **Get cookies.txt LOCALLY** (Chrome/Edge) atau **cookies.txt** oleh Lennon Hill (Firefox). Pilih format **Netscape**, bukan JSON.
4. **Langsung tutup** jendela Incognito itu, lalu pilih file hasil ekspor di aplikasi.

Baris pertama file yang benar adalah `# Netscape HTTP Cookie File`.

Alternatif: mode **Ambil langsung dari browser**. Tutup browsernya dulu. Firefox biasanya paling lancar di Linux.

### Kick dan situs berlindung Cloudflare

Aktifkan **Impersonate browser → chrome** di tab **Situs / Live**. Untuk konten subscriber-only, isi juga cookies.

## Mengubah kode dan build sendiri

### Lewat GitHub Actions

Upload kode ke repo, lalu jalankan workflow seperti di atas. Pastikan folder tersembunyi `.github` ikut ter-upload. Kalau build gagal dengan pesan `Resource not accessible by integration`, buka **Settings → Actions → General → Workflow permissions** dan pilih **Read and write permissions**.

### Lokal

Arch Linux:

```bash
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
    appmenu-gtk-module libappindicator-gtk3 librsvg nodejs npm rustup
rustup default stable

npm install
npx tauri icon app-icon.png          # wajib sekali, membuat folder src-tauri/icons
npm run tauri dev                    # mode pengembangan
npm run tauri build -- --no-bundle   # binary saja
./src-tauri/target/release/ytdlp-downloader
```

Windows butuh Rust, Node, dan Microsoft C++ Build Tools. macOS butuh Rust, Node, dan Xcode Command Line Tools. Build penuh dengan installer: `npm run tauri build`.

## Troubleshooting

| Masalah | Solusi |
|---|---|
| Jendela putih/blank di Linux (NVIDIA/Wayland) | Jalankan dengan `WEBKIT_DISABLE_DMABUF_RENDERER=1` di depan perintah |
| `Cookies are no longer valid` | Cookies dirotasi YouTube. Ekspor ulang dengan cara Incognito di atas |
| `does not look like a Netscape format cookies file` | Format ekspor salah (JSON/ekstensi lain). Pakai ekstensi yang disebut di atas |
| `Join this channel to get access to members-only content` | Cookies bukan dari akun yang berstatus member di channel tersebut |
| Error 403 | Aktifkan Impersonate browser dan/atau isi cookies |
| ffmpeg gagal terpasang | Pasang manual: `sudo pacman -S ffmpeg` / `brew install ffmpeg` / `winget install ffmpeg` |
| macOS Apple Silicon: ffmpeg tidak jalan | Auto-install memakai build x86_64 yang butuh Rosetta. Lebih baik `brew install ffmpeg` |
| Video tunggal gagal menyimpan ke `/` | Sudah diperbaiki di versi ini (template folder playlist) |

## Struktur project

```
src/                       Frontend (HTML/CSS/JS, tanpa bundler)
src-tauri/src/lib.rs       Backend Rust: jalankan yt-dlp, stream log, stop, install tools
src-tauri/tauri.conf.json  Konfigurasi aplikasi
src-tauri/capabilities/    Izin Tauri
.github/workflows/         Build otomatis 3 OS
app-icon.png               Sumber ikon (diproses oleh `tauri icon`)
```

## Catatan

- Pengaturan tersimpan otomatis. Isi cookies yang ditempel tidak disimpan, dan file sementara dihapus setelah proses selesai.
- Cookies setara dengan akses akun Anda. Jangan dibagikan ke siapa pun.
- Gunakan hanya untuk konten yang akun Anda berhak akses dan untuk keperluan pribadi. Konten yang diproteksi DRM tidak bisa diunduh oleh yt-dlp.
