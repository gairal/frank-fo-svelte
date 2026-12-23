import { render, screen } from "@testing-library/svelte";
import { beforeEach, expect, it } from "vitest";

import { fetchMock } from "../../../../test/fetch.ts";
import { skillsFixtures } from "../../../../test/fixtures/skill.ts";
import { skills } from "../../../stores/index.ts";
import Skills from "../index.svelte";

const fixture = skillsFixtures();
const [firstResult] = fixture;

const subject = () => render(Skills);

beforeEach(() => {
  skills.set([]);
  fetchMock.resetMocks();
});

it("displays skills cards", async () => {
  fetchMock.mockOnce(JSON.stringify(fixture));
  subject();

  // loader is displayed until we get results
  await screen.findByRole("alert");

  expect(await screen.findAllByRole("heading")).toHaveLength(fixture.length);
  await screen.findByText(firstResult!.label);
  await screen.findByText(firstResult!.skills[0]!.label);

  // loader is not displayed anymore after receiving result
  expect(screen.queryByRole("alert")).toBeNull();
});

it("skips fetch when skills store is already populated", async () => {
  skills.set(fixture);
  subject();

  await screen.findByText(firstResult!.label);
  expect(fetchMock).not.toHaveBeenCalled();
});
