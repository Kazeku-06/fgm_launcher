import { invoke } from "@tauri-apps/api/core";

// ── State ─────────────────────────────────────────────────────────────────────

let allGames     = [];
let filtered     = [];
let activeGame   = null;
let searchQuery  = "";
let elapsedTimer = null;
let elapsedSecs  = 0;

// ── DOM ───────────────────────────────────────────────────────────────────────

const app = document.getElementById("app");

function render() {
  app.innerHTML = `
    <!-- Header -->
    <header class="header">
      <div class="logo">
        FGM <span class="logo-dot"></span>
        ${activeGame ? `<span class="live-badge"><span class="live-badge-dot"></span>LIVE</span>` : ""}
      </div>
      <div class="header-right">
        <button class="icon-btn" id="btn-refresh" title="Refresh game list">↺</button>
        <button class="icon-btn" id="btn-settings" title="Settings">⚙</button>
      </div>
    </header>

    <!-- Active game banner -->
    ${activeGame ? `
    <div class="active-banner">
      <div class="active-banner-dot"></div>
      <div class="active-banner-info">
        <div class="active-banner-name">${esc(activeGame.name)}</div>
        <div class="active-banner-elapsed" id="elapsed-label">Running ${formatElapsed(elapsedSecs)}</div>
      </div>
      <button class="btn-stop" id="btn-stop">■ Stop</button>
    </div>` : ""}

    <!-- Status -->
    <div class="status-bar info" id="status-bar"></div>

    <!-- Search -->
    <div class="search-wrap">
      <div class="search-box">
        <span class="search-icon">🔍</span>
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
    <div class="search-meta" id="game-count">${filtered.length} games</div>

    <!-- Game list -->
    <div class="game-list" id="game-list">
      ${renderGameList()}
    </div>
  `;

  bindEvents();
}

function renderGameList() {
  if (filtered.length === 0) {
    return `<div class="game-list-empty">No games found</div>`;
  }

  return filtered.map(g => {
    const isActive = activeGame && activeGame.id === g.id;
    const cover = g.cover_url
      ? `<img src="${g.cover_url}" alt="" loading="lazy" onerror="this.style.display='none';this.parentElement.textContent='${esc(g.name[0] || "?")}'" />`
      : esc((g.name[0] || "?").toUpperCase());

    return `
      <div class="game-row ${isActive ? "active" : ""}" data-id="${g.id}">
        <div class="game-cover">${cover}</div>
        <div class="game-info">
          <div class="game-row-name">${esc(g.name)}</div>
          ${g.exe ? `<div class="game-row-exe">${esc(g.exe)}</div>` : ""}
        </div>
        ${isActive
          ? `<span class="playing-label">● Playing</span>`
          : `<button class="btn-play" data-id="${g.id}">▶ Play</button>`
        }
      </div>`;
  }).join("");
}

// ── Event binding ─────────────────────────────────────────────────────────────

function bindEvents() {
  // Search
  const input = document.getElementById("search-input");
  if (input) {
    input.focus();
    input.addEventListener("input", (e) => {
      searchQuery = e.target.value;
      doSearch();
    });
    // Restore cursor position
    input.setSelectionRange(searchQuery.length, searchQuery.length);
  }

  // Refresh
  document.getElementById("btn-refresh")?.addEventListener("click", doRefresh);

  // Stop
  document.getElementById("btn-stop")?.addEventListener("click", doStop);

  // Play buttons + row click
  document.getElementById("game-list")?.addEventListener("click", (e) => {
    const btn = e.target.closest(".btn-play");
    if (btn) { doPlay(btn.dataset.id); return; }
  });
}

// ── Actions ───────────────────────────────────────────────────────────────────

async function init() {
  setStatus("loading", "Loading game library…");
  try {
    allGames = await invoke("load_games");
    filtered = allGames;
    if (allGames.length === 0) {
      setStatus("error", "No games loaded — check internet connection");
    } else {
      clearStatus();
    }
    render();
  } catch (e) {
    console.error("load_games failed:", e);
    setStatus("error", `Failed to load: ${e}`);
    render();
  }

  // Poll active game every 2s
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
  // Update list without full re-render to preserve scroll
  const list = document.getElementById("game-list");
  const count = document.getElementById("game-count");
  if (list) list.innerHTML = renderGameList();
  if (count) count.textContent = `${filtered.length} games`;
  bindListEvents();
}

function bindListEvents() {
  document.getElementById("game-list")?.addEventListener("click", (e) => {
    const btn = e.target.closest(".btn-play");
    if (btn) doPlay(btn.dataset.id);
  });
}

async function doRefresh() {
  setStatus("loading", "Refreshing game list…");
  try {
    allGames = await invoke("refresh_games");
    filtered = searchQuery ? await invoke("search_games", { query: searchQuery }) : allGames;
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
    activeGame  = { id: gameId, name: result.name };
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
  try {
    const active = await invoke("get_active");
    if (!active && activeGame) {
      // Process died unexpectedly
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
    const el = document.getElementById("elapsed-label");
    if (el) el.textContent = `Running ${formatElapsed(elapsedSecs)}`;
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
  bar.style.display = "block";
  if (type === "loading") {
    bar.innerHTML = `<span class="spinner"></span>${msg}`;
  } else {
    bar.textContent = msg;
  }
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
    .replace(/"/g, "&quot;");
}

// ── Boot ──────────────────────────────────────────────────────────────────────

render();
init();
