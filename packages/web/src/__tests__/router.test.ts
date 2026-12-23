import { beforeEach, describe, expect, it, vi } from "vitest";

import { handleRouteClick, router } from "../router.svelte.ts";
import { normalizePath, titleForPath } from "../routes.ts";

beforeEach(() => {
  globalThis.history.replaceState({}, "", "/");
  router.sync();
});

describe("routes", () => {
  it("normalizes trailing slashes and empty paths", () => {
    expect(normalizePath("")).toBe("/");
    expect(normalizePath("/")).toBe("/");
    expect(normalizePath("/education/")).toBe("/education");
    expect(normalizePath("/skills///")).toBe("/skills");
  });

  it("maps known paths to titles and unknown paths to empty string", () => {
    expect(titleForPath("/")).toBe("Work");
    expect(titleForPath("/education/")).toBe("Education");
    expect(titleForPath("/skills")).toBe("Skills");
    expect(titleForPath("/unknown")).toBe("");
  });
});

describe("router", () => {
  it("navigates to new paths and ignores duplicate navigation", () => {
    const pushState = vi.spyOn(globalThis.history, "pushState");

    router.navigate("/education/");
    expect(router.pathname).toBe("/education");
    expect(globalThis.location.pathname).toBe("/education");
    expect(pushState).toHaveBeenCalledTimes(1);

    router.navigate("/education");
    expect(pushState).toHaveBeenCalledTimes(1);

    pushState.mockRestore();
  });

  it("syncs pathname on popstate events", () => {
    globalThis.history.replaceState({}, "", "/skills");
    globalThis.dispatchEvent(new PopStateEvent("popstate"));

    expect(router.pathname).toBe("/skills");
  });
});

describe("handleRouteClick", () => {
  it("intercepts unmodified primary clicks", () => {
    const event = new MouseEvent("click", {
      button: 0,
      cancelable: true,
    });

    handleRouteClick(event, "/skills");

    expect(event.defaultPrevented).toBe(true);
    expect(router.pathname).toBe("/skills");
  });

  it.each([
    { button: 1 },
    { metaKey: true },
    { ctrlKey: true },
    { shiftKey: true },
    { altKey: true },
  ])("ignores modified or non-primary clicks: %o", (init) => {
    const event = new MouseEvent("click", {
      cancelable: true,
      ...init,
    });

    handleRouteClick(event, "/education");

    expect(event.defaultPrevented).toBe(false);
    expect(router.pathname).toBe("/");
  });

  it("ignores already prevented click events", () => {
    const event = new MouseEvent("click", {
      button: 0,
      cancelable: true,
    });
    event.preventDefault();

    handleRouteClick(event, "/education");

    expect(router.pathname).toBe("/");
  });
});
