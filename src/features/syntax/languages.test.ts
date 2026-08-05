import { describe, expect, it } from "vitest";
import { languageForPath } from "./languages";

describe("languageForPath", () => {
  it("maps common extensions and special filenames", () => {
    expect(languageForPath("src/client.ts")).toBe("typescript");
    expect(languageForPath("fbl_client/src/lib.rs")).toBe("rust");
    expect(languageForPath("Cargo.lock")).toBe("toml");
    expect(languageForPath("assets/photo.png")).toBeNull();
  });
});

