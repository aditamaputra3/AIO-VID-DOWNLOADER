(() => {
  'use strict';

  const $ = (id) => document.getElementById(id);

  if (!window.__TAURI__) {
    document.body.innerHTML =
      '<p style="padding:24px;font:16px system-ui">Halaman ini harus dibuka lewat aplikasi Tauri, bukan langsung di browser.</p>';
    return;
  }

  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const pickDialog = window.__TAURI__.dialog.open;

  // ------------------------------------------------------------------ presets
  const mp4 = (h) => [
    '-f', h ? `bv*[height<=${h}]+ba/b[height<=${h}]` : 'bv*+ba/b',
    '-S', 'res,ext', '--merge-output-format', 'mp4',
  ];
  const PRESETS = [
    ['best', 'Terbaik (video+audio, otomatis)', ['-f', 'bv*+ba/b']],
    ['best-mp4', 'Terbaik · MP4', mp4(0)],
    ['1080', 'Maks 1080p · MP4', mp4(1080)],
    ['720', 'Maks 720p · MP4', mp4(720)],
    ['480', 'Maks 480p · MP4', mp4(480)],
    ['360', 'Maks 360p · MP4', mp4(360)],
    ['mp3', 'Audio saja · MP3', ['-x', '--audio-format', 'mp3', '--audio-quality', '0']],
    ['m4a', 'Audio saja · M4A', ['-x', '--audio-format', 'm4a']],
    ['opus', 'Audio saja · Opus', ['-x', '--audio-format', 'opus']],
    ['custom', 'Custom (isi kode format)', null],
  ];
  const presetSel = $('preset');
  for (const [id, label] of PRESETS) {
    const o = document.createElement('option');
    o.value = id;
    o.textContent = label;
    presetSel.appendChild(o);
  }
  presetSel.value = 'best-mp4';

  // ----------------------------------------------------------------- settings
  const STORE_KEY = 'ytdlp-gui-settings-v1';

  function getCookieMode() {
    const r = document.querySelector('input[name="cookie-mode"]:checked');
    return r ? r.value : 'none';
  }

  function saveSettings() {
    const s = {};
    document.querySelectorAll('[data-k]').forEach((el) => {
      s[el.dataset.k] = el.type === 'checkbox' ? el.checked : el.value;
    });
    s.cookieMode = getCookieMode();
    try { localStorage.setItem(STORE_KEY, JSON.stringify(s)); } catch (_) { /* abaikan */ }
  }

  function loadSettings() {
    let s = {};
    try { s = JSON.parse(localStorage.getItem(STORE_KEY) || '{}'); } catch (_) { s = {}; }
    document.querySelectorAll('[data-k]').forEach((el) => {
      if (!(el.dataset.k in s)) return;
      if (el.type === 'checkbox') el.checked = !!s[el.dataset.k];
      else el.value = s[el.dataset.k];
    });
    if (s.cookieMode) {
      const r = document.querySelector(`input[name="cookie-mode"][value="${s.cookieMode}"]`);
      if (r) r.checked = true;
    }
  }

  // --------------------------------------------------------------------- UI
  function toast(msg) {
    const t = $('toast');
    t.textContent = msg;
    t.hidden = false;
    clearTimeout(toast._t);
    toast._t = setTimeout(() => { t.hidden = true; }, 3500);
  }

  function setStatus(s) { $('status').textContent = s; }
  function setProgress(p) { $('bar').style.width = Math.max(0, Math.min(100, p)) + '%'; }

  function updateModeUI() {
    const m = getCookieMode();
    $('cookie-file').disabled = m !== 'file';
    $('btn-pick-cookie').disabled = m !== 'file';
    $('cookie-text').disabled = m !== 'paste';
    $('browser').disabled = m !== 'browser';
    $('browser-profile').disabled = m !== 'browser';
  }

  function updatePresetUI() {
    $('custom-format').disabled = presetSel.value !== 'custom';
  }

  function updateUrlCount() {
    $('url-count').textContent = getUrls().length + ' URL';
  }

  document.querySelectorAll('.tab').forEach((b) => {
    b.addEventListener('click', () => {
      document.querySelectorAll('.tab').forEach((x) => x.classList.toggle('active', x === b));
      document.querySelectorAll('.panel').forEach((p) => p.classList.toggle('active', p.id === 'tab-' + b.dataset.tab));
    });
  });

  // -------------------------------------------------------------------- log
  const logEl = $('log');
  const pending = [];
  let rafQueued = false;

  const HINTS = [
    [/cookies are no longer valid/i, 'Cookies sudah kedaluwarsa/dirotasi. Ekspor ulang dari jendela Incognito lalu langsung tutup jendelanya (lihat tab Cookies).'],
    [/Join this channel|members-only/i, 'Video khusus member: pastikan cookies berasal dari akun yang berstatus member di channel tersebut.'],
    [/Sign in to confirm you.re not a bot/i, 'YouTube meminta verifikasi login: gunakan cookies dari akun Anda (tab Cookies).'],
    [/ffmpeg.*(not found|not installed)|ffprobe.*not found/i, 'ffmpeg belum ada. Klik “Install / Update tools”.'],
    [/Requested format is not available/i, 'Format yang diminta tidak tersedia. Coba preset “Terbaik” atau cek daftar format (-F).'],
    [/HTTP Error 403|Forbidden/i, 'Akses ditolak (403). Coba aktifkan “Impersonate browser” di tab Situs / Live dan/atau gunakan cookies.'],
    [/No supported JavaScript runtime/i, 'YouTube butuh runtime JavaScript. Klik “Install / Update tools” untuk memasang deno.'],
  ];
  const hinted = new Set();

  function autoClass(t) {
    if (/^ERROR/i.test(t)) return 'err';
    if (/^WARNING/i.test(t)) return 'warn';
    return '';
  }

  function logLine(text, cls) {
    pending.push([text, cls || autoClass(text)]);
    if (!rafQueued) {
      rafQueued = true;
      requestAnimationFrame(flushLog);
    }
  }

  function flushLog() {
    rafQueued = false;
    const frag = document.createDocumentFragment();
    for (const [t, c] of pending.splice(0)) {
      const d = document.createElement('div');
      d.className = 'ln' + (c ? ' ' + c : '');
      d.textContent = t;
      frag.appendChild(d);
    }
    const stick = logEl.scrollTop + logEl.clientHeight >= logEl.scrollHeight - 40;
    logEl.appendChild(frag);
    while (logEl.childElementCount > 4000) logEl.removeChild(logEl.firstChild);
    if (stick) logEl.scrollTop = logEl.scrollHeight;
  }

  const PROGRESS_RE = /\[download\]\s+(\d+(?:\.\d+)?)%/;
  const ITEM_RE = /\[download\] Downloading (?:item|video) (\d+) of (\d+)/;

  function handleLine(line) {
    logLine(line);
    const m = PROGRESS_RE.exec(line);
    if (m) setProgress(parseFloat(m[1]));
    const it = ITEM_RE.exec(line);
    if (it) setStatus(`Item ${it[1]} dari ${it[2]}`);
    for (const [re, msg] of HINTS) {
      if (re.test(line) && !hinted.has(msg)) {
        hinted.add(msg);
        logLine('💡 ' + msg, 'hint');
      }
    }
  }

  // ------------------------------------------------------------------ tools
  let tools = { ytdlp: null, ffmpeg: null, deno: null };

  function setChip(id, label, val, text) {
    const el = $(id);
    el.className = 'chip ' + (val ? 'ok' : 'bad');
    el.textContent = label + ': ' + (val ? (text || 'siap') : 'belum ada');
  }

  async function refreshTools() {
    try {
      tools = await invoke('check_tools');
    } catch (e) {
      logLine('ERROR cek tools: ' + e, 'err');
      return;
    }
    setChip('chip-ytdlp', 'yt-dlp', tools.ytdlp, tools.ytdlp_version || 'siap');
    setChip('chip-ffmpeg', 'ffmpeg', tools.ffmpeg);
    setChip('chip-deno', 'deno', tools.deno);

    const missing = [];
    if (!tools.ytdlp) missing.push('yt-dlp');
    if (!tools.ffmpeg) missing.push('ffmpeg');
    if (!tools.deno) missing.push('deno (diperlukan YouTube)');
    const b = $('banner');
    if (missing.length) {
      b.hidden = false;
      b.textContent = 'Belum terpasang: ' + missing.join(', ') + '. Klik “Install / Update tools” — diunduh otomatis ke folder aplikasi, tidak mengubah sistem Anda.';
    } else {
      b.hidden = true;
    }
  }

  let installing = false;

  async function installTools() {
    if (installing || running) return;
    installing = true;
    $('btn-install').disabled = true;
    $('btn-start').disabled = true;
    const list = ['yt-dlp'];
    if (!tools.ffmpeg) list.push('ffmpeg');
    if (!tools.deno) list.push('deno');
    for (const t of list) {
      setStatus(`Memasang ${t}…`);
      setProgress(0);
      logLine(`» Memasang ${t}…`, 'cmd');
      try {
        await invoke('install_tool', { tool: t });
        logLine(`✔ ${t} terpasang`, 'ok');
      } catch (e) {
        logLine(`ERROR memasang ${t}: ${e}`, 'err');
        if (t === 'ffmpeg') logLine('Pasang ffmpeg lewat package manager (mis. pacman -S ffmpeg / brew install ffmpeg / winget install ffmpeg), lalu buka ulang aplikasi.', 'hint');
      }
    }
    await refreshTools();
    setStatus('Selesai memasang tools.');
    setProgress(0);
    installing = false;
    $('btn-install').disabled = false;
    $('btn-start').disabled = running;
  }

  // ------------------------------------------------------------- arg builder
  function shellSplit(s) {
    const out = [];
    let cur = '', q = null, has = false;
    for (const ch of s) {
      if (q) {
        if (ch === q) q = null; else cur += ch;
      } else if (ch === '"' || ch === "'") {
        q = ch; has = true;
      } else if (/\s/.test(ch)) {
        if (cur || has) { out.push(cur); cur = ''; has = false; }
      } else cur += ch;
    }
    if (cur || has) out.push(cur);
    return out;
  }

  function getUrls() {
    return $('urls').value.split(/\r?\n/).map((l) => l.trim()).filter((l) => l && !l.startsWith('#'));
  }

  async function cookieArgs(temps) {
    const m = getCookieMode();
    if (m === 'file') {
      const p = $('cookie-file').value.trim();
      if (!p) throw new Error('File cookies.txt belum dipilih.');
      return ['--cookies', p];
    }
    if (m === 'paste') {
      let t = $('cookie-text').value.trim();
      if (!t) throw new Error('Isi cookies masih kosong.');
      if (!/^#\s*(Netscape|HTTP Cookie File)/i.test(t.split('\n')[0])) t = '# Netscape HTTP Cookie File\n' + t;
      const p = await invoke('write_temp_file', { prefix: 'ytdlp_cookies', suffix: '.txt', content: t + '\n' });
      temps.push(p);
      return ['--cookies', p];
    }
    if (m === 'browser') {
      let spec = $('browser').value;
      const prof = $('browser-profile').value.trim();
      if (prof) spec += ':' + prof;
      return ['--cookies-from-browser', spec];
    }
    return [];
  }

  async function commonArgs(temps) {
    const a = ['--newline', '--no-colors'];
    a.push(...(await cookieArgs(temps)));
    const imp = $('impersonate').value;
    if (imp) a.push('--impersonate', imp);
    const ref = $('referer').value.trim();
    if (ref) a.push('--referer', ref);
    const ua = $('ua').value.trim();
    if (ua) a.push('--user-agent', ua);
    const extra = $('extra').value.trim();
    if (extra) a.push(...shellSplit(extra));
    return a;
  }

  function formatArgs() {
    const p = PRESETS.find((x) => x[0] === presetSel.value);
    if (p && p[2]) return [...p[2]];
    const f = $('custom-format').value.trim();
    if (!f) throw new Error('Kode format custom masih kosong.');
    return ['-f', f];
  }

  async function buildDownloadArgs(urls, temps) {
    const outdir = $('outdir').value.trim();
    if (!outdir) throw new Error('Pilih folder simpan.');

    const a = await commonArgs(temps);
    a.push(...formatArgs());

    let tmpl = $('template').value.trim() || '%(title).150B [%(id)s].%(ext)s';
    // "{}/" hanya ditambahkan bila playlist_title ada -> video tunggal tidak diawali "/"
    if ($('folder-pl').checked) tmpl = '%(playlist_title&{}/|)s' + tmpl;
    a.push('-P', outdir, '-o', tmpl, '--retries', '10', '--fragment-retries', '10');

    const frag = parseInt($('frag').value, 10);
    if (frag > 1) a.push('-N', String(frag));
    const sl = parseFloat($('sleep').value);
    if (sl > 0) a.push('--sleep-interval', String(sl), '--max-sleep-interval', String(sl * 2));

    if ($('ignore').checked) a.push('--ignore-errors');
    if ($('noplaylist').checked) a.push('--no-playlist');
    if ($('wait').checked) a.push('--wait-for-video', '30');
    if ($('live-start').checked) a.push('--live-from-start');
    if ($('mpegts').checked) a.push('--hls-use-mpegts');
    if ($('archive').checked) {
      const sep = outdir.includes('\\') && !outdir.includes('/') ? '\\' : '/';
      a.push('--download-archive', outdir.replace(/[\\/]+$/, '') + sep + 'archive.txt');
    }
    if ($('subs').checked) a.push('--write-subs', '--embed-subs', '--sub-langs', $('sublangs').value.trim() || 'all,-live_chat');
    if ($('thumb').checked) a.push('--embed-thumbnail');
    if ($('meta').checked) a.push('--embed-metadata');

    const batch = await invoke('write_temp_file', { prefix: 'ytdlp_urls', suffix: '.txt', content: urls.join('\n') + '\n' });
    temps.push(batch);
    a.push('-a', batch);
    return a;
  }

  // ---------------------------------------------------------------- running
  let running = false;

  function setRunning(v) {
    running = v;
    $('btn-start').disabled = v || installing;
    $('btn-stop').disabled = !v;
  }

  const quote = (s) => (/[\s"'$&|<>()*?]/.test(s) ? `'${s.replace(/'/g, "'\\''")}'` : s);

  async function runJob(args, status, temps) {
    hinted.clear();
    setRunning(true);
    setProgress(0);
    setStatus(status);
    logLine('$ yt-dlp ' + args.map(quote).join(' '), 'cmd');
    try {
      const code = await invoke('run_ytdlp', { args });
      setStatus(code === 0 ? 'Selesai ✔' : `Selesai dengan kode ${code} (cek log)`);
      if (code === 0) setProgress(100);
      logLine(`[selesai, exit code ${code}]`, 'cmd');
    } catch (e) {
      logLine('ERROR: ' + e, 'err');
      setStatus('Gagal');
    } finally {
      if (temps.length) invoke('remove_files', { paths: temps }).catch(() => {});
      setRunning(false);
    }
  }

  async function startDownload() {
    if (running) return;
    const urls = getUrls();
    if (!urls.length) return toast('Masukkan minimal satu URL.');
    if (!tools.ytdlp) return toast('yt-dlp belum terpasang — klik “Install / Update tools”.');
    const temps = [];
    let args;
    try {
      args = await buildDownloadArgs(urls, temps);
    } catch (e) {
      if (temps.length) invoke('remove_files', { paths: temps }).catch(() => {});
      return toast(e.message || String(e));
    }
    saveSettings();
    await runJob(args, `Mengunduh ${urls.length} URL…`, temps);
  }

  async function listFormats() {
    if (running) return;
    const urls = getUrls();
    if (!urls.length) return toast('Masukkan URL (format dicek dari URL pertama).');
    if (!tools.ytdlp) return toast('yt-dlp belum terpasang — klik “Install / Update tools”.');
    const temps = [];
    let args;
    try {
      args = await commonArgs(temps);
    } catch (e) {
      return toast(e.message || String(e));
    }
    args.push('-F', '--playlist-items', '1', urls[0]);
    await runJob(args, 'Mengambil daftar format…', temps);
  }

  async function listImpersonate() {
    if (running) return;
    if (!tools.ytdlp) return toast('yt-dlp belum terpasang — klik “Install / Update tools”.');
    await runJob(['--list-impersonate-targets'], 'Mengecek target impersonate…', []);
  }

  // ----------------------------------------------------------------- events
  async function pickFolder(current) {
    const r = await pickDialog({ directory: true, multiple: false, defaultPath: current || undefined });
    return typeof r === 'string' ? r : null;
  }

  async function pickFile(filters) {
    const r = await pickDialog({ directory: false, multiple: false, filters });
    return typeof r === 'string' ? r : null;
  }

  $('btn-start').addEventListener('click', startDownload);
  $('btn-stop').addEventListener('click', () => { invoke('stop_job'); logLine('— Dihentikan oleh pengguna —', 'warn'); });
  $('btn-formats').addEventListener('click', listFormats);
  $('btn-imp').addEventListener('click', listImpersonate);
  $('btn-install').addEventListener('click', installTools);
  $('btn-clear-log').addEventListener('click', () => { logEl.textContent = ''; });
  $('btn-clear-urls').addEventListener('click', () => { $('urls').value = ''; updateUrlCount(); });
  $('urls').addEventListener('input', updateUrlCount);

  $('btn-load-urls').addEventListener('click', async () => {
    try {
      const p = await pickFile([{ name: 'Teks', extensions: ['txt'] }]);
      if (!p) return;
      const content = (await invoke('read_text_file', { path: p })).trim();
      const cur = $('urls').value.trim();
      $('urls').value = (cur ? cur + '\n' : '') + content + '\n';
      updateUrlCount();
    } catch (e) { toast(String(e)); }
  });

  $('btn-pick-outdir').addEventListener('click', async () => {
    try {
      const p = await pickFolder($('outdir').value);
      if (p) { $('outdir').value = p; saveSettings(); }
    } catch (e) { toast(String(e)); }
  });

  $('btn-pick-cookie').addEventListener('click', async () => {
    try {
      const p = await pickFile([{ name: 'Cookies', extensions: ['txt'] }]);
      if (p) { $('cookie-file').value = p; saveSettings(); }
    } catch (e) { toast(String(e)); }
  });

  $('btn-open').addEventListener('click', () => {
    const d = $('outdir').value.trim();
    if (!d) return toast('Folder simpan belum diisi.');
    invoke('open_path', { path: d }).catch((e) => toast(String(e)));
  });

  $('btn-sites').addEventListener('click', () => {
    invoke('open_url', { url: 'https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md' }).catch((e) => toast(String(e)));
  });

  document.querySelectorAll('input[name="cookie-mode"]').forEach((r) => r.addEventListener('change', () => { updateModeUI(); saveSettings(); }));
  presetSel.addEventListener('change', () => { updatePresetUI(); saveSettings(); });
  document.querySelectorAll('[data-k]').forEach((el) => el.addEventListener('change', saveSettings));

  listen('log', (e) => handleLine(String(e.payload)));
  listen('install-progress', (e) => {
    const p = e.payload || {};
    setProgress(p.pct || 0);
    setStatus(`${p.tool}: ${p.msg}`);
  });

  // ------------------------------------------------------------------- init
  (async () => {
    loadSettings();
    if (!$('outdir').value.trim()) {
      try { $('outdir').value = await invoke('default_download_dir'); } catch (_) { /* abaikan */ }
    }
    updateModeUI();
    updatePresetUI();
    updateUrlCount();
    await refreshTools();
  })();
})();
