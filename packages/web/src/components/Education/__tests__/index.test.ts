import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";

import { educationsFixture } from "../../../../test/fixtures/education.ts";
import { createResumeData } from "../../../resumeData.ts";
import Education from "../index.svelte";

const fixture = educationsFixture();
const [firstResult] = fixture;
const extra = firstResult!.extra as string;

const subject = (data: ReturnType<typeof createResumeData>) => {
  const user = userEvent.setup();
  render(Education, { props: { data } });
  return user;
};

it("displays education cards and caches across remounts", async () => {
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

  await screen.findByText(
    `${firstResult!.name} | ${firstResult!.shortDescription}`,
  );

  // loader is not displayed anymore after receiving result
  expect(screen.queryByRole("alert")).toBeNull();

  // card is closed
  expect(screen.queryByText(extra)).toBeNull();

  const cards = await screen.findAllByRole("button");

  expect(cards).toHaveLength(fixture.length);
  expect(await screen.findAllByRole("img")).toHaveLength(fixture.length);

  await user.click(cards[0]!);

  // card is opened
  await screen.findByText(extra);

  // remount uses cached data without re-fetching
  render(Education, { props: { data } });
  expect(transport).toHaveBeenCalledTimes(1);
});

it("displays error message when loading educations fails", async () => {
  const transport = vi
    .fn()
    .mockRejectedValue(new Error("educations unavailable"));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });
  subject(data);

  expect(
    (await screen.findByText("educations unavailable")).getAttribute("role"),
  ).toBe("alert");
});
