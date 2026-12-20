import { describe, expect, it } from "vitest";
import { miniContract, miniHauling, miniLocation, miniPerf } from "./minimal";
import type { HaulingView } from "../types";

describe("minimal mode lines", () => {
  it("hauling shows only the next action", () => {
    const view: HaulingView = {
      contracts: [], next: "Area18", profit: 0, perHour: null, runMs: 0,
      stops: [
        { place: "Port Tressler", done: true, actions: [{ letter: "A", color: "", pickup: true, commodity: "Ice", amount: 8, scu: true, done: true }] },
        { place: "Area18", done: false, actions: [{ letter: "B", color: "", pickup: false, commodity: "Ice", amount: 8, scu: true, done: false }] },
      ],
    };
    expect(miniHauling(view)).toBe("B: Drop 8 SCU · Area18");
  });
  it("contract, perf and location", () => {
    expect(miniContract({ title: "T", giver: "", objective: null, done: 2, total: 5, endsAtMs: null }, "4:12")).toBe("4:12 · 2/5");
    expect(miniPerf({ fps: 59.6, frameMs: 16, gpuMs: null, pingMs: 41, packetLoss: null, serverFps: null, vramUsedMb: null, vramBudgetMb: null, shard: null })).toBe("60 fps · 41 ms");
    expect(miniLocation({ path: ["Stanton", "microTech", "New Babbage"], jurisdiction: null, armistice: true, crimeStat: 0 })).toEqual({ place: "New Babbage", marks: [["good", "⛨"]] });
  });
});
