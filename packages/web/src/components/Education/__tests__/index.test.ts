import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";

import { fetchMock } from "../../../../test/fetch.ts";
import { educationsFixture } from "../../../../test/fixtures/education.ts";
import { educations } from "../../../stores/index.ts";
import Education from "../index.svelte";

const fixture = educationsFixture();
const [firstResult] = fixture;
const extra = firstResult!.extra as string;

const subject = () => {
  const user = userEvent.setup();
  render(Education);
  return user;
};

beforeEach(() => {
  educations.set([]);
  fetchMock.resetMocks();
});

it("displays education cards", async () => {
  fetchMock.mockOnce(JSON.stringify(fixture));
  const user = subject();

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
});

it("skips fetch when educations store is already populated", async () => {
  educations.set(fixture);
  subject();

  await screen.findByText(
    `${firstResult!.name} | ${firstResult!.shortDescription}`,
  );
  expect(fetchMock).not.toHaveBeenCalled();
});
