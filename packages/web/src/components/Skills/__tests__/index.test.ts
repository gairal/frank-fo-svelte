import { render, screen } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

import { skillsFixtures } from "../../../../test/fixtures/skill.ts";
import { createResumeData } from "../../../resumeData.ts";
import Skills from "../index.svelte";

const fixture = skillsFixtures();
const [firstResult] = fixture;

const subject = (data: ReturnType<typeof createResumeData>) =>
  render(Skills, { props: { data } });

it("displays skills cards and caches across remounts", async () => {
  const transport = vi
    .fn()
    .mockResolvedValue(new Response(JSON.stringify(fixture), { status: 200 }));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });
  subject(data);

  // loader is displayed until we get results
  await screen.findByRole("alert");

  expect(await screen.findAllByRole("heading")).toHaveLength(fixture.length);
  await screen.findByText(firstResult!.label);
  await screen.findByText(firstResult!.skills[0]!.label);

  // loader is not displayed anymore after receiving result
  expect(screen.queryByRole("alert")).toBeNull();

  // remount uses cached data without re-fetching
  subject(data);
  expect(transport).toHaveBeenCalledTimes(1);
});

it("displays error message when loading skills fails", async () => {
  const transport = vi.fn().mockRejectedValue(new Error("skills unavailable"));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });
  subject(data);

  expect(
    (await screen.findByText("skills unavailable")).getAttribute("role"),
  ).toBe("alert");
});
