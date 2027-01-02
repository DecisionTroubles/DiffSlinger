import { describe, expect, it, vi } from "vitest";
import { createUpdaterStore, RELEASES_URL, type UpdaterHandle, type UpdaterRuntime } from "./updaterStore";

function makeRuntime(overrides: Partial<UpdaterRuntime> = {}): UpdaterRuntime {
  return {
    isDesktop: () => true,
    getVersion: vi.fn(async () => "0.1.0"),
    check: vi.fn(async () => null),
    relaunch: vi.fn(async () => {}),
    openReleases: vi.fn(async () => {}),
    ...overrides,
  };
}

function makeHandle(overrides: Partial<UpdaterHandle> = {}): UpdaterHandle {
  return {
    version: "0.2.0",
    currentVersion: "0.1.0",
    body: "Faster indexing and smoother updates.",
    downloadAndInstall: vi.fn(async (onEvent) => {
      onEvent?.({ event: "Started", data: { contentLength: 1000 } });
      onEvent?.({ event: "Progress", data: { chunkLength: 400 } });
      onEvent?.({ event: "Progress", data: { chunkLength: 600 } });
      onEvent?.({ event: "Finished" });
    }),
    close: vi.fn(async () => {}),
    ...overrides,
  };
}

describe("createUpdaterStore", () => {
  it("reports up-to-date when no newer release exists", async () => {
    const store = createUpdaterStore(makeRuntime());
    const found = await store.checkForUpdates();

    expect(found).toBeNull();
    expect(store.status()).toBe("up-to-date");
    expect(store.availableUpdate()).toBeNull();
    expect(store.shouldShowBanner()).toBe(false);
  });

  it("surfaces available update, tracks download progress, and relaunches", async () => {
    const handle = makeHandle();
    const relaunch = vi.fn(async () => {});
    const store = createUpdaterStore(
      makeRuntime({
        check: vi.fn(async () => handle),
        relaunch,
      }),
    );

    const found = await store.checkForUpdates();
    expect(found?.version).toBe("0.2.0");
    expect(store.status()).toBe("available");
    expect(store.shouldShowBanner()).toBe(true);

    await store.installUpdateAndRestart();
    expect(handle.downloadAndInstall).toHaveBeenCalledTimes(1);
    expect(store.downloadProgress()).toBe(100);
    expect(store.status()).toBe("installing");
    expect(relaunch).toHaveBeenCalledTimes(1);
  });

  it("keeps silent auto-check errors quiet while surfacing manual errors", async () => {
    const store = createUpdaterStore(
      makeRuntime({
        check: vi.fn(async () => {
          throw new Error("404 Not Found");
        }),
      }),
    );

    await store.checkForUpdates({ silent: true });
    expect(store.status()).toBe("idle");
    expect(store.error()).toBeNull();

    await store.checkForUpdates({ silent: false });
    expect(store.status()).toBe("error");
    expect(store.error()).toContain("GitHub Releases");
  });

  it("hides banner when dismissed for that version and opens Releases URL", async () => {
    const openReleases = vi.fn(async () => {});
    const store = createUpdaterStore(
      makeRuntime({
        check: vi.fn(async () => makeHandle()),
        openReleases,
      }),
    );

    await store.checkForUpdates();
    expect(store.shouldShowBanner()).toBe(true);
    store.dismissBanner();
    expect(store.shouldShowBanner()).toBe(false);

    await store.openReleasesPage();
    expect(openReleases).toHaveBeenCalledWith(RELEASES_URL);
  });
});
