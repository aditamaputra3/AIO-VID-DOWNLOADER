use futures_util::StreamExt;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::sync::Notify;

fn e2s<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

#[derive(Default)]
struct JobState {
    stop: Mutex<Option<Arc<Notify>>>,
}

// ---------------------------------------------------------------------------
// Lokasi tools
// ---------------------------------------------------------------------------

fn tool_name(base: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

/// Folder tempat tools yang diunduh aplikasi disimpan (yt-dlp, ffmpeg, deno).
fn bin_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|d| d.join("bin"))
        .map_err(e2s)
}

#[allow(unused_mut)]
fn extra_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    // Aplikasi GUI di macOS tidak mewarisi PATH shell (Homebrew dll.)
    #[cfg(unix)]
    {
        v.push(PathBuf::from("/opt/homebrew/bin"));
        v.push(PathBuf::from("/usr/local/bin"));
        v.push(PathBuf::from("/usr/bin"));
    }
    v
}

/// Urutan pencarian: folder tools aplikasi -> PATH sistem -> folder umum.
fn all_dirs(app: &AppHandle) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(d) = bin_dir(app) {
        dirs.push(d);
    }
    if let Some(p) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&p));
    }
    dirs.extend(extra_dirs());
    // Buang folder milik AppImage (mis. /tmp/.mount_xxx/usr/bin) agar proses anak
    // tidak memakai program/library bawaan AppImage.
    if let Some(appdir) = std::env::var_os("APPDIR") {
        let appdir = PathBuf::from(appdir);
        if !appdir.as_os_str().is_empty() {
            dirs.retain(|d| !d.starts_with(&appdir));
        }
    }
    dirs
}

fn full_path(app: &AppHandle) -> std::ffi::OsString {
    std::env::join_paths(all_dirs(app)).unwrap_or_default()
}

fn find_tool(app: &AppHandle, base: &str) -> Option<PathBuf> {
    let name = tool_name(base);
    all_dirs(app)
        .into_iter()
        .map(|d| d.join(&name))
        .find(|p| p.is_file())
}

/// Buat Command standar dengan PATH, encoding, dan flag per-OS yang sesuai.
fn std_cmd(app: &AppHandle, bin: &Path, args: &[String]) -> std::process::Command {
    let mut c = std::process::Command::new(bin);
    c.args(args);
    c.env("PATH", full_path(app));
    c.env("PYTHONIOENCODING", "utf-8");
    c.env("PYTHONUTF8", "1");

    // AppImage mengatur LD_LIBRARY_PATH ke library miliknya; ini bisa
    // mengganggu binary yt-dlp/ffmpeg yang dijalankan sebagai proses anak.
    #[cfg(target_os = "linux")]
    {
        let from_appimage = std::env::var_os("APPIMAGE").is_some()
            || std::env::var_os("APPDIR").is_some()
            || std::env::var("PYTHONHOME")
                .map(|v| v.contains("/.mount_"))
                .unwrap_or(false);
        if from_appimage {
            // PYTHONHOME/PYTHONPATH milik AppImage merusak Python sistem
            // (error "No module named 'encodings'") pada yt-dlp dari pacman/pip.
            for k in [
                "LD_LIBRARY_PATH",
                "LD_PRELOAD",
                "PYTHONHOME",
                "PYTHONPATH",
                "PERLLIB",
                "PERL5LIB",
            ] {
                c.env_remove(k);
            }
        }
    }
    // Grup proses sendiri, supaya Stop bisa mematikan yt-dlp + ffmpeg anaknya.
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    // Jangan munculkan jendela konsol di Windows.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

fn set_exec(_p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(_p, std::fs::Permissions::from_mode(0o755));
    }
}

// ---------------------------------------------------------------------------
// Cek tools
// ---------------------------------------------------------------------------

#[derive(Serialize)]
struct Tools {
    ytdlp: Option<String>,
    ytdlp_version: Option<String>,
    ffmpeg: Option<String>,
    deno: Option<String>,
    bin_dir: String,
}

async fn tool_version(app: &AppHandle, bin: &Path) -> Option<String> {
    let cmd = std_cmd(app, bin, &["--version".to_string()]);
    let mut tc = tokio::process::Command::from(cmd);
    let out = tokio::time::timeout(Duration::from_secs(20), tc.output())
        .await
        .ok()?
        .ok()?;
    let v = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if v.is_empty() {
        None
    } else {
        Some(v)
    }
}

#[tauri::command]
async fn check_tools(app: AppHandle) -> Result<Tools, String> {
    let ytdlp = find_tool(&app, "yt-dlp");
    let ytdlp_version = match &ytdlp {
        Some(p) => tool_version(&app, p).await,
        None => None,
    };
    Ok(Tools {
        ytdlp: ytdlp.map(|p| p.to_string_lossy().into_owned()),
        ytdlp_version,
        ffmpeg: find_tool(&app, "ffmpeg").map(|p| p.to_string_lossy().into_owned()),
        deno: find_tool(&app, "deno").map(|p| p.to_string_lossy().into_owned()),
        bin_dir: bin_dir(&app)?.to_string_lossy().into_owned(),
    })
}

// ---------------------------------------------------------------------------
// Menjalankan yt-dlp
// ---------------------------------------------------------------------------

fn spawn_reader<R>(app: AppHandle, r: R) -> tauri::async_runtime::JoinHandle<()>
where
    R: AsyncRead + Unpin + Send + 'static,
{
    tauri::async_runtime::spawn(async move {
        let mut reader = BufReader::new(r);
        let mut buf: Vec<u8> = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let s = String::from_utf8_lossy(&buf);
                    let line = s.trim_end_matches(&['\r', '\n'][..]).to_string();
                    let _ = app.emit("log", line);
                }
            }
        }
    })
}

fn kill_tree(pid: Option<u32>) {
    let pid = match pid {
        Some(p) => p,
        None => return,
    };
    #[cfg(unix)]
    {
        unsafe {
            libc::kill(-(pid as i32), libc::SIGTERM);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .status();
    }
}

async fn run_inner(app: &AppHandle, args: Vec<String>, notify: Arc<Notify>) -> Result<i32, String> {
    let bin = find_tool(app, "yt-dlp").ok_or_else(|| {
        "yt-dlp belum terpasang. Klik tombol 'Install / Update tools'.".to_string()
    })?;

    let cmd = std_cmd(app, &bin, &args);
    let mut tc = tokio::process::Command::from(cmd);
    tc.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child = tc
        .spawn()
        .map_err(|e| format!("Gagal menjalankan yt-dlp: {e}"))?;
    let stdout = child.stdout.take().ok_or_else(|| "stdout tidak tersedia".to_string())?;
    let stderr = child.stderr.take().ok_or_else(|| "stderr tidak tersedia".to_string())?;
    let h1 = spawn_reader(app.clone(), stdout);
    let h2 = spawn_reader(app.clone(), stderr);
    let pid = child.id();

    let status = tokio::select! {
        s = child.wait() => s.map_err(e2s)?,
        _ = notify.notified() => {
            kill_tree(pid);
            if tokio::time::timeout(Duration::from_secs(3), child.wait()).await.is_err() {
                let _ = child.kill().await;
            }
            child.wait().await.map_err(e2s)?
        }
    };

    let _ = h1.await;
    let _ = h2.await;
    Ok(status.code().unwrap_or(-1))
}

#[tauri::command]
async fn run_ytdlp(
    app: AppHandle,
    state: State<'_, JobState>,
    args: Vec<String>,
) -> Result<i32, String> {
    let notify = Arc::new(Notify::new());
    {
        let mut guard = state.stop.lock().unwrap();
        if guard.is_some() {
            return Err("Masih ada proses yang berjalan.".to_string());
        }
        *guard = Some(notify.clone());
    }
    let result = run_inner(&app, args, notify).await;
    *state.stop.lock().unwrap() = None;
    result
}

#[tauri::command]
fn stop_job(state: State<'_, JobState>) {
    if let Some(n) = state.stop.lock().unwrap().as_ref() {
        n.notify_one();
    }
}

// ---------------------------------------------------------------------------
// Install / update tools (yt-dlp, ffmpeg, deno)
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone)]
struct Progress {
    tool: String,
    pct: f64,
    msg: String,
}

fn emit_progress(app: &AppHandle, tool: &str, pct: f64, msg: &str) {
    let _ = app.emit(
        "install-progress",
        Progress {
            tool: tool.to_string(),
            pct,
            msg: msg.to_string(),
        },
    );
}

async fn download_to(app: &AppHandle, tool: &str, url: &str, dest: &Path) -> Result<(), String> {
    emit_progress(app, tool, 0.0, "Menghubungi server…");
    let client = reqwest::Client::builder()
        .user_agent("aio-vid-downloader")
        .build()
        .map_err(e2s)?;
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Gagal terhubung ke {url}: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Server menolak unduhan ({url}): {e}"))?;
    let total = resp.content_length();
    let mut stream = resp.bytes_stream();
    let mut file = tokio::fs::File::create(dest).await.map_err(e2s)?;
    let mut done: u64 = 0;
    let mut last_pct: i64 = -1;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(e2s)?;
        file.write_all(&chunk).await.map_err(e2s)?;
        done += chunk.len() as u64;
        if let Some(t) = total {
            if t > 0 {
                let pct = (done as f64 / t as f64 * 100.0).floor();
                if pct as i64 != last_pct {
                    last_pct = pct as i64;
                    let mb = done as f64 / 1_048_576.0;
                    emit_progress(app, tool, pct, &format!("Mengunduh {mb:.1} MB"));
                }
            }
        }
    }
    file.flush().await.map_err(e2s)?;
    Ok(())
}

#[derive(Clone, Copy)]
enum Kind {
    Zip,
    TarXz,
}

fn extract_zip(archive: &Path, wanted: &[&str], out_dir: &Path) -> Result<usize, String> {
    let file = std::fs::File::open(archive).map_err(e2s)?;
    let mut zip = zip::ZipArchive::new(file).map_err(e2s)?;
    let mut found = 0usize;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(e2s)?;
        if !entry.is_file() {
            continue;
        }
        let fname = match Path::new(entry.name())
            .file_name()
            .and_then(|s| s.to_str())
        {
            Some(s) => s.to_string(),
            None => continue,
        };
        if wanted.contains(&fname.as_str()) {
            let dest = out_dir.join(&fname);
            let mut out = std::fs::File::create(&dest).map_err(e2s)?;
            std::io::copy(&mut entry, &mut out).map_err(e2s)?;
            set_exec(&dest);
            found += 1;
        }
    }
    Ok(found)
}

#[cfg(target_os = "linux")]
fn extract_tar_xz(archive: &Path, wanted: &[&str], out_dir: &Path) -> Result<usize, String> {
    let file = std::fs::File::open(archive).map_err(e2s)?;
    let dec = xz2::read::XzDecoder::new(file);
    let mut ar = tar::Archive::new(dec);
    let mut found = 0usize;
    for entry in ar.entries().map_err(e2s)? {
        let mut entry = entry.map_err(e2s)?;
        let path = entry.path().map_err(e2s)?.into_owned();
        let fname = match path.file_name().and_then(|s| s.to_str()) {
            Some(s) => s.to_string(),
            None => continue,
        };
        if entry.header().entry_type().is_file() && wanted.contains(&fname.as_str()) {
            let dest = out_dir.join(&fname);
            let mut out = std::fs::File::create(&dest).map_err(e2s)?;
            std::io::copy(&mut entry, &mut out).map_err(e2s)?;
            set_exec(&dest);
            found += 1;
        }
    }
    Ok(found)
}

#[cfg(not(target_os = "linux"))]
fn extract_tar_xz(_archive: &Path, _wanted: &[&str], _out_dir: &Path) -> Result<usize, String> {
    Err("Format tar.xz tidak didukung di OS ini".to_string())
}

fn ytdlp_url() -> Result<String, String> {
    let file = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "yt-dlp.exe",
        ("windows", "aarch64") => "yt-dlp_arm64.exe",
        ("macos", _) => "yt-dlp_macos",
        ("linux", "x86_64") => "yt-dlp_linux",
        ("linux", "aarch64") => "yt-dlp_linux_aarch64",
        (os, arch) => return Err(format!("Platform {os}/{arch} belum didukung untuk auto-install yt-dlp")),
    };
    Ok(format!(
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/{file}"
    ))
}

fn deno_url() -> Result<String, String> {
    let target = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "x86_64-pc-windows-msvc",
        ("linux", "x86_64") => "x86_64-unknown-linux-gnu",
        ("linux", "aarch64") => "aarch64-unknown-linux-gnu",
        ("macos", "x86_64") => "x86_64-apple-darwin",
        ("macos", "aarch64") => "aarch64-apple-darwin",
        (os, arch) => return Err(format!("Platform {os}/{arch} belum didukung untuk auto-install deno")),
    };
    Ok(format!(
        "https://github.com/denoland/deno/releases/latest/download/deno-{target}.zip"
    ))
}

fn ffmpeg_sources() -> Result<Vec<(&'static str, Kind)>, String> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok(vec![(
            "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-win64-gpl.zip",
            Kind::Zip,
        )]),
        ("linux", "x86_64") => Ok(vec![(
            "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-linux64-gpl.tar.xz",
            Kind::TarXz,
        )]),
        ("linux", "aarch64") => Ok(vec![(
            "https://github.com/yt-dlp/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-linuxarm64-gpl.tar.xz",
            Kind::TarXz,
        )]),
        // macOS: tidak ada sumber unduhan statis yang bisa diandalkan. Pakai Homebrew
        // (aplikasi otomatis mencari di /opt/homebrew/bin dan /usr/local/bin).
        ("macos", _) => Err(
            "Di macOS ffmpeg tidak diunduh otomatis. Pasang lewat Homebrew: brew install ffmpeg (https://brew.sh), lalu buka ulang aplikasi."
                .to_string(),
        ),
        (os, arch) => Err(format!("Platform {os}/{arch} belum didukung untuk auto-install ffmpeg")),
    }
}

async fn extract_blocking(
    kind: Kind,
    archive: PathBuf,
    wanted: Vec<String>,
    out_dir: PathBuf,
) -> Result<usize, String> {
    tokio::task::spawn_blocking(move || {
        let refs: Vec<&str> = wanted.iter().map(|s| s.as_str()).collect();
        match kind {
            Kind::Zip => extract_zip(&archive, &refs, &out_dir),
            Kind::TarXz => extract_tar_xz(&archive, &refs, &out_dir),
        }
    })
    .await
    .map_err(e2s)?
}

async fn install_ytdlp(app: &AppHandle, dir: &Path) -> Result<(), String> {
    let url = ytdlp_url()?;
    let tmp = dir.join("yt-dlp.download");
    let dest = dir.join(tool_name("yt-dlp"));
    download_to(app, "yt-dlp", &url, &tmp).await?;
    set_exec(&tmp);
    let _ = tokio::fs::remove_file(&dest).await;
    tokio::fs::rename(&tmp, &dest).await.map_err(e2s)?;
    emit_progress(app, "yt-dlp", 100.0, "Selesai");
    Ok(())
}

async fn install_deno(app: &AppHandle, dir: &Path) -> Result<(), String> {
    let url = deno_url()?;
    let archive = dir.join("deno.download");
    download_to(app, "deno", &url, &archive).await?;
    emit_progress(app, "deno", 100.0, "Mengekstrak…");
    let wanted = vec![tool_name("deno")];
    let res = extract_blocking(Kind::Zip, archive.clone(), wanted, dir.to_path_buf()).await;
    let _ = tokio::fs::remove_file(&archive).await;
    if res? == 0 {
        return Err("deno tidak ditemukan di dalam arsip".to_string());
    }
    emit_progress(app, "deno", 100.0, "Selesai");
    Ok(())
}

async fn install_ffmpeg(app: &AppHandle, dir: &Path) -> Result<(), String> {
    let sources = ffmpeg_sources()?;
    let wanted = vec![tool_name("ffmpeg"), tool_name("ffprobe")];
    for (i, (url, kind)) in sources.iter().enumerate() {
        let archive = dir.join(format!("ffmpeg_{i}.download"));
        download_to(app, "ffmpeg", url, &archive).await?;
        emit_progress(app, "ffmpeg", 100.0, "Mengekstrak…");
        let res = extract_blocking(*kind, archive.clone(), wanted.clone(), dir.to_path_buf()).await;
        let _ = tokio::fs::remove_file(&archive).await;
        res?;
    }
    if !dir.join(tool_name("ffmpeg")).is_file() {
        return Err("ffmpeg tidak ditemukan di dalam arsip".to_string());
    }
    emit_progress(app, "ffmpeg", 100.0, "Selesai");
    Ok(())
}

#[tauri::command]
async fn install_tool(app: AppHandle, tool: String) -> Result<(), String> {
    let dir = bin_dir(&app)?;
    tokio::fs::create_dir_all(&dir).await.map_err(e2s)?;
    match tool.as_str() {
        "yt-dlp" => install_ytdlp(&app, &dir).await,
        "deno" => install_deno(&app, &dir).await,
        "ffmpeg" => install_ffmpeg(&app, &dir).await,
        other => Err(format!("Tool tidak dikenal: {other}")),
    }
}

// ---------------------------------------------------------------------------
// File & sistem helper
// ---------------------------------------------------------------------------

#[tauri::command]
fn write_temp_file(prefix: String, suffix: String, content: String) -> Result<String, String> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let name = format!("{}_{}_{}{}", prefix, std::process::id(), nanos, suffix);
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, content.as_bytes()).map_err(e2s)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(path.to_string_lossy().into_owned())
}

/// Hanya menghapus file temp buatan aplikasi ini (awalan "ytdlp_").
#[tauri::command]
fn remove_files(paths: Vec<String>) {
    let tmp = std::env::temp_dir();
    for p in paths {
        let pb = PathBuf::from(&p);
        let ok_name = pb
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with("ytdlp_"))
            .unwrap_or(false);
        if ok_name && pb.starts_with(&tmp) {
            let _ = std::fs::remove_file(pb);
        }
    }
}

#[tauri::command]
fn read_text_file(path: String) -> Result<String, String> {
    let meta = std::fs::metadata(&path).map_err(e2s)?;
    if meta.len() > 5 * 1024 * 1024 {
        return Err("File terlalu besar (maks 5 MB)".to_string());
    }
    let bytes = std::fs::read(&path).map_err(e2s)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[tauri::command]
fn default_download_dir(app: AppHandle) -> Result<String, String> {
    let d = app.path().download_dir().map_err(e2s)?.join("yt-dlp");
    Ok(d.to_string_lossy().into_owned())
}

#[cfg(target_os = "windows")]
const OPENER: &str = "explorer";
#[cfg(target_os = "macos")]
const OPENER: &str = "open";
#[cfg(all(unix, not(target_os = "macos")))]
const OPENER: &str = "xdg-open";

fn open_with_system(target: &str) -> Result<(), String> {
    std::process::Command::new(OPENER)
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Gagal membuka {target}: {e}"))
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    if !p.exists() {
        std::fs::create_dir_all(p).map_err(e2s)?;
    }
    open_with_system(&path)
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Hanya URL http/https yang diizinkan".to_string());
    }
    open_with_system(&url)
}

// ---------------------------------------------------------------------------
// Integrasi AppImage: daftarkan diri ke menu aplikasi (tanpa hak root)
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
fn integrate_appimage(app: &AppHandle) {
    // APPIMAGE berisi path file .AppImage yang sedang dijalankan
    let appimage = match std::env::var_os("APPIMAGE") {
        Some(p) if !p.is_empty() => PathBuf::from(p),
        _ => return,
    };
    let data = match app.path().data_dir() {
        Ok(d) => d,
        Err(_) => return,
    };
    let marker = match app.path().app_data_dir() {
        Ok(d) => d.join(".launcher-integrated"),
        Err(_) => return,
    };
    let apps_dir = data.join("applications");
    let icon_dir = data.join("icons").join("hicolor").join("128x128").join("apps");
    let desktop_path = apps_dir.join("aio-vid-downloader.desktop");
    let icon_path = icon_dir.join("aio-vid-downloader.png");

    // Kalau pengguna pernah menghapus entri ini sendiri, jangan dibuat lagi.
    if !desktop_path.is_file() && marker.is_file() {
        return;
    }
    if std::fs::create_dir_all(&apps_dir).is_err() || std::fs::create_dir_all(&icon_dir).is_err() {
        return;
    }
    let _ = std::fs::write(&icon_path, include_bytes!("../icons/128x128.png"));

    let exec = appimage
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let content = format!(
        "[Desktop Entry]\nType=Application\nName=AIO Vid Downloader\nComment=GUI untuk yt-dlp\nExec=\"{}\"\nIcon={}\nTerminal=false\nCategories=Network;AudioVideo;\n",
        exec,
        icon_path.display()
    );

    // Tulis hanya bila belum ada atau isinya berbeda (mis. file AppImage dipindah).
    let same = std::fs::read_to_string(&desktop_path)
        .map(|old| old == content)
        .unwrap_or(false);
    if !same {
        let _ = std::fs::write(&desktop_path, content);
    }
    if let Some(parent) = marker.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&marker, "1");
}

// ---------------------------------------------------------------------------

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(JobState::default())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            integrate_appimage(app.handle());
            #[cfg(not(target_os = "linux"))]
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            check_tools,
            install_tool,
            run_ytdlp,
            stop_job,
            write_temp_file,
            remove_files,
            read_text_file,
            default_download_dir,
            open_path,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("gagal menjalankan aplikasi Tauri");
}
