import { render, screen, waitFor } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import CookieConsent from "../CookieConsent.svelte";

const ACCEPT_BUTTON_RE = /accept/iu;
const gtagMock = vi.fn();

beforeEach(() => {
  gtagMock.mockClear();
  vi.stubGlobal("gtag", gtagMock);
  // biome-ignore lint/suspicious/noDocumentCookie: reset consent cookie between tests
  document.cookie =
    "frank-gairal-cookie-consent=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/";
});

afterEach(() => {
  vi.unstubAllGlobals();
  // biome-ignore lint/suspicious/noDocumentCookie: reset consent cookie between tests
  document.cookie =
    "frank-gairal-cookie-consent=; expires=Thu, 01 Jan 1970 00:00:00 GMT; path=/";
});

it("updates gtag consent when accepted", async () => {
  const user = userEvent.setup();
  render(CookieConsent);

  await user.click(screen.getByRole("button", { name: ACCEPT_BUTTON_RE }));

  await waitFor(() => {
    expect(gtagMock).toHaveBeenCalledWith("consent", "update", {
      // biome-ignore lint/style/useNamingConvention: gtag API field
      analytics_storage: "granted",
    });
  });
});
