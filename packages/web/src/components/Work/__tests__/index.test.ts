import { render, screen, waitFor } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, it } from "vitest";

import { fetchMock } from "../../../../test/fetch.ts";
import { worksFixture } from "../../../../test/fixtures/work.ts";
import { works } from "../../../stores/index.ts";
import Work from "../index.svelte";

const fixture = worksFixture();
const [firstResult] = fixture;
const achievement = firstResult!.achievements[0]!.description;

const subject = () => {
  const user = userEvent.setup();
  render(Work);
  return user;
};

beforeEach(() => {
  works.set([]);
  fetchMock.resetMocks();
});

it("displays work cards", async () => {
  fetchMock.mockOnce(JSON.stringify(fixture));
  const user = subject();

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
});

it("skips fetch when works store is already populated", async () => {
  works.set(fixture);
  subject();

  await screen.findByText(fixture[0]!.title);
  expect(fetchMock).not.toHaveBeenCalled();
});
