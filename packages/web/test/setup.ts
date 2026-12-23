import "@testing-library/jest-dom/vitest";

import { afterEach, vi } from "vitest";
import createFetchMock from "vitest-fetch-mock";

const fetchMocker = createFetchMock(vi);
fetchMocker.enableMocks();

// jsdom does not implement Web Animations API used by Svelte 5 transitions
if (typeof Element !== "undefined" && !Element.prototype.animate) {
  Element.prototype.animate = vi.fn().mockImplementation(() => {
    let cancelled = false;
    const animation: {
      cancel: ReturnType<typeof vi.fn>;
      finish: ReturnType<typeof vi.fn>;
      onfinish: (() => void) | null;
    } = {
      cancel: vi.fn(() => {
        cancelled = true;
      }),
      finish: vi.fn(() => {
        if (!cancelled) {
          animation.onfinish?.();
        }
      }),
      onfinish: null,
    };
    queueMicrotask(() => {
      if (!cancelled) {
        animation.onfinish?.();
      }
    });
    return animation;
  });
}

afterEach(() => {
  fetchMocker.mockClear();
});
