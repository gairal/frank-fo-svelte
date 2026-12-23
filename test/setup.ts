import "@testing-library/jest-dom/vitest";

import { afterEach, vi } from "vitest";
import createFetchMock from "vitest-fetch-mock";

const fetchMocker = createFetchMock(vi);
fetchMocker.enableMocks();

// jsdom does not implement Web Animations API used by Svelte 5 transitions
if (typeof Element !== "undefined" && !Element.prototype.animate) {
  Element.prototype.animate = vi.fn().mockReturnValue({
    cancel: vi.fn(),
    finish: vi.fn(),
    onfinish: null,
  });
}

afterEach(() => {
  fetchMocker.mockClear();
});
