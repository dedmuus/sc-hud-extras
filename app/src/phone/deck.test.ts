import { describe, expect, it } from "vitest";
import { actionLabel, defaultDeck, iconFor, move, pageButtons, pageForContext, parseDeck } from "./deck";

const game = [
  { name: "v_lights", category: "spaceship_general", holdable: false },
  { name: "v_toggle_landing_system", category: "spaceship_general", holdable: false },
  { name: "emote_wave", category: "emotes", holdable: false },
  { name: "mining_mode", category: "spaceship_mining", holdable: true },
];

describe("phone deck", () => {
  it("shows only actions the game offers, in page order, plus matching categories", () => {
    const deck = defaultDeck();
    const flight = deck.pages.find((p) => p.id === "flight")!;
    expect(pageButtons(flight, game).map((b) => b.name)).toEqual(["v_toggle_landing_system", "v_lights"]);
    const work = deck.pages.find((p) => p.id === "work")!;
    expect(pageButtons(work, game).map((b) => b.name)).toEqual(["mining_mode"]);
  });

  it("shows stand-ins while the game is off", () => {
    const flight = defaultDeck().pages[0];
    const buttons = pageButtons(flight, null);
    expect(buttons.length).toBe(flight.actions.length);
    expect(buttons.every((b) => b.info === null)).toBe(true);
  });

  it("a page edited by hand doesn't pull in its category again", () => {
    const page = { id: "foot", name: "On foot", actions: [], match: "emote", fixed: true };
    expect(pageButtons(page, game)).toEqual([]);
  });

  it("picks the page for what the player is doing", () => {
    const pages = defaultDeck().pages;
    expect(pageForContext("pilot", null, pages)).toBe("flight");
    expect(pageForContext("pilot", "mining", pages)).toBe("work");
    expect(pageForContext("on_foot", null, pages)).toBe("foot");
    expect(pageForContext("turret", null, pages)).toBe("turret");
    expect(pageForContext("menu", null, pages)).toBeNull();
    expect(pageForContext("pilot", null, pages.filter((p) => p.id !== "flight"))).toBeNull();
  });

  it("falls back to the default deck for anything that isn't a saved deck", () => {
    expect(parseDeck(null).pages.length).toBe(defaultDeck().pages.length);
    expect(parseDeck({ version: 2 }).pages[0].id).toBe("flight");
    const saved = parseDeck({ version: 1, pages: [{ id: "a", name: "A", actions: ["v_lights", 3] }], icons: {} });
    expect(saved.pages).toEqual([{ id: "a", name: "A", actions: ["v_lights"] }]);
  });

  it("labels and icons", () => {
    expect(actionLabel("v_toggle_landing_system")).toBe("Landing gear");
    expect(actionLabel("v_toggle_mining_mode")).toBe("Mining mode");
    expect(iconFor("v_toggle_all_doorlocks", {})).toBe("lock");
    expect(iconFor("v_lights", { v_lights: "shield" })).toBe("shield");
    expect(iconFor("something_else", {})).toBe("dot");
  });

  it("moves buttons", () => {
    expect(move([1, 2, 3], 0, 1)).toEqual([2, 1, 3]);
    expect(move([1, 2, 3], 0, -1)).toEqual([1, 2, 3]);
  });
});
