import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, it, vi } from "vitest";

import App from "../App.svelte";
import { createResumeData } from "../resumeData.ts";
import { router } from "../router.svelte.ts";

beforeEach(() => {
  globalThis.history.replaceState({}, "", "/");
  router.sync();
});

const subject = async (transport: (url: string) => Promise<Response>) => {
  const user = userEvent.setup();
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });

  render(App, { props: { data } });

  await screen.findByRole("link", { name: "frank g." });

  return user;
};

it("displays default view and navigation links", async () => {
  const transport = vi
    .fn()
    .mockImplementation(() =>
      Promise.resolve(new Response(JSON.stringify([]), { status: 200 })),
    );
  await subject(transport);

  // header
  await screen.findByRole("link", { name: "Work" });
  await screen.findByRole("link", { name: "Education" });
  await screen.findByRole("link", { name: "Skills" });

  await screen.findByRole("button", { name: "more" });
  await screen.findByRole("button", { name: "menu" });

  // default component loaded
  await screen.findByRole("heading", { name: "Work" });
});

it("routes requests and surfaces fetch errors", async () => {
  const transport = vi
    .fn()
    .mockRejectedValueOnce(new Error("NETWORK ERROR"))
    .mockImplementation(() =>
      Promise.resolve(new Response(JSON.stringify([]), { status: 200 })),
    );
  const user = await subject(transport);

  await screen.findByText("NETWORK ERROR");

  await user.click(await screen.findByRole("link", { name: "Education" }));
  await screen.findByRole("heading", { name: "Education" });

  await user.click(await screen.findByRole("link", { name: "Skills" }));
  await screen.findByRole("heading", { name: "Skills" });
});
