import { describe, expect, it } from "vitest";
import { defaultSettings } from "../../domain/settings";
import { mergeStoredSettings } from "./settingsStore";

describe("settings migration", () => {
  it("keeps new default hotkeys when loading older nested settings", () => {
    const settings = mergeStoredSettings({
      hotkeys: {
        nextFile: "N",
      },
    });

    expect(settings.hotkeys.nextFile).toBe("N");
    expect(settings.hotkeys.openCommitHistory).toBe(defaultSettings.hotkeys.openCommitHistory);
  });
});
