import { render, screen, waitFor } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";

import { router } from "../../../router.svelte.ts";
import Header from "../index.svelte";

const VERSION_LABEL = `v${import.meta.env.VITE_APP_VERSION}-svelte`;

beforeEach(() => {
  globalThis.history.replaceState({}, "", "/");
  router.sync();
});

const subject = () => {
  const user = userEvent.setup();
  render(Header);
  return user;
};

it("can open the navigation menu", async () => {
  const user = subject();

  await user.click(await screen.findByRole("button", { name: "menu" }));

  await waitFor(() =>
    expect(screen.getAllByRole("link", { name: "Work" })).toHaveLength(2),
  );

  expect(screen.getAllByRole("link", { name: "Education" })).toHaveLength(2);
  expect(screen.getAllByRole("link", { name: "Skills" })).toHaveLength(2);
});

it("can open the more menu", async () => {
  const user = subject();

  await user.click(await screen.findByRole("button", { name: "more" }));

  await screen.findByRole("link", { name: "LinkedIn" });
  await screen.findByRole("link", { name: "Github" });
  await screen.findByText(VERSION_LABEL);
});

it("closes the more menu only when clicking outside", async () => {
  const user = subject();

  await user.click(await screen.findByRole("button", { name: "more" }));
  const versionItem = await screen.findByText(VERSION_LABEL);

  await user.click(versionItem);
  expect(screen.getByText(VERSION_LABEL)).not.toBeNull();

  await user.click(document.body);
  await waitFor(() => {
    expect(screen.queryByText(VERSION_LABEL)).toBeNull();
  });
});
