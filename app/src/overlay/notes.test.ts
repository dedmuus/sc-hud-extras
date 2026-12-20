import { describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/plugin-store", () => ({ load: vi.fn() }));

import { countdown, nextUnticked, parseDuration } from "./notes";

describe("notes", () => {
  it("reads timer lengths", () => {
    expect(parseDuration("4h 12m")).toBe((4 * 60 + 12) * 60_000);
    expect(parseDuration("35m")).toBe(35 * 60_000);
    expect(parseDuration("1:20")).toBe(80 * 60_000);
    expect(parseDuration("90")).toBe(90 * 60_000);
    expect(parseDuration("2 hours 5 min")).toBe(125 * 60_000);
    expect(parseDuration("soon")).toBeNull();
    expect(parseDuration("4h banana")).toBeNull();
    expect(parseDuration("")).toBeNull();
  });

  it("counts down", () => {
    expect(countdown(65_000)).toBe("1:05");
    expect(countdown(3_723_000)).toBe("1:02:03");
  });

  it("ticks the first open item", () => {
    const items = [
      { id: 1, text: "a", done: true },
      { id: 2, text: "b", done: false },
    ];
    expect(nextUnticked(items)?.id).toBe(2);
    expect(nextUnticked([{ id: 1, text: "a", done: true }])).toBeUndefined();
  });
});
