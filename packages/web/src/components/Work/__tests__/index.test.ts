import { render, screen, waitFor } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";

import { worksFixture } from "../../../../test/fixtures/work.ts";
import { createResumeData } from "../../../resumeData.ts";
import Work from "../index.svelte";

const fixture = worksFixture();
const [firstResult] = fixture;
const achievement = firstResult!.achievements[0]!.description;

const subject = (data: ReturnType<typeof createResumeData>) => {
  const user = userEvent.setup();
  render(Work, { props: { data } });
  return user;
};

it("displays work cards and caches across remounts", async () => {
  const transport = vi
    .fn()
    .mockResolvedValue(new Response(JSON.stringify(fixture), { status: 200 }));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });
  const user = subject(data);

  // loader is displayed until we get results
  await screen.findByRole("alert");

  await screen.findByText(fixture[0]!.title);

  // loader is not displayed anymore after receiving result
  expect(screen.queryByRole("alert")).toBeNull();

  // card is closed
  expect(screen.queryByText(achievement)).toBeNull();

  const cards = await screen.findAllByRole("button");

  expect(cards).toHaveLength(fixture.length);
  expect(await screen.findAllByRole("img")).toHaveLength(fixture.length);

  await user.click(cards[0]!);

  // card is opened
  await screen.findByText(achievement);

  await user.click(cards[0]!);

  // card is closed again
  await waitFor(() => {
    expect(screen.queryByText(achievement)).toBeNull();
  });

  // remount uses cached data without re-fetching
  render(Work, { props: { data } });
  expect(transport).toHaveBeenCalledTimes(1);
});

it("displays error message when loading works fails", async () => {
  const transport = vi.fn().mockRejectedValue(new Error("works unavailable"));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });
  subject(data);

  expect(
    (await screen.findByText("works unavailable")).getAttribute("role"),
  ).toBe("alert");
});
