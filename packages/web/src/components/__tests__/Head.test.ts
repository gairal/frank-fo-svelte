import { render, waitFor } from "@testing-library/svelte";
import { afterEach, expect, it } from "vitest";

import { title } from "../../stores/appStore.ts";
import Head from "../Head.svelte";

afterEach(() => {
  title.set("");
  document.title = "";
});

it("sets document title with and without active section", async () => {
  title.set("");
  render(Head);

  await waitFor(() => {
    expect(document.title).toBe("Frank Gairal");
  });

  title.set("Work");

  await waitFor(() => {
    expect(document.title).toBe("Frank Gairal — Work");
  });
});
