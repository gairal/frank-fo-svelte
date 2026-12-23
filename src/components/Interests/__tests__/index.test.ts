import { render, screen } from "@testing-library/svelte";
import { beforeEach, test as it } from "vitest";

import { fetchMock } from "../../../../test/fetch.ts";
import { interestsFixture } from "../../../../test/fixtures/interest.ts";
import { travelsFixture } from "../../../../test/fixtures/travel.ts";
import Interests from "../index.svelte";

const interests = interestsFixture();
const travels = travelsFixture();

const subject = () => render(Interests);

beforeEach(() => {
  fetchMock.mockOnce(JSON.stringify(interests));
  fetchMock.mockOnce(JSON.stringify(travels));
});

it("displays work cards", async () => {
  subject();

  await screen.findByText(interests[0].label);
});
