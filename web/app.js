/* FoxContext — UI control layer.
   Desktop app: calls Tauri commands via window.__TAURI__.
   Browser mode: works offline with demo data for UI verification.
   Zero telemetry: no data ever leaves the machine. */

(function () {
  "use strict";

  const $ = (id) => document.getElementById(id);
  const isTauri = !!(
    window.__TAURI__ &&
    window.__TAURI__.core &&
    typeof window.__TAURI__.core.invoke === "function"
  );
  const invoke = isTauri
    ? (cmd, args) => window.__TAURI__.core.invoke(cmd, args || {})
    : () => Promise.reject(new Error("browser-mode"));

  let mcpRunning = false;
  let servers = [];
  let history = [];
  let searchResults = [];

  /* ---------- helpers ---------- */

  function toast(msg, kind) {
    const el = $("toast");
    el.textContent = msg;
    el.dataset.kind = kind || "info";
    el.hidden = false;
    clearTimeout(toast.timer);
    toast.timer = setTimeout(() => { el.hidden = true; }, 3600);
  }

  function esc(s) {
    return String(s == null ? "" : s);
  }

  function clockTick() {
    const d = new Date();
    $("clock").textContent = d.toLocaleTimeString("en-GB", { hour12: false });
  }

  /* ---------- navigation ---------- */

  function showScreen(name) {
    document.querySelectorAll(".screen").forEach((s) => s.classList.remove("is-active"));
    const target = $("screen-" + name);
    if (target) target.classList.add("is-active");
    document.querySelectorAll(".nav-item[data-screen]").forEach((b) => {
      b.classList.toggle("is-active", b.dataset.screen === name);
    });
    if (name === "history") loadHistory();
    if (name === "servers") refreshServers();
  }

  document.querySelectorAll(".nav-item[data-screen]").forEach((btn) => {
    btn.addEventListener("click", () => showScreen(btn.dataset.screen));
  });

  /* ---------- MCP servers ---------- */

  async function refreshServers() {
    try {
      const tools = await invoke("list_mcp_servers");
      const body = $("serversBody");
      body.textContent = "";
      if (!tools.length) {
        const tr = document.createElement("tr");
        const td = document.createElement("td");
        td.colSpan = 3;
        td.className = "empty";
        td.textContent = "MCP server not running. Click Start to begin.";
        tr.appendChild(td);
        body.appendChild(tr);
      } else {
        tools.forEach((t) => {
          const tr = document.createElement("tr");
          tr.appendChild(document.createElement("td")).textContent = t;
          tr.appendChild(document.createElement("td")).textContent = "Local desktop resource";
          tr.appendChild(document.createElement("td")).appendChild(
            document.createElement("span")
          ).className = "chip chip-clean";
          tr.lastChild.textContent = "active";
          body.appendChild(tr);
        });
      }
      $("serverMeta").textContent = isTauri
        ? "live · " + new Date().toLocaleTimeString("en-GB")
        : "demo · browser mode";
      $("navServerCount").textContent = tools.length;
      $("mcpPill").dataset.status = mcpRunning ? "running" : "stopped";
      $("mcpPill").textContent = mcpRunning ? "● MCP: RUNNING" : "● MCP: STOPPED";
    } catch (e) {
      toast("MCP status unavailable: " + e, "error");
    }
  }

  $("startMcpBtn").addEventListener("click", async () => {
    if (mcpRunning) {
      try {
        await invoke("stop_mcp_server");
        mcpRunning = false;
        toast("MCP server stopped", "info");
      } catch (e) {
        toast("Stop failed: " + e, "error");
      }
    } else {
      try {
        await invoke("start_mcp_server");
        mcpRunning = true;
        toast("MCP server started — AI agents can connect", "ok");
      } catch (e) {
        toast("Start failed: " + e, "error");
      }
    }
    refreshServers();
  });

  $("refreshServersBtn").addEventListener("click", refreshServers);

  /* ---------- context search ---------- */

  $("doSearch").addEventListener("click", async () => {
    const query = $("searchQuery").value.trim();
    if (!query) {
      toast("Enter a search query", "warn");
      return;
    }
    try {
      const results = await invoke("search_context", { query });
      const container = $("searchResults");
      container.textContent = "";
      if (!results.length) {
        container.appendChild(document.createElement("p")).className = "empty";
        container.lastChild.textContent = "No results found.";
      } else {
        results.forEach((r) => {
          const card = document.createElement("div");
          card.className = "search-result";
          card.innerHTML = `
            <div class="result-title">${esc(r.title)}</div>
            <div class="result-type">${esc(r.type)}</div>
            <div class="result-path">${esc(r.path || "—")}</div>
            <div class="result-content">${esc(r.content).slice(0, 200)}…</div>
          `;
          container.appendChild(card);
        });
      }
      $("navHistoryCount").textContent = results.length;
    } catch (e) {
      toast("Search failed: " + e, "error");
    }
  });

  /* ---------- history ---------- */

  async function loadHistory() {
    try {
      const entries = await invoke("get_context_history");
      const body = $("historyBody");
      body.textContent = "";
      if (!entries.length) {
        const tr = document.createElement("tr");
        const td = document.createElement("td");
        td.colSpan = 4;
        td.className = "empty";
        td.textContent = "No history entries yet.";
        tr.appendChild(td);
        body.appendChild(tr);
      } else {
        entries.forEach((e) => {
          const tr = document.createElement("tr");
          tr.appendChild(document.createElement("td")).appendChild(
            document.createElement("span")
          ).className = "mono";
          tr.lastChild.textContent = (e.created_at || "").replace("T", " ").slice(0, 16);
          tr.appendChild(document.createElement("td")).textContent = esc(e.type);
          tr.appendChild(document.createElement("td")).textContent = esc(e.title);
          tr.appendChild(document.createElement("td")).appendChild(
            document.createElement("span")
          ).className = "mono";
          tr.lastChild.textContent = esc(e.path || "—");
          body.appendChild(tr);
        });
      }
      $("historyMeta").textContent = entries.length + " entries";
      $("navHistoryCount").textContent = entries.length;
    } catch (e) {
      toast("History unavailable: " + e, "error");
    }
  }

  /* ---------- settings ---------- */

  $("saveSettings").addEventListener("click", async () => {
    const settings = {
      ollama_url: $("setOllamaUrl").value,
      ollama_model: $("setOllamaModel").value,
      watch_dirs: $("setWatchDirs").value.split(",").map(s => s.trim()).filter(Boolean),
      exclude_dirs: $("setExcludeDirs").value.split(",").map(s => s.trim()).filter(Boolean),
      telemetry_enabled: false,
    };
    try {
      await invoke("save_settings", settings);
      toast("Settings saved locally", "ok");
    } catch (e) {
      toast("Save failed: " + e, "error");
    }
  });

  /* ---------- stats ---------- */

  async function loadStats() {
    try {
      const [count, types] = await invoke("get_stats");
      const statEl = document.createElement("div");
      statEl.textContent = count + " entries · " + types + " types";
    } catch (e) {
      // stats optional
    }
  }

  /* ---------- init ---------- */

  async function init() {
    clockTick();
    setInterval(clockTick, 1000);
    await refreshServers();
    await loadHistory();
    await loadStats();
  }

  init();
})();