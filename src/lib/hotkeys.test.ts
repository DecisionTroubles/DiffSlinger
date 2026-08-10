import { describe, expect, it } from "vitest";
import { eventMatchesHotkey } from "./hotkeys";

describe("hotkey matching", () => {
  it("requires Shift for the Git history shortcut", () => {
    expect(eventMatchesHotkey({ key: "C", shiftKey: true, altKey: false, ctrlKey: false, metaKey: false } as KeyboardEvent, "Shift+C")).toBe(true);
    expect(eventMatchesHotkey({ key: "c", shiftKey: false, altKey: false, ctrlKey: false, metaKey: false } as KeyboardEvent, "Shift+C")).toBe(false);
  });
});
