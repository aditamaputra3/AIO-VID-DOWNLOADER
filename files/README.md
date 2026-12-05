# AIO Vid Downloader

A desktop app for downloading videos with [yt-dlp](https://github.com/yt-dlp/yt-dlp). No terminal needed. It handles members-only videos, bulk downloads, and live streams from YouTube, Kick, Twitch, and plenty of other sites.

Runs on Windows, macOS, and Linux.

Not affiliated with yt-dlp, YouTube, Kick, or any other site mentioned here.

## Features

- Download a single video, or a whole batch from playlists, channels, pasted URLs, or a `.txt` file
- Members-only videos via cookies: use a `cookies.txt` file, paste the cookies, or pull them straight from your browser
- Quality presets: best, up to 1080p / 720p / 480p / 360p, or audio only (MP3, M4A, Opus). You can also enter a custom format code
- Record live streams, including waiting for a stream to start
- Subtitles, thumbnails, metadata, and an `archive.txt` so finished videos get skipped next time
- Stop button, progress bar, and a log that suggests fixes for common errors
- Dark and light theme, follows your system

## Download

Grab the file for your OS from the **Releases** page:

| OS | File |
|---|---|
| Windows | `.msi` or `.exe` |
| macOS | `.dmg` |
| Linux | `.AppImage` (easiest), `.deb`, or `.rpm` |

You don't need Python, Node, or Rust to run it.

### Linux (AppImage)

```bash
chmod +x *.AppImage
./*.AppImage
```

The first time you open it, the app adds itself to your application menu (no root needed). If it doesn't show up right away, log out and back in.

- Keep the AppImage somewhere permanent, like `~/Applications/`. The menu entry points to wherever the file was when you opened it.
- If you move the file, open it once from the new location and the entry updates itself.
- To remove it from the menu, delete `~/.local/share/applications/aio-vid-downloader.desktop`. It won't be recreated.

On Arch, if the AppImage won't start: `sudo pacman -S fuse2 webkit2gtk-4.1`.

### Security warning on install

The installers aren't code-signed, so Windows and macOS will warn you. That's expected.

- **Windows:** click *More info*, then *Run anyway*.
- **macOS:** open the app once and dismiss the warning, then go to *System Settings → Privacy & Security*, scroll to the Security section, and click *Open Anyway*. Or run `xattr -cr "/Applications/AIO Vid Downloader.app"` in Terminal and open it normally. (Right-click → Open only works on macOS Sonoma and older.)

## Usage

1. **Set up the tools.** The top right shows three labels: yt-dlp, ffmpeg, and deno. If any are red, click **Install / Update tools**. They're downloaded into the app's own data folder and don't touch your system. YouTube needs deno. (On macOS, ffmpeg comes from Homebrew: `brew install ffmpeg`.)
2. **Add cookies** in the **Cookies (Membership)** tab if the video is members-only or needs a login.
3. **Download.** In the **Download** tab, paste your URLs (one per line), pick a quality and a save folder, then hit **Mulai Download**.

Want to test first? Paste one URL and click **Lihat format (-F)**. If the format list shows up, your cookies and connection are fine.

### Exporting YouTube cookies

If you export cookies from a browser session that's still open, YouTube rotates them and they stop working quickly. To avoid that:

1. Open an **Incognito/Private** window and log in with the account that has the membership.
2. In a new tab in that same window, go to `https://www.youtube.com/robots.txt`.
3. Export cookies from that tab with **Get cookies.txt LOCALLY** (Chrome/Edge) or **cookies.txt** by Lennon Hill (Firefox). Pick the **Netscape** format, not JSON.
4. **Close the Incognito window right away**, then select the exported file in the app.

A valid file starts with `# Netscape HTTP Cookie File`.

Alternatively, choose **Ambil langsung dari browser** to read cookies straight from your browser. Close the browser first. Firefox tends to work best on Linux.

### Kick

Open the **Situs / Live** tab and set **Impersonate browser** to `chrome`. For subscriber-only content, add cookies too.

## Building from source

Example for Arch Linux:

```bash
sudo pacman -S --needed webkit2gtk-4.1 base-devel curl wget file openssl \
    appmenu-gtk-module libappindicator-gtk3 librsvg nodejs npm rustup
rustup default stable

npm install
npx tauri icon app-icon.png          # once, creates the icons folder
npm run tauri dev                    # dev mode
npm run tauri build -- --no-bundle   # single binary
./src-tauri/target/release/aio-vid-downloader
```

On Windows you'll need Rust, Node, and the Microsoft C++ Build Tools. On macOS, Rust, Node, and the Xcode Command Line Tools. For installers, run `npm run tauri build`.

## Troubleshooting

| Problem | Fix |
|---|---|
| Blank white window on Linux (NVIDIA or Wayland) | Launch with `WEBKIT_DISABLE_DMABUF_RENDERER=1` in front of the command |
| `No module named 'encodings'` in the AppImage | Happens on older versions. Get the latest AppImage, or click **Install / Update tools** |
| `Cookies are no longer valid` | YouTube rotated them. Re-export using the Incognito method above |
| `does not look like a Netscape format cookies file` | Wrong export format (JSON or a different extension). Use one of the extensions above |
| `Join this channel to get access to members-only content` | The cookies aren't from an account that's a member of that channel |
| 403 errors | Turn on Impersonate browser and/or add cookies |
| ffmpeg won't install | Install it yourself: `sudo pacman -S ffmpeg`, `brew install ffmpeg`, or `winget install ffmpeg` |
| ffmpeg is missing on macOS | It isn't downloaded automatically on macOS. Run `brew install ffmpeg` (get Homebrew at https://brew.sh), then reopen the app |

## Notes

- Settings are saved automatically. Pasted cookies are never saved, and the temp files are deleted when a job ends.
- Cookies are as good as your account login. Don't share them.
- Only download content your account is allowed to access, for personal use. DRM-protected video (Netflix, Disney+, and the like) can't be downloaded.

## Project layout

```
src/                       UI (HTML, CSS, JS)
src-tauri/src/lib.rs       Rust backend: runs yt-dlp, streams the log, Stop, tool installer
src-tauri/tauri.conf.json  App config
app-icon.png               Icon source
```
