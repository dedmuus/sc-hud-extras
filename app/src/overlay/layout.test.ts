import { describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/plugin-store", () => ({ load: vi.fn() }));

import { CENTRE, DEFAULTS, BRIEF_PANELS, groupFor, inCentre, nudgeOut } from "./layout";

describe("groupFor", () => {
  it("picks the layout for the situation", () => {
    expect(groupFor("on_foot", null)).toBe("foot");
    expect(groupFor("eva", null)).toBe("foot");
    expect(groupFor("pilot", "flight")).toBe("pilot");
    expect(groupFor("pilot", "mining")).toBe("ops");
    expect(groupFor("crew", "salvage")).toBe("ops");
    expect(groupFor("crew", null)).toBe("crew");
    expect(groupFor("seated", null)).toBe("crew");
    expect(groupFor("turret", "turret")).toBe("turret");
  });
});

describe("centre zone", () => {
  it("default positions keep persistent panels out of the centre third", () => {
    for (const [name, pos] of Object.entries(DEFAULTS)) {
      if (BRIEF_PANELS.has(name)) continue;
      const anchoredRight = name === "toasts";
      const left = anchoredRight ? pos.x - 15 : pos.x;
      expect(inCentre({ left, right: left + 15, top: pos.y, bottom: pos.y + 8 }), name).toBe(false);
    }
  });

  it("nudges a panel dropped in the middle out sideways", () => {
    const pos = { x: 45, y: 45 };
    const rect = { left: 45, right: 60, top: 45, bottom: 55 };
    const out = nudgeOut(pos, rect);
    const width = rect.right - rect.left;
    const moved = { left: out.x, right: out.x + width, top: out.y, bottom: out.y + 10 };
    expect(inCentre(moved)).toBe(false);
    expect(out.y).toBe(45);
    expect(out.x + width <= CENTRE.left + 1e-9 || out.x >= CENTRE.right - 1e-9).toBe(true);
  });

  it("leaves panels outside the centre alone", () => {
    const pos = { x: 74, y: 34 };
    expect(nudgeOut(pos, { left: 74, right: 88, top: 34, bottom: 50 })).toBe(pos);
  });
});
