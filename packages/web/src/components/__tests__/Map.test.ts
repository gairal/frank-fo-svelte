import { render } from "@testing-library/svelte";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

import { travelsFixture } from "../../../test/fixtures/travel.ts";
import { travels } from "../../stores/apiStore.ts";
import MapComponent from "../Map.svelte";

const setCenter = vi.fn();
const mapConstructor = vi.fn();
const latLngConstructor = vi.fn();

const mockMap = vi.fn(function (
  this: { setCenter: typeof setCenter },
  ...args: unknown[]
) {
  this.setCenter = setCenter;
  mapConstructor(...args);
});

const mockLatLng = vi.fn(function (
  this: { lat: number; lng: number },
  coords: { lat: number; lng: number },
) {
  latLngConstructor(coords);
  this.lat = coords.lat;
  this.lng = coords.lng;
});

const markerConstructor = vi.fn();

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  travels.set([]);
  vi.stubGlobal("google", {
    maps: {
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      Animation: { DROP: 1 },
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      LatLng: mockLatLng,
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      Map: mockMap,
      // biome-ignore lint/style/useNamingConvention: Google Maps API name
      Marker: markerConstructor,
    },
  });
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  travels.set([]);
});

it("constructs map without markers when travels is empty", () => {
  const { container } = render(MapComponent);

  expect(mapConstructor).toHaveBeenCalledTimes(1);
  expect(mapConstructor).toHaveBeenCalledWith(
    container.firstElementChild,
    expect.objectContaining({
      mapId: "2c0abd81847fd58d",
      zoom: 8,
    }),
  );
  expect(markerConstructor).not.toHaveBeenCalled();
});

it("drops markers sequentially for each travel entry", () => {
  const sample = travelsFixture().slice(0, 2);
  travels.set(sample);

  render(MapComponent);

  expect(mapConstructor).toHaveBeenCalledTimes(1);
  expect(markerConstructor).toHaveBeenCalledTimes(1);
  expect(markerConstructor).toHaveBeenLastCalledWith(
    expect.objectContaining({
      animation: 1,
      title: sample[0]!.place,
    }),
  );
  expect(setCenter).toHaveBeenCalledTimes(1);

  vi.advanceTimersByTime(2000);

  expect(markerConstructor).toHaveBeenCalledTimes(2);
  expect(markerConstructor).toHaveBeenLastCalledWith(
    expect.objectContaining({
      title: sample[1]!.place,
    }),
  );
  expect(setCenter).toHaveBeenCalledTimes(2);

  vi.advanceTimersByTime(2000);

  expect(markerConstructor).toHaveBeenCalledTimes(2);
  expect(setCenter).toHaveBeenCalledTimes(2);
});
