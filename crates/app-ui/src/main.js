import { invoke } from "@tauri-apps/api/core";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./style.css";

// ── SVG icons (defined as constants to avoid template literal issues) ─────────
const ICON_REFRESH = '<svg viewBox="0 0 15 15" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><path d="M1.5 7.5A6 6 0 1 0 3 3.5"/><path d="M1 1.5v2.5h2.5"/></svg>';
const ICON_SETTINGS = '<svg viewBox="0 0 15 15" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><circle cx="7.5" cy="7.5" r="1.5"/><path d="M7.5 2v1M7.5 12v1M2 7.5h1M12 7.5h1M3.4 3.4l.7.7M10.9 10.9l.7.7M3.4 11.6l.7-.7M10.9 4.1l.7-.7"/></svg>';
const ICON_BACK = '<svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M9 2L4 7l5 5"/></svg>';
const ICON_STOP = '<svg viewBox="0 0 10 10" fill="currentColor"><rect x="1.5" y="1.5" width="7" height="7" rx="1"/></svg>';
const ICON_PLAY = '<svg viewBox="0 0 9 10" fill="currentColor"><path d="M1 1l7 4-7 4V1z"/></svg>';
const ICON_SEARCH = '<svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="6" r="4.5"/><path d="M9.5 9.5L13 13"/></svg>';
const ICON_CLOCK = '<svg viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><circle cx="5" cy="5" r="3.5"/><path d="M5 3v2l1 1"/></svg>';
const ICON_GRID = '<svg viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"><rect x="1" y="1" width="8" height="8" rx="1.5"/><path d="M3 5h4M5 3v4"/></svg>';

// ── State ─────────────────────────────────────────────────────────────────────
let allGames    = [];
let filtered    = [];
let activeGame  = null;
let searchQuery = "";
let elapsedTimer  = null;
let elapsedSecs   = 0;
let settingsOpen  = false;
let searchDebounce = null;

// ── Virtual scroll ────────────────────────────────────────────────────────────
const PAGE = 80;       // rows rendered at a time
let   renderOffset = 0; // index of first rendered row

const settings = {
  launchOnStartup: false,
  minimizeToTray:  true,
  showElapsed:     true,
  showExe:         true,
};

// ── Build static shell once ───────────────────────────────────────────────────
function buildShell() {
  document.getElementById("app").innerHTML = `
    <div class="titlebar" id="titlebar">
      <div class="tb-btn tb-close" id="tb-close"></div>
      <div class="tb-btn tb-min" id="tb-min"></div>
      <div class="tb-btn tb-max"></div>
      <div class="titlebar-title">FGM Launcher</div>
    </div>
    <div class="header">
      <div class="logo" id="logo-area">FGM <span class="logo-dot"></span></div>
      <div class="header-right">
        <button class="icon-btn" id="btn-refresh" title="Refresh"></button>
        <button class="icon-btn" id="btn-settings" title="Settings"></button>
      </div>
    </div>
    <div id="active-banner-slot"></div>
    <div class="status-bar" id="status-bar" style="display:none"></div>
    <div class="search-section">
      <div class="search-box">
        <span class="search-icon" id="search-icon-slot"></span>
        <input class="search-input" id="search-input" type="text" placeholder="Search 2000+ games..." autocomplete="off" spellcheck="false" />
      </div>
    </div>
    <div class="search-meta">
      <span id="game-count">0 games</span>
    </div>
    <div class="divider"></div>
    <div class="game-list" id="game-list"></div>
    <div class="footer" id="footer">
      <span class="footer-stat" id="footer-stat-elapsed" style="display:none"></span>
      <div class="footer-sep" id="footer-sep" style="display:none"></div>
      <span class="footer-stat" id="footer-stat-total"></span>
      <span class="footer-version">v0.4.0</span>
    </div>
    <div class="settings-panel" id="settings-panel">
      <div class="settings-header">
        <button class="settings-back" id="btn-back"></button>
        <span class="settings-title">Settings</span>
      </div>
      <div class="settings-body">
        <div class="settings-section-label">General</div>
        <div class="settings-row">
          <div><div class="settings-row-label">Launch on startup</div><div class="settings-row-desc">Start FGM Launcher when Windows starts</div></div>
          <div class="toggle" id="toggle-startup"></div>
        </div>
        <div class="settings-row">
          <div><div class="settings-row-label">Minimize to tray</div><div class="settings-row-desc">Hide to system tray when closed</div></div>
          <div class="toggle" id="toggle-tray"></div>
        </div>
        <div class="settings-section-label">Display</div>
        <div class="settings-row">
          <div><div class="settings-row-label">Show elapsed time</div><div class="settings-row-desc">Show timer in the active game banner</div></div>
          <div class="toggle" id="toggle-elapsed"></div>
        </div>
        <div class="settings-row">
          <div><div class="settings-row-label">Show executable name</div><div class="settings-row-desc">Show .exe name under game titles</div></div>
          <div class="toggle" id="toggle-exe"></div>
        </div>
        <div class="settings-section-label">Game List</div>
        <div class="settings-row">
          <div><div class="settings-row-label">Cache</div><div class="settings-row-desc">Refreshed every 6 hours automatically</div></div>
          <button class="settings-refresh-btn" id="btn-force-refresh">Refresh now</button>
        </div>
      </div>
      <div class="settings-footer">
        <div class="settings-version">FGM Launcher v0.4.0 &middot; GPL-3.0</div>
      </div>
    </div>
  `;

  // Inject SVG icons after DOM is built
  document.getElementById("btn-refresh").innerHTML   = ICON_REFRESH;
  document.getElementById("btn-settings").innerHTML  = ICON_SETTINGS;
  document.getElementById("btn-back").innerHTML      = ICON_BACK;
  document.getElementById("search-icon-slot").innerHTML = ICON_SEARCH;
  document.getElementById("footer-stat-elapsed").innerHTML = ICON_CLOCK + ' <span id="footer-elapsed-val"></span>';
  document.getElementById("footer-stat-total").innerHTML   = ICON_GRID  + ' <span id="footer-total-val"></span>';

  bindStaticEvents();
}

// ── Update dynamic sections ───────────────────────────────────────────────────

function updateLogo() {
  const logo = document.getElementById("logo-area");
  if (!logo) return;
  logo.innerHTML = activeGame
    ? 'FGM<span class="logo-dot"></span> <span class="live-badge"><span class="live-dot"></span>Live</span>'
    : 'FGM<span class="logo-dot"></span>';
}

function updateBanner() {
  const slot = document.getElementById("active-banner-slot");
  if (!slot) return;

  if (!activeGame) {
    slot.innerHTML = "";
    return;
  }

  const coverHtml = activeGame.cover_url
    ? `<img src="${esc(activeGame.cover_url)}" alt="" onerror="this.style.display='none';this.parentElement.textContent='${esc((activeGame.name[0]||'?').toUpperCase())}'">`
    : esc((activeGame.name[0] || "?").toUpperCase());

  slot.innerHTML = `
    <div class="active-banner">
      <div class="banner-cover">${coverHtml}</div>
      <div class="banner-info">
        <div class="banner-name">${esc(activeGame.name)}</div>
        <div class="banner-elapsed" id="elapsed-label">Running ${formatElapsed(elapsedSecs)}</div>
      </div>
      <button class="btn-stop" id="btn-stop">${ICON_STOP} Stop</button>
    </div>`;

  document.getElementById("btn-stop")?.addEventListener("click", doStop);
}

function updateGameList() {
  const list = document.getElementById("game-list");
  if (!list) return;

  if (filtered.length === 0) {
    list.innerHTML = '<div class="game-list-empty">No games found</div>';
    return;
  }

  renderOffset = 0;
  renderRows(list, true);

  // Load more on scroll
  list.onscroll = () => {
    if (list.scrollTop + list.clientHeight >= list.scrollHeight - 120) {
      renderRows(list, false);
    }
  };
}

function renderRows(list, reset) {
  const slice = filtered.slice(renderOffset, renderOffset + PAGE);
  if (slice.length === 0) return;

  const html = slice.map(g => {
    const isActive  = activeGame && activeGame.id === g.id;
    const coverHtml = g.cover_url
      ? `<img src="${esc(g.cover_url)}" alt="" loading="lazy" onerror="this.style.display='none';this.parentElement.textContent='${esc((g.name[0]||'?').toUpperCase())}'">`
      : esc((g.name[0] || "?").toUpperCase());

    const actionHtml = isActive
      ? `<span class="playing-label"><span class="playing-dot"></span>Playing</span>`
      : `<button class="btn-play" data-id="${esc(g.id)}">${ICON_PLAY} Play</button>`;

    const exeHtml = settings.showExe && g.exe
      ? `<div class="game-exe">${esc(g.exe)}</div>`
      : "";

    return `<div class="game-row${isActive ? " active" : ""}" data-id="${esc(g.id)}">
      <div class="game-cover">${coverHtml}</div>
      <div class="game-info">
        <div class="game-name">${esc(g.name)}</div>
        ${exeHtml}
      </div>
      ${actionHtml}
    </div>`;
  }).join("");

  if (reset) {
    list.innerHTML = html;
  } else {
    list.insertAdjacentHTML("beforeend", html);
  }

  renderOffset += slice.length;
}

function updateMeta() {
  const count = document.getElementById("game-count");
  if (count) count.textContent = `${filtered.length} games`;

  const total = document.getElementById("footer-total-val");
  if (total) total.textContent = `${allGames.length} games`;

  const elapsedStat = document.getElementById("footer-stat-elapsed");
  const sep         = document.getElementById("footer-sep");
  if (elapsedStat) elapsedStat.style.display = activeGame ? "flex" : "none";
  if (sep)         sep.style.display         = activeGame ? "block" : "none";
}

function updateSettings() {
  const panel = document.getElementById("settings-panel");
  if (panel) panel.classList.toggle("open", settingsOpen);

  const toggleMap = {
    "toggle-startup": "launchOnStartup",
    "toggle-tray":    "minimizeToTray",
    "toggle-elapsed": "showElapsed",
    "toggle-exe":     "showExe",
  };
  for (const [id, key] of Object.entries(toggleMap)) {
    const el = document.getElementById(id);
    if (el) el.classList.toggle("on", settings[key]);
  }
}

function updateAll() {
  updateLogo();
  updateBanner();
  updateGameList();
  updateMeta();
  updateSettings();
}

// ── Event binding ─────────────────────────────────────────────────────────────

function bindStaticEvents() {
  // Titlebar
  document.getElementById("tb-close")?.addEventListener("click", () => invoke("window_close").catch(() => window.close()));
  document.getElementById("tb-min")?.addEventListener("click",   () => invoke("window_minimize").catch(() => {}));

  // Header
  document.getElementById("btn-refresh")?.addEventListener("click", doRefresh);
  document.getElementById("btn-settings")?.addEventListener("click", () => {
    settingsOpen = true;
    updateSettings();
  });

  // Settings back
  document.getElementById("btn-back")?.addEventListener("click", () => {
    settingsOpen = false;
    updateSettings();
  });

  // Settings force refresh
  document.getElementById("btn-force-refresh")?.addEventListener("click", async () => {
    settingsOpen = false;
    updateSettings();
    await doRefresh();
  });

  // Toggle switches
  const toggleMap = {
    "toggle-startup": "launchOnStartup",
    "toggle-tray":    "minimizeToTray",
    "toggle-elapsed": "showElapsed",
    "toggle-exe":     "showExe",
  };
  for (const [id, key] of Object.entries(toggleMap)) {
    document.getElementById(id)?.addEventListener("click", () => {
      settings[key] = !settings[key];
      document.getElementById(id)?.classList.toggle("on", settings[key]);
      if (key === "showExe") updateGameList();
    });
  }

  // Search
  document.getElementById("search-input")?.addEventListener("input", (e) => {
    searchQuery = e.target.value;
    clearTimeout(searchDebounce);
    searchDebounce = setTimeout(doSearch, 120);
  });

  // Game list (event delegation — stays bound even after innerHTML update)
  document.getElementById("game-list")?.addEventListener("click", (e) => {
    const btn = e.target.closest(".btn-play");
    if (btn) doPlay(btn.dataset.id);
  });
}

// ── Actions ───────────────────────────────────────────────────────────────────

async function init() {
  setStatus("loading", "Loading game library…");
  try {
    allGames = await invoke("load_games");
    filtered = allGames;
    clearStatus();
  } catch (e) {
    console.error("load_games failed:", e);
    setStatus("error", `Failed to load: ${e}`);
  }
  updateAll();
  setInterval(pollActive, 2000);
}

async function doSearch() {
  if (!searchQuery.trim()) {
    filtered = allGames;
  } else {
    try {
      filtered = await invoke("search_games", { query: searchQuery });
    } catch {
      filtered = allGames.filter(g =>
        g.name.toLowerCase().includes(searchQuery.toLowerCase())
      );
    }
  }
  updateGameList();
  updateMeta();
}

async function doRefresh() {
  setStatus("loading", "Refreshing game list…");
  try {
    allGames = await invoke("refresh_games");
    filtered = searchQuery.trim()
      ? await invoke("search_games", { query: searchQuery })
      : allGames;
    clearStatus();
  } catch (e) {
    setStatus("error", `Refresh failed: ${e}`);
  }
  updateAll();
}

async function doPlay(gameId) {
  const game = allGames.find(g => g.id === gameId);
  if (!game) return;
  setStatus("loading", `Starting ${game.name}…`);
  try {
    const result = await invoke("play_game", { gameId });
    activeGame  = { id: gameId, name: result.name, cover_url: result.cover_url ?? game.cover_url };
    elapsedSecs = 0;
    startTimer();
    clearStatus();
  } catch (e) {
    setStatus("error", String(e));
  }
  updateAll();
}

async function doStop() {
  try {
    await invoke("stop_game");
    activeGame = null;
    stopTimer();
    clearStatus();
  } catch (e) {
    setStatus("error", String(e));
  }
  updateAll();
}

async function pollActive() {
  if (settingsOpen) return;
  try {
    const active = await invoke("get_active");
    if (!active && activeGame) {
      activeGame = null;
      stopTimer();
      setStatus("error", "Game process stopped unexpectedly");
      updateAll();
    }
  } catch {}
}

// ── Timer ─────────────────────────────────────────────────────────────────────

function startTimer() {
  stopTimer();
  elapsedSecs = 0;
  elapsedTimer = setInterval(() => {
    elapsedSecs++;
    if (!settings.showElapsed) return;
    const fmt = formatElapsed(elapsedSecs);
    const el  = document.getElementById("elapsed-label");
    const fe  = document.getElementById("footer-elapsed-val");
    if (el) el.textContent = `Running ${fmt}`;
    if (fe) fe.textContent = fmt;
  }, 1000);
}

function stopTimer() {
  if (elapsedTimer) { clearInterval(elapsedTimer); elapsedTimer = null; }
}

function formatElapsed(secs) {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  if (h > 0) return `${h}h ${String(m).padStart(2,"0")}m ${String(s).padStart(2,"0")}s`;
  return `${String(m).padStart(2,"0")}m ${String(s).padStart(2,"0")}s`;
}

// ── Status ────────────────────────────────────────────────────────────────────

function setStatus(type, msg) {
  const bar = document.getElementById("status-bar");
  if (!bar) return;
  bar.className = `status-bar ${type}`;
  bar.style.display = "flex";
  bar.innerHTML = type === "loading"
    ? `<span class="spinner"></span>${msg}`
    : msg;
}

function clearStatus() {
  const bar = document.getElementById("status-bar");
  if (bar) { bar.style.display = "none"; bar.textContent = ""; }
}

// ── Utils ─────────────────────────────────────────────────────────────────────

function esc(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

// ── Boot ──────────────────────────────────────────────────────────────────────

buildShell();
getCurrentWindow().show();
init();
