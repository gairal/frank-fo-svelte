import { render } from "@testing-library/svelte";
import { expect, it } from "vitest";

import Progress from "../Progress.svelte";

it("renders progress bar width matching level", () => {
  const { container } = render(Progress, { intro: true, props: { level: 75 } });
  const bar = container.firstElementChild as HTMLElement;

  expect(bar.style.width).toBe("75%");
});
