import { render, screen } from "@testing-library/svelte";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import { fetchMock } from "../../../../test/fetch.ts";
import { interestsFixture } from "../../../../test/fixtures/interest.ts";
import { travelsFixture } from "../../../../test/fixtures/travel.ts";
import { interests, isMapReady, travels } from "../../../stores/index.ts";
import Interests from "../index.svelte";

const interestsData = interestsFixture();
const travelsData = travelsFixture();

const subject = () => render(Interests);

const mockMap = vi.fn(function (this: { setCenter: ReturnType<typeof vi.fn> }) {
  this.setCenter = vi.fn();
});
const mockLatLng = vi.fn();
const mockMarker = vi.fn();

beforeEach(() => {
  interests.set([]);
  travels.set([]);
  isMapReady.set(false);
  fetchMock.resetMocks();
});

afterEach(() => {
  interests.set([]);
  travels.set([]);
  isMapReady.set(false);
  vi.unstubAllGlobals();
});

it("displays interests list", async () => {
  fetchMock.mockOnce(JSON.stringify(interestsData));
  fetchMock.mockOnce(JSON.stringify(travelsData));
  subject();

  await screen.findByText(interestsData[0]!.label);
});

it("renders map when map is ready and skips fetch when travels are cached", async () => {
  vi.stubGlobal("google", {
    maps: {
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      Animation: { DROP: 1 },
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      LatLng: mockLatLng,
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      Map: mockMap,
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      Marker: mockMarker,
    },
  });
  interests.set(interestsData);
  travels.set(travelsData.slice(0, 1));
  isMapReady.set(true);

  const { container } = subject();

  await screen.findByText(interestsData[0]!.label);
  expect(container.querySelector("div.h-1\\/3")).not.toBeNull();
  expect(fetchMock).not.toHaveBeenCalled();
});
