import { describe, expect, it } from "vitest";
import { arrival } from "./arrival";
import type { Banner, TitleView } from "../types";

const banner: Banner = { seq: 3, kind: "arrived", place: "Port Tressler", text: "", confirmed: true };
const title: TitleView = { seq: 7, place: "Port Tressler", sub: "microTech · Stanton" };

describe("arrival", () => {
  it("shows one banner in the chosen style", () => {
    expect(arrival(banner, title, "simple", false)).toMatchObject({ style: "simple", label: "Arrived at", text: "Port Tressler", sub: "Location confirmed" });
    expect(arrival(banner, title, "cinematic", false)).toMatchObject({ style: "cinematic", text: "Port Tressler", sub: "Location confirmed" });
  });
  it("uses the place title when no jump ended", () => {
    expect(arrival(null, title, "cinematic", false)).toMatchObject({ key: "t7", sub: "microTech · Stanton" });
  });
  it("skips the place title right after a quantum arrival there", () => {
    expect(arrival(null, title, "cinematic", false, "Port Tressler")).toBeNull();
  });
  it("keeps the position warning in alert-only mode", () => {
    const warn: Banner = { ...banner, kind: "check_position", text: "Check your position" };
    expect(arrival(warn, null, "cinematic", true)).toMatchObject({ warn: true, sub: "Check your position" });
    expect(arrival(banner, title, "simple", true)).toBeNull();
  });
});
