# YTDLP Downloader (Tauri)

GUI ringan untuk **yt-dlp**: download video **membership** (lewat cookies), **bulk** (banyak URL / playlist / channel), pilihan format & kualitas, plus mode **live/stream** (Kick, Twitch, dll.). Jalan di **Windows, macOS, Linux**.

Aplikasi mengunduh sendiri `yt-dlp`, `ffmpeg`, dan `deno` (diperlukan YouTube) ke folder data aplikasi saat pertama kali, lewat tombol **Install / Update tools**. Sistem Anda tidak diubah.

## Build di Arch Linux (lokal)

```bash
# 1. dependensi sistem
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
    appmenu-gtk-module libappindicator-gtk3 librsvg nodejs npm rustup
rustup default stable

# 2. di dalam folder project
npm install
npx tauri icon app-icon.png        # membuat folder src-tauri/icons (wajib sekali)

# 3a. coba langsung
npm run tauri dev

# 3b. atau build binary saja (tanpa installer)
npm run tauri build -- --no-bundle
./src-tauri/target/release/ytdlp-downloader
```

Build penuh dengan installer/AppImage: `npm run tauri build`.

## Build untuk 3 OS sekaligus (GitHub Actions)

1. Upload folder ini ke repo GitHub (private juga boleh).
2. Buka tab **Actions → Build (Windows, macOS, Linux) → Run workflow**.
3. Setelah selesai, installer muncul sebagai **draft release** di tab Releases:
   - Windows: `.msi` / `.exe`
   - macOS: `.dmg` (universal: Intel + Apple Silicon)
   - Linux: `.AppImage`, `.deb`, `.rpm`

Build Windows harus di Windows, macOS di macOS — itulah gunanya GitHub Actions.

## Catatan

- **Peringatan keamanan OS**: installer tidak ditandatangani, jadi Windows SmartScreen / macOS Gatekeeper akan memperingatkan. Windows: *More info → Run anyway*. macOS: klik kanan → *Open*.
- **ffmpeg di macOS**: auto-install memakai build statis x86_64 (di Apple Silicon butuh Rosetta). Alternatif lebih baik: `brew install ffmpeg` (aplikasi otomatis mencari di `/opt/homebrew/bin`).
- **ffmpeg di Linux**: bila auto-install gagal, pasang lewat package manager (`sudo pacman -S ffmpeg`).
- **YouTube** membutuhkan runtime JavaScript (deno). Sudah ikut diunduh oleh tombol Install tools.
- **Kick / situs berlindung Cloudflare**: aktifkan *Impersonate browser → chrome* di tab Situs / Live.
- Pengaturan tersimpan otomatis. Isi cookies yang ditempel tidak disimpan, dan file sementara dihapus setelah proses selesai.
- Hanya untuk konten yang akun Anda berhak akses dan untuk keperluan pribadi. Konten ber-DRM tidak bisa diunduh yt-dlp.

## Struktur

```
src/                 Frontend (HTML/CSS/JS, tanpa bundler)
src-tauri/src/lib.rs Backend Rust: jalankan yt-dlp, stream log, stop, install tools
src-tauri/tauri.conf.json, capabilities/
.github/workflows/build.yml
app-icon.png         Sumber ikon (diproses `tauri icon`)
```
