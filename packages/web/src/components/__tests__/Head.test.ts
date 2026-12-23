import { render, waitFor } from "@testing-library/svelte";
import { afterEach, expect, it } from "vitest";

import Head from "../Head.svelte";

afterEach(() => {
  document.title = "";
});

it("sets document title with and without active section", async () => {
  const view = render(Head, { props: { title: "" } });

  await waitFor(() => {
    expect(document.title).toBe("Frank Gairal");
  });

  await view.rerender({ title: "Work" });

  await waitFor(() => {
    expect(document.title).toBe("Frank Gairal — Work");
  });
});
