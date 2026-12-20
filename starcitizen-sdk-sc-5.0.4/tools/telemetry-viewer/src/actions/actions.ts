// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { invoke } from "@tauri-apps/api/core";
import { telemetryStore } from "../stores/telemetry";
import { AUTH_ERROR_MESSAGE } from "../passphrase";
import type { ConnectionStatus } from "../stores/telemetry";
import type { RpcError, TriggerableAction, TriggerResult, TriggerStatus } from "../types";

/**
 * Actions tab — a testing console for the GameTelemetryService trigger RPCs.
 *
 * The action list is *discovered*, never hardcoded: we call
 * `list_triggerable_actions` on connect and on manual refresh, and render one
 * "Trigger" button per returned action_name. Each `trigger_game_action` is a
 * single press-pulse (press now, auto-release next frame) — one tap, not a
 * hold/toggle. The server debounces repeats of the same action (~200ms) and
 * reports context via status codes rather than errors.
 *
 * The button IS the feedback surface: pressing it latches its result state in
 * place (Triggered / Too fast / Not available / …) like a cockpit toggle,
 * then relaxes back to "Trigger". The log keeps the running history.
 */

// Per-status presentation. Keys mirror the backend's lowercased status strings.
const STATUS_META: Record<TriggerStatus, { label: string; cls: string }> = {
  ok:             { label: "Triggered",     cls: "ok" },
  rate_limited:   { label: "Too fast",      cls: "rate" },
  map_inactive:   { label: "Not available", cls: "inactive" },
  unknown_action: { label: "Not allowed",   cls: "unknown" },
  failed:         { label: "Failed",        cls: "failed" },
  // The viewer never sends hold_ms, so the server should not return this.
  hold_not_allowed: { label: "Hold not allowed", cls: "unknown" },
  // The game is blocking the action right now (cutscene, menu, pilot incapacitated).
  filtered:       { label: "Blocked",       cls: "inactive" },
  unspecified:    { label: "Unknown",       cls: "unspecified" },
};
const RESULT_CLASSES = ["ok", "rate", "inactive", "unknown", "failed", "unspecified", "error"];

// How long the button holds its result before relaxing back to "Trigger".
// Comfortably past the server's ~200ms debounce, so a rested button also means
// "safe to fire again".
const RESULT_HOLD_MS = 900;
const MAX_LOG_ROWS = 300;

const CHEVRON_SVG = `<svg viewBox="0 0 24 24"><polyline points="9 6 15 12 9 18"/></svg>`;
const SEARCH_SVG = `<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>`;
const WARN_SVG = `<svg viewBox="0 0 24 24"><path d="M12 3 22 20H2Z"/><line x1="12" y1="9" x2="12" y2="14"/><line x1="12" y1="17" x2="12" y2="17.01"/></svg>`;

// ── RPC failure presentation ──────────────────────────────────────────────
//
// The allowlist RPC is the Actions tab's whole reason to exist, so a failure is
// a first-class state, not a one-line "oops": we show the gRPC status verbatim
// (a dev debugging the server side needs the exact code) plus a plain-language
// reading of what that code means here, and a way to retry without reconnecting.

/** What a given gRPC status usually means for *this* call. */
const CODE_HINTS: Record<string, string> = {
  Local:
    "The call never left the viewer — there is no active connection to a game client.",
  Unimplemented:
    "The game client is serving telemetry but does not expose ListTriggerableActions. Either the running build predates the RPC, or its handler was never registered on the server.",
  Unavailable:
    "The game client dropped the call. Its telemetry server may have shut down or is still starting up.",
  DeadlineExceeded:
    "The game client accepted the call but never answered. Its handler most likely never completed on the main-thread notification queue.",
  Unauthenticated: AUTH_ERROR_MESSAGE,
  PermissionDenied:
    "The game client refused the call. The RPC may be gated behind a cvar or a non-release-only build flag.",
  Cancelled: "The call was cancelled before the game client answered.",
  Internal:
    "The game client hit an internal error serving the call, or the HTTP/2 exchange broke below the gRPC layer.",
  Unknown:
    "The failure happened below the gRPC layer — check the transport detail for the real cause.",
};

/** Normalise whatever `invoke` rejected with into an RpcError. */
function toRpcError(rpc: string, err: unknown): RpcError {
  if (err && typeof err === "object" && "code" in err && "message" in err) {
    return err as RpcError;
  }
  return {
    rpc,
    code: "Local",
    code_num: -1,
    message: err instanceof Error ? err.message : String(err),
    detail: null,
  };
}

function prettyCategory(category: string): string {
  if (!category) return "Uncategorized";
  return category
    .split(/[_\s]+/)
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(" ");
}

function clockStr(d: Date): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
}

export function initActions(container: HTMLElement): void {
  const view = document.createElement("div");
  view.className = "actions-view";

  // ── Toolbar: count · search · refresh ────────────────────────────────────
  const toolbar = document.createElement("div");
  toolbar.className = "actions-toolbar";

  const statusText = document.createElement("span");
  statusText.className = "actions-status-text";
  statusText.textContent = "Not connected";

  const search = document.createElement("div");
  search.className = "actions-search";
  const searchIcon = document.createElement("span");
  searchIcon.className = "actions-search-icon";
  searchIcon.innerHTML = SEARCH_SVG;
  const searchInput = document.createElement("input");
  searchInput.type = "text";
  searchInput.className = "actions-search-input";
  searchInput.placeholder = "Filter actions…";
  searchInput.spellcheck = false;
  searchInput.disabled = true;
  search.appendChild(searchIcon);
  search.appendChild(searchInput);

  const refreshBtn = document.createElement("button");
  refreshBtn.className = "actions-refresh-btn";
  refreshBtn.textContent = "Refresh";
  refreshBtn.disabled = true;

  toolbar.appendChild(statusText);
  toolbar.appendChild(search);
  toolbar.appendChild(refreshBtn);

  // ── Body: palette (left) + log (right) ───────────────────────────────────
  const body = document.createElement("div");
  body.className = "actions-body";

  const palette = document.createElement("div");
  palette.className = "actions-palette";

  const paletteEmpty = document.createElement("div");
  paletteEmpty.className = "actions-empty";
  paletteEmpty.textContent = "Connect to load triggerable actions.";
  palette.appendChild(paletteEmpty);

  const side = document.createElement("div");
  side.className = "actions-side";

  // Log panel
  const logPanel = document.createElement("div");
  logPanel.className = "actions-log";
  const logHeader = document.createElement("div");
  logHeader.className = "actions-panel-title actions-log-header";
  const logTitle = document.createElement("span");
  logTitle.textContent = "Log";
  const logClear = document.createElement("button");
  logClear.className = "actions-log-clear";
  logClear.textContent = "Clear";
  logHeader.appendChild(logTitle);
  logHeader.appendChild(logClear);
  const logList = document.createElement("div");
  logList.className = "actions-log-list";
  const logEmpty = document.createElement("div");
  logEmpty.className = "actions-empty";
  logEmpty.textContent = "No triggers yet.";
  logList.appendChild(logEmpty);
  logPanel.appendChild(logHeader);
  logPanel.appendChild(logList);

  side.appendChild(logPanel);

  body.appendChild(palette);
  body.appendChild(side);

  view.appendChild(toolbar);
  view.appendChild(body);
  container.appendChild(view);

  // ── State ────────────────────────────────────────────────────────────────
  let connected = false;
  let allActions: TriggerableAction[] = []; // last fetched allowlist, unfiltered
  const collapsed = new Set<string>(); // categories the user has folded

  // ── Log ──────────────────────────────────────────────────────────────────
  function appendLog(actionName: string, statusCls: string, statusLabel: string): void {
    if (logEmpty.parentElement) logEmpty.remove();

    const row = document.createElement("div");
    row.className = "actions-log-row";

    const time = document.createElement("span");
    time.className = "actions-log-time";
    time.textContent = clockStr(new Date());

    const name = document.createElement("span");
    name.className = "actions-log-name";
    name.textContent = actionName;

    const badge = document.createElement("span");
    badge.className = `actions-status-badge ${statusCls}`;
    badge.textContent = statusLabel;

    row.appendChild(time);
    row.appendChild(name);
    row.appendChild(badge);
    logList.insertBefore(row, logList.firstChild);

    while (logList.childElementCount > MAX_LOG_ROWS) {
      logList.lastElementChild?.remove();
    }
  }

  logClear.addEventListener("click", () => {
    logList.replaceChildren(logEmpty);
  });

  // ── Trigger a single action — the button shows its own result ─────────────
  async function fire(actionName: string, btn: HTMLButtonElement): Promise<void> {
    if (!connected) return;
    const trimmed = actionName.trim();
    if (!trimmed) return;

    btn.disabled = true;
    btn.classList.remove("result", ...RESULT_CLASSES);
    btn.classList.add("firing");
    btn.textContent = "…";

    let cls = "error";
    let label = "Error";
    let logLabel = "Error";
    try {
      const result = await invoke<TriggerResult>("trigger_game_action", {
        actionName: trimmed,
      });
      const meta = STATUS_META[result.status] ?? STATUS_META.unspecified;
      cls = meta.cls;
      label = meta.label;
      logLabel = result.message ? `${meta.label}: ${result.message}` : meta.label;
    } catch (err) {
      const rpcErr = toRpcError("TriggerGameAction", err);
      console.error("[actions] trigger failed:", rpcErr);
      if (rpcErr.code === "Unauthenticated") telemetryStore.reportUnauthenticated();
      logLabel = `Error: ${rpcErr.code}${rpcErr.message ? ` — ${rpcErr.message}` : ""}`;
    }

    appendLog(trimmed, cls, logLabel);

    btn.classList.remove("firing");
    btn.classList.add("result", cls);
    btn.textContent = label;

    window.setTimeout(() => {
      btn.classList.remove("result", ...RESULT_CLASSES);
      btn.textContent = "Trigger";
      btn.disabled = !connected;
    }, RESULT_HOLD_MS);
  }

  // ── Render the palette from `allActions`, filtered by the search box ──────
  function renderPalette(): void {
    palette.replaceChildren();

    if (allActions.length === 0) {
      const empty = document.createElement("div");
      empty.className = "actions-empty";
      empty.textContent = "No triggerable actions reported.";
      palette.appendChild(empty);
      return;
    }

    const query = searchInput.value.trim().toLowerCase();
    const matches = query
      ? allActions.filter(
          (a) =>
            a.action_name.toLowerCase().includes(query) ||
            a.category.toLowerCase().includes(query),
        )
      : allActions;

    // Reflect the filter in the toolbar count.
    statusText.textContent = query
      ? `${matches.length} / ${allActions.length}`
      : allActions.length === 1
        ? "1 action"
        : `${allActions.length} actions`;

    if (matches.length === 0) {
      const empty = document.createElement("div");
      empty.className = "actions-empty";
      empty.textContent = `No actions match “${searchInput.value.trim()}”.`;
      palette.appendChild(empty);
      return;
    }

    // Group by category, preserving first-seen order.
    const groups = new Map<string, TriggerableAction[]>();
    for (const a of matches) {
      const key = a.category || "";
      const list = groups.get(key) ?? [];
      list.push(a);
      groups.set(key, list);
    }

    for (const [category, list] of groups) {
      const group = document.createElement("div");
      group.className = "actions-group";
      // A filter reveals matches, so honour saved collapse state only when idle.
      if (!query && collapsed.has(category)) group.classList.add("collapsed");

      const header = document.createElement("button");
      header.className = "actions-group-header";
      const chevron = document.createElement("span");
      chevron.className = "actions-group-chevron";
      chevron.innerHTML = CHEVRON_SVG;
      const catName = document.createElement("span");
      catName.className = "actions-group-name";
      catName.textContent = prettyCategory(category);
      const catCount = document.createElement("span");
      catCount.className = "actions-group-count";
      catCount.textContent = String(list.length);
      header.appendChild(chevron);
      header.appendChild(catName);
      header.appendChild(catCount);
      group.appendChild(header);

      const grid = document.createElement("div");
      grid.className = "actions-group-grid";

      for (const a of list) {
        const card = document.createElement("div");
        card.className = "action-card";

        const name = document.createElement("span");
        name.className = "action-card-name";
        name.textContent = a.action_name;
        name.title = a.action_name;

        const trigger = document.createElement("button");
        trigger.className = "actions-trigger-btn";
        trigger.textContent = "Trigger";

        card.appendChild(name);
        card.appendChild(trigger);
        grid.appendChild(card);

        trigger.addEventListener("click", () => fire(a.action_name, trigger));
      }

      group.appendChild(grid);
      palette.appendChild(group);

      header.addEventListener("click", () => {
        const nowCollapsed = group.classList.toggle("collapsed");
        if (nowCollapsed) collapsed.add(category);
        else collapsed.delete(category);
      });
    }
  }

  // ── Failure state ────────────────────────────────────────────────────────
  function renderError(err: RpcError): void {
    palette.replaceChildren();

    const panel = document.createElement("div");
    panel.className = "actions-error";

    // Head: icon · headline · status badge
    const head = document.createElement("div");
    head.className = "actions-error-head";
    const icon = document.createElement("span");
    icon.className = "actions-error-icon";
    icon.innerHTML = WARN_SVG;
    const title = document.createElement("span");
    title.className = "actions-error-title";
    title.textContent = "Action map unavailable";
    const badge = document.createElement("span");
    badge.className = "actions-error-code";
    badge.textContent = err.code_num >= 0 ? `${err.code} · ${err.code_num}` : err.code;
    head.append(icon, title, badge);

    const hint = document.createElement("p");
    hint.className = "actions-error-hint";
    hint.textContent =
      CODE_HINTS[err.code] ?? `The ${err.rpc} call failed with gRPC status ${err.code}.`;

    panel.append(head, hint);

    // Verbatim wire response — the part a dev debugging the server needs.
    const detailLines = [`rpc     ${err.rpc}`, `status  ${err.code} (${err.code_num})`];
    detailLines.push(`message ${err.message ? err.message : "<empty>"}`);
    if (err.detail) detailLines.push(`cause   ${err.detail}`);
    const raw = detailLines.join("\n");

    const detailHead = document.createElement("div");
    detailHead.className = "actions-error-detail-head";
    const detailLabel = document.createElement("span");
    detailLabel.textContent = "Server response";
    const copyBtn = document.createElement("button");
    copyBtn.className = "actions-error-copy";
    copyBtn.textContent = "Copy";
    copyBtn.addEventListener("click", () => {
      navigator.clipboard
        .writeText(raw)
        .then(() => {
          copyBtn.textContent = "Copied";
          window.setTimeout(() => (copyBtn.textContent = "Copy"), 1200);
        })
        .catch(() => (copyBtn.textContent = "Copy failed"));
    });
    detailHead.append(detailLabel, copyBtn);

    const pre = document.createElement("pre");
    pre.className = "actions-error-detail";
    pre.textContent = raw;

    // Label and block travel together, tighter than the panel's own rhythm.
    const detailBlock = document.createElement("div");
    detailBlock.className = "actions-error-detail-block";
    detailBlock.append(detailHead, pre);

    const retry = document.createElement("button");
    retry.className = "actions-error-retry";
    retry.textContent = "Retry";
    retry.addEventListener("click", () => loadActions());

    panel.append(detailBlock, retry);
    palette.appendChild(panel);
  }

  // ── Fetch the allowlist ──────────────────────────────────────────────────
  async function loadActions(): Promise<void> {
    if (!connected) return;
    statusText.textContent = "Loading…";
    refreshBtn.disabled = true;
    try {
      allActions = await invoke<TriggerableAction[]>("list_triggerable_actions");
      renderPalette(); // sets the count, honouring any active filter
    } catch (err) {
      const rpcErr = toRpcError("ListTriggerableActions", err);
      console.error("[actions] list failed:", rpcErr);
      if (rpcErr.code === "Unauthenticated") telemetryStore.reportUnauthenticated();
      allActions = [];
      renderError(rpcErr);
      statusText.textContent = "Load failed";
    } finally {
      refreshBtn.disabled = !connected;
      // Nothing to filter when the load failed or came back empty.
      searchInput.disabled = !connected || allActions.length === 0;
    }
  }

  // ── Connection-driven enable/disable ─────────────────────────────────────
  function applyConnection(state: ConnectionStatus): void {
    connected = state.state === "connected";
    refreshBtn.disabled = !connected;
    searchInput.disabled = !connected;
    view.classList.toggle("disconnected", !connected);

    if (connected) {
      loadActions();
    } else {
      allActions = [];
      statusText.textContent = "Not connected";
      palette.replaceChildren(paletteEmpty);
    }
  }

  refreshBtn.addEventListener("click", () => loadActions());
  searchInput.addEventListener("input", () => renderPalette());

  telemetryStore.onStatus(applyConnection);
  applyConnection(telemetryStore.status);
}
