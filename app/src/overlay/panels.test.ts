import { describe, expect, it } from "vitest";
import { clock, deadlineLevel } from "./panels";

describe("panels", () => {
  it("formats clocks", () => {
    expect(clock(754)).toBe("12:34");
    expect(clock(5000)).toBe("1:23:20");
    expect(clock(-3)).toBe("0:00");
  });

  it("steps the contract deadline colour at 10, 5 and 1 minutes", () => {
    expect(deadlineLevel(11 * 60_000)).toBe("info");
    expect(deadlineLevel(9 * 60_000)).toBe("good");
    expect(deadlineLevel(4 * 60_000)).toBe("caution");
    expect(deadlineLevel(30_000)).toBe("danger");
  });
});
