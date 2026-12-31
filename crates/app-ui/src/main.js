import { invoke } from "@tauri-apps/api/core";

// ── State ─────────────────────────────────────────────────────────────────────

let allGames     = [];
let filtered     = [];
let activeGame   = null;  // { id, name, cover_url }
let searchQuery  = "";
let elapsedTimer = null;
let elapsedSecs  = 0;
let settingsOpen = false;

// Settings state (persisted via Tauri later; in-memory for now)
const settings = {
  launchOnStartup:  false,
  minimizeToTray:   true,
  showElapsed:      true,
  showExe:          true,
};

// ── Render ────────────────────────────────────────────────────────────────────

const app = document.getElementById("app");

function render() {
  app.innerHTML = `
    <!-- Titlebar -->
    <div class="titlebar">
      <div class="tb-btn tb-close"></div>
      <div class="tb-btn tb-min"></div>
      <div class="tb-btn tb-max"></div>
      <div class="titlebar-title">FGM Launcher</div>
    </div>

    <!-- Header -->
    <div class="header">
      <div class="logo">
        FGM <span class="logo-dot"></span>
        ${activeGame ? `<span class="live-badge"><span class="live-dot"></span>LIVE</span>` : ""}
      </div>
      <div class="header-actions">
        <button class="icon-btn" id="btn-refresh" title="Refresh game list">
          <svg viewBox="0 0 15 15" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
            <path d="M1.5 7.5A6 6 0 1 0 3 3.5"/><path d="M1 1.5v2.5h2.5"/>
          </svg>
        </button>
        <button class="icon-btn" id="btn-settings" title="Settings">
          <svg viewBox="0 0 15 15" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="7.5" cy="7.5" r="1.5"/>
            <path d="M7.5 2v1M7.5 12v1M2 7.5h1M12 7.5h1M3.4 3.4l.7.7M10.9 10.9l.7.7M3.4 11.6l.7-.7M10.9 4.1l.7-.7"/>
          </svg>
        </button>
      </div>
    </div>

    <!-- Active banner -->
    ${activeGame ? `
    <div class="active-banner">
      <div class="banner-cover">
        ${activeGame.cover_url
          ? `<img src="${esc(activeGame.cover_url)}" alt="" onerror="this.style.display='none';this.parentElement.textContent='${esc((activeGame.name[0]||"?").toUpperCase())}'" />`
          : esc((activeGame.name[0] || "?").toUpperCase())
        }
      </div>
      <div class="banner-info">
        <div class="banner-name">${esc(activeGame.name)}</div>
        <div class="banner-elapsed" id="elapsed-label">Running ${formatElapsed(elapsedSecs)}</div>
      </div>
      <button class="btn-stop" id="btn-stop">
        <svg viewBox="0 0 10 10" fill="currentColor"><rect x="1.5" y="1.5" width="7" height="7" rx="1"/></svg>
        Stop
      </button>
    </div>` : ""}

    <!-- Status -->
    <div class="status-bar" id="status-bar"></div>

    <!-- Search -->
    <div class="search-section">
      <div class="search-box">
        <span class="search-icon">
          <svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
            <circle cx="6" cy="6" r="4.5"/><path d="M9.5 9.5L13 13"/>
          </svg>
        </span>
        <input
          class="search-input"
          id="search-input"
          type="text"
          placeholder="Search 2000+ games…"
          value="${esc(searchQuery)}"
          autocomplete="off"
          spellcheck="false"
        />
      </div>
    </div>
    <div class="search-meta">
      <span>${filtered.length} games</span>
    </div>
    <div class="divider"></div>

    <!-- Game list -->
    <div class="game-list" id="game-list">
      ${renderGameList()}
    </div>

    <!-- Footer -->
    <div class="footer">
      ${activeGame ? `
      <span class="footer-stat">
        <svg viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round">
          <circle cx="5" cy="5" r="3.5"/><path d="M5 3v2l1 1"/>
        </svg>
        <span id="footer-elapsed">${formatElapsed(elapsedSecs)}</span>
      </span>
      <div class="footer-sep"></div>` : ""}
      <span class="footer-stat">
        <svg viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round">
          <rect x="1" y="1" width="8" height="8" rx="1.5"/><path d="M3 5h4M5 3v4"/>
        </svg>
        ${allGames.length} games
      </span>
      <span class="footer-version">v0.3.0</span>
    </div>

    <!-- Settings panel -->
    <div class="settings-panel ${settingsOpen ? "open" : ""}" id="settings-panel">
      <div class="settings-header">
        <button class="settings-back" id="btn-back">
          <svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path d="M9 2L4 7l5 5"/>
          </svg>
        </button>
        <span class="settings-title">Settings</span>
      </div>
      <div class="settings-body">
        <div class="settings-section-label">General</div>
        <div class="settings-row">
          <div>
            <div class="settings-row-label">Launch on startup</div>
            <div class="settings-row-desc">Start FGM Launcher when Windows starts</div>
          </div>
          <div class="toggle ${settings.launchOnStartup ? "on" : ""}" data-setting="launchOnStartup"></div>
        </div>
        <div class="settings-row">
          <div>
            <div class="settings-row-label">Minimize to tray</div>
            <div class="settings-row-desc">Hide to system tray when closed</div>
          </div>
          <div class="toggle ${settings.minimizeToTray ? "on" : ""}" data-setting="minimizeToTray"></div>
        </div>

        <div class="settings-section-label">Display</div>
        <div class="settings-row">
          <div>
            <div class="settings-row-label">Show elapsed time</div>
            <div class="settings-row-desc">Show timer in the active game banner</div>
          </div>
          <div class="toggle ${settings.showElapsed ? "on" : ""}" data-setting="showElapsed"></div>
        </div>
        <div class="settings-row">
          <div>
            <div class="settings-row-label">Show executable name</div>
            <div class="settings-row-desc">Show .exe name under game titles</div>
          </div>
          <div class="toggle ${settings.showExe ? "on" : ""}" data-setting="showExe"></div>
        </div>

        <div class="settings-section-label">Game List</div>
        <div class="settings-row">
          <div>
            <div class="settings-row-label">Cache</div>
            <div class="settings-row-desc">Refreshed every 6 hours automatically</div>
          </div>
          <button class="settings-refresh-btn" id="btn-force-refresh">Refresh now</button>
        </div>
      </div>
      <div class="settings-footer">
        <div class="settings-version">FGM Launcher v0.3.0 · GPL-3.0</div>
      </div>
    </div>
  `;

  bindEvents();
}

// ── Game list renderer ────────────────────────────────────────────────────────

function renderGameList() {
  if (filtered.length === 0) {
    return `<div class="game-list-empty">No games found</div>`;
  }

  return filtered.map(g => {
    const isActive = activeGame && activeGame.id === g.id;
    const coverHtml = g.cover_url
      ? `<img src="${esc(g.cover_url)}" alt="" loading="lazy"
           onerror="this.style.display='none';this.parentElement.textContent='${esc((g.name[0]||"?").toUpperCase())}'" />`
      : esc((g.name[0] || "?").toUpperCase());

    const actionHtml = isActive
      ? `<span class="playing-label"><span class="playing-dot"></span>Playing</span>`
      : `<button class="btn-play" data-id="${esc(g.id)}">
           <svg viewBox="0 0 9 10" fill="currentColor"><path d="M1 1l7 4-7 4V1z"/></svg>
           Play
         </button>`;

    return `
      <div class="game-row ${isActive ? "active" : ""}" data-id="${esc(g.id)}">
        <div class="game-cover">${coverHtml}</div>
        <div class="game-info">
          <div class="game-name">${esc(g.name)}</div>
          ${settings.showExe && g.exe ? `<div class="game-exe">${esc(g.exe)}</div>` : ""}
        </div>
        ${actionHtml}
      </div>`;
  }).join("");
}

// ── Event binding ─────────────────────────────────────────────────────────────

function bindEvents() {
  // Search input
  const input = document.getElementById("search-input");
  if (input) {
    input.focus();
    input.addEventListener("input", (e) => {
      searchQuery = e.target.value;
      doSearch();
    });
    input.setSelectionRange(searchQuery.length, searchQuery.length);
  }

  // Header buttons
  document.getElementById("btn-refresh")?.addEventListener("click", doRefresh);
  document.getElementById("btn-settings")?.addEventListener("click", () => {
    settingsOpen = true;
    render();
  });

  // Titlebar window controls
  document.querySelector(".tb-close")?.addEventListener("click", () => invoke("window_close"));
  document.querySelector(".tb-min")?.addEventListener("click", () => invoke("window_minimize"));
  document.querySelector(".tb-max")?.addEventListener("click", () => {/* maximize optional */});

  // Active banner stop
  document.getElementById("btn-stop")?.addEventListener("click", doStop);

  // Game list play buttons
  document.getElementById("game-list")?.addEventListener("click", (e) => {
    const btn = e.target.closest(".btn-play");
    if (btn) doPlay(btn.dataset.id);
  });

  // Settings back
  document.getElementById("btn-back")?.addEventListener("click", () => {
    settingsOpen = false;
    render();
  });

  // Settings force refresh
  document.getElementById("btn-force-refresh")?.addEventListener("click", async () => {
    settingsOpen = false;
    await doRefresh();
  });

  // Toggle switches
  document.querySelectorAll(".toggle[data-setting]").forEach(el => {
    el.addEventListener("click", () => {
      const key = el.dataset.setting;
      settings[key] = !settings[key];
      el.classList.toggle("on", settings[key]);
    });
  });
}

// ── Actions ───────────────────────────────────────────────────────────────────

async function init() {
  setStatus("loading", "Loading game library…");
  try {
    allGames = await invoke("load_games");
    filtered = allGames;
    clearStatus();
    render();
  } catch (e) {
    console.error("load_games failed:", e);
    setStatus("error", `Failed to load: ${e}`);
    render();
  }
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

  // Update list + meta without full re-render (preserves scroll)
  const list  = document.getElementById("game-list");
  const meta  = document.querySelector(".search-meta span");
  if (list) list.innerHTML = renderGameList();
  if (meta) meta.textContent = `${filtered.length} games`;

  // Re-bind play events after partial update
  document.getElementById("game-list")?.addEventListener("click", (e) => {
    const btn = e.target.closest(".btn-play");
    if (btn) doPlay(btn.dataset.id);
  });
}

async function doRefresh() {
  setStatus("loading", "Refreshing game list…");
  try {
    allGames = await invoke("refresh_games");
    filtered = searchQuery.trim()
      ? await invoke("search_games", { query: searchQuery })
      : allGames;
    clearStatus();
    render();
  } catch (e) {
    setStatus("error", `Refresh failed: ${e}`);
  }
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
    render();
  } catch (e) {
    setStatus("error", String(e));
    render();
  }
}

async function doStop() {
  try {
    await invoke("stop_game");
    activeGame = null;
    stopTimer();
    clearStatus();
    render();
  } catch (e) {
    setStatus("error", String(e));
  }
}

async function pollActive() {
  if (settingsOpen) return;
  try {
    const active = await invoke("get_active");
    if (!active && activeGame) {
      activeGame = null;
      stopTimer();
      setStatus("error", "Game process stopped unexpectedly");
      render();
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
    const el = document.getElementById("elapsed-label");
    const fe = document.getElementById("footer-elapsed");
    const fmt = formatElapsed(elapsedSecs);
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
  bar.style.display = type === "loading" ? "flex" : "block";
  bar.innerHTML = type === "loading"
    ? `<span class="spinner"></span>${msg}`
    : msg;
}

function clearStatus() {
  const bar = document.getElementById("status-bar");
  if (bar) { bar.style.display = "none"; bar.textContent = ""; bar.className = "status-bar"; }
}

// ── Utils ─────────────────────────────────────────────────────────────────────

function esc(str) {
  return String(str ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

// ── Boot ──────────────────────────────────────────────────────────────────────

render();
init();
