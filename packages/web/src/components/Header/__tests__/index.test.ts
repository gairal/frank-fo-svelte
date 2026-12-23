import { render, screen, waitFor } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";

import Header from "../index.svelte";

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
  expect(screen.getAllByRole("link", { name: "Interests" })).toHaveLength(2);
  expect(screen.getAllByRole("link", { name: "Skills" })).toHaveLength(2);
});

it("can open the more menu", async () => {
  const user = subject();

  await user.click(await screen.findByRole("button", { name: "more" }));

  await screen.findByRole("link", { name: "frank@gairal.com" });
  await screen.findByRole("link", { name: "LinkedIn" });
  await screen.findByRole("link", { name: "Github" });
  await screen.findByText("v5.0.0-svelte");
});

it("closes the more menu only when clicking outside", async () => {
  const user = subject();

  await user.click(await screen.findByRole("button", { name: "more" }));
  const versionItem = await screen.findByText("v5.0.0-svelte");

  await user.click(versionItem);
  expect(screen.getByText("v5.0.0-svelte")).not.toBeNull();

  await user.click(document.body);
  await waitFor(() => {
    expect(screen.queryByText("v5.0.0-svelte")).toBeNull();
  });
});
