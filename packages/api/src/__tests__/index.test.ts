import { vi } from "vitest";

const { mockListen } = vi.hoisted(() => ({
  mockListen: vi.fn(),
}));

vi.mock("../app", () => ({ app: { listen: mockListen } }));

afterEach(() => {
  mockListen.mockClear();
});

it("server works", async () => {
  const { PORT } = await import("../env");
  await import("../index");

  expect(mockListen).toHaveBeenCalledTimes(1);
  expect(mockListen).toHaveBeenCalledWith(PORT, expect.any(Function));
});
