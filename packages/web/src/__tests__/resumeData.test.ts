import { get } from "svelte/store";
import { expect, it, vi } from "vitest";

import { worksFixture } from "../../test/fixtures/work.ts";
import { createResumeData } from "../resumeData.ts";
import { titleForPath } from "../routes.ts";

const jsonResponse = (body: unknown, status = 200) =>
  new Response(JSON.stringify(body), {
    headers: { "content-type": "application/json" },
    status,
  });

it("loads and caches endpoint data behind one transport seam", async () => {
  const fixture = worksFixture();
  const transport = vi.fn().mockResolvedValue(jsonResponse(fixture));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });

  expect(get(data.works)).toEqual({ data: [], status: "idle" });

  await data.load("works");
  await data.load("works");

  expect(transport).toHaveBeenCalledTimes(1);
  expect(transport).toHaveBeenCalledWith("https://api.example/works");
  expect(get(data.works)).toEqual({ data: fixture, status: "ready" });
});

it("handles empty arrays as ready instead of spinning forever", async () => {
  const transport = vi.fn().mockResolvedValue(jsonResponse([]));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });

  await data.load("educations");

  expect(get(data.educations)).toEqual({ data: [], status: "ready" });
});

it("records non-OK HTTP responses as error state", async () => {
  const transport = vi
    .fn()
    .mockResolvedValue(new Response("boom", { status: 503 }));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });

  await data.load("skills");

  expect(get(data.skills)).toEqual({
    data: [],
    error: "Request failed with status 503",
    status: "error",
  });
});

it("records transport rejections as error state", async () => {
  const transport = vi.fn().mockRejectedValue(new Error("offline"));
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });

  await data.load("works");

  expect(get(data.works)).toEqual({
    data: [],
    error: "offline",
    status: "error",
  });
});

it("records non-Error rejections as error strings", async () => {
  const transport = vi.fn().mockRejectedValue("timeout");
  const data = createResumeData({
    baseUrl: "https://api.example/",
    transport,
  });

  await data.load("works");

  expect(get(data.works)).toEqual({
    data: [],
    error: "timeout",
    status: "error",
  });
});

it("resolves route titles from normalized pathnames", () => {
  expect(titleForPath("/")).toBe("Work");
  expect(titleForPath("/education")).toBe("Education");
  expect(titleForPath("/skills/")).toBe("Skills");
  expect(titleForPath("/unknown")).toBe("");
});
