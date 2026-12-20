// Notes and checklists, and manual timers (refinery jobs: the game logs nothing about them).
// Kept in the app's own store file; edited in interact mode.

import { load, type Store } from "@tauri-apps/plugin-store";

const STORE_FILE = "notes.json";

export interface NoteItem {
  id: number;
  text: string;
  done: boolean;
}

export interface Timer {
  id: number;
  label: string;
  /** Unix ms. */
  endsAt: number;
}

/** `"4h 12m"`, `"35m"`, `"1:20"` (h:mm), `"90"` (minutes) → milliseconds, or null. */
export function parseDuration(text: string): number | null {
  const t = text.trim().toLowerCase();
  if (!t) return null;
  const clock = /^(\d+):(\d{1,2})$/.exec(t);
  if (clock) return (Number(clock[1]) * 60 + Number(clock[2])) * 60_000;
  if (/^\d+(\.\d+)?$/.test(t)) return Number(t) * 60_000;
  let ms = 0;
  let matched = "";
  for (const m of t.matchAll(/(\d+(?:\.\d+)?)\s*(hours?|hrs|hr|h|minutes?|mins|min|m|seconds?|secs|sec|s)/g)) {
    const n = Number(m[1]);
    const unit = m[2][0];
    ms += n * (unit === "h" ? 3_600_000 : unit === "m" ? 60_000 : 1000);
    matched += m[0];
  }
  return ms > 0 && matched.replace(/\s/g, "").length === t.replace(/\s/g, "").length ? ms : null;
}

/** Time left as `1:02:03` or `12:34`. */
export function countdown(ms: number): string {
  const total = Math.max(0, Math.ceil(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = String(total % 60).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${s}` : `${m}:${s}`;
}

/** The next item to tick: the first one not done. */
export function nextUnticked(items: NoteItem[]): NoteItem | undefined {
  return items.find((i) => !i.done);
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export class Notes {
  private store: Store | null = null;
  private items: NoteItem[] = [];
  private timers: Timer[] = [];
  private nextId = 1;
  private timerKey = "";

  async load(): Promise<void> {
    try {
      this.store = await load(STORE_FILE);
      this.items = (await this.store.get<NoteItem[]>("items")) ?? [];
      this.timers = (await this.store.get<Timer[]>("timers")) ?? [];
    } catch (err) {
      console.error("[notes] could not load", err);
    }
    this.nextId = Math.max(0, ...this.items.map((i) => i.id), ...this.timers.map((t) => t.id)) + 1;
    this.wire();
    this.renderNotes();
  }

  private async save() {
    try {
      await this.store?.set("items", this.items);
      await this.store?.set("timers", this.timers);
      await this.store?.save();
    } catch (err) {
      console.error("[notes] could not save", err);
    }
  }

  private wire() {
    $<HTMLFormElement>("note-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const input = $<HTMLInputElement>("note-input");
      const text = input.value.trim();
      if (!text) return;
      this.items.push({ id: this.nextId++, text, done: false });
      input.value = "";
      this.changed();
    });
    $("note-clear").addEventListener("click", () => {
      this.items = this.items.filter((i) => !i.done);
      this.changed();
    });
    $<HTMLFormElement>("timer-form").addEventListener("submit", (e) => {
      e.preventDefault();
      const label = $<HTMLInputElement>("timer-label");
      const length = $<HTMLInputElement>("timer-length");
      const ms = parseDuration(length.value);
      length.classList.toggle("bad", ms == null);
      if (ms == null) return;
      this.timers.push({ id: this.nextId++, label: label.value.trim() || "Refinery job", endsAt: Date.now() + ms });
      label.value = "";
      length.value = "";
      this.timerKey = "";
      void this.save();
    });
  }

  private changed() {
    this.renderNotes();
    void this.save();
  }

  /** The tick-next hotkey. */
  async tickNext() {
    const item = nextUnticked(this.items);
    if (!item) return;
    item.done = true;
    this.changed();
  }

  private renderNotes() {
    const list = $("note-list");
    list.replaceChildren(
      ...this.items.map((item) => {
        const li = document.createElement("li");
        li.className = item.done ? "note done" : "note";
        const box = document.createElement("span");
        box.className = "note-box";
        const text = document.createElement("span");
        text.className = "note-text";
        text.textContent = item.text;
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "note-remove";
        remove.textContent = "×";
        remove.title = "Remove";
        remove.addEventListener("click", (e) => {
          e.stopPropagation();
          this.items = this.items.filter((i) => i !== item);
          this.changed();
        });
        li.addEventListener("click", () => {
          item.done = !item.done;
          this.changed();
        });
        li.append(box, text, remove);
        return li;
      }),
    );
    const done = this.items.filter((i) => i.done).length;
    $("notes-count").textContent = this.items.length ? `${done}/${this.items.length}` : "";
  }

  /** Redraws the countdowns; true when there is at least one timer to show. */
  renderTimers(now: number): boolean {
    const list = $("timer-list");
    const key = this.timers.map((t) => t.id).join(",");
    if (key !== this.timerKey) {
      this.timerKey = key;
      list.replaceChildren(
        ...this.timers.map((timer) => {
          const li = document.createElement("li");
          li.className = "timer";
          li.dataset.id = String(timer.id);
          li.innerHTML = `<span class="timer-label"></span><span class="num timer-left"></span><button type="button" class="note-remove" title="Remove">×</button>`;
          li.querySelector(".timer-label")!.textContent = timer.label;
          li.querySelector("button")!.addEventListener("click", () => {
            this.timers = this.timers.filter((t) => t !== timer);
            this.timerKey = "";
            void this.save();
          });
          return li;
        }),
      );
    }
    for (const timer of this.timers) {
      const li = list.querySelector<HTMLElement>(`[data-id="${timer.id}"]`);
      if (!li) continue;
      const left = timer.endsAt - now;
      li.classList.toggle("ready", left <= 0);
      const text = left <= 0 ? "Ready" : countdown(left);
      const el = li.querySelector(".timer-left")!;
      if (el.textContent !== text) el.textContent = text;
    }
    return this.timers.length > 0;
  }
}
