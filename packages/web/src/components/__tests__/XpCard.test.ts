import { render, screen, waitFor } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { expect, it } from "vitest";

import XpCard from "../XpCard.svelte";

const CURRENT_RE = /current/u;

const baseProps = {
  dateIn: "2020-01-15T00:00:00Z",
  headline: "Built systems",
  img: "acme.png",
  name: "Acme",
  place: "Paris",
  title: "Engineer",
};

it("renders current date label without expand icon when no children or dateOut", async () => {
  const user = userEvent.setup();
  render(XpCard, { props: baseProps });

  expect(screen.getByText(CURRENT_RE)).not.toBeNull();
  const button = screen.getByRole("button");
  await user.click(button);

  expect(screen.getByText("Engineer")).not.toBeNull();
});

it("formats dateOut and toggles children content when clicked", async () => {
  const user = userEvent.setup();
  const children = createRawSnippet(() => ({
    render: () => "<p>Extra details</p>",
  }));

  render(XpCard, {
    props: {
      ...baseProps,
      children,
      dateOut: "2022-06-15T00:00:00Z",
    },
  });

  expect(screen.queryByText(CURRENT_RE)).toBeNull();
  expect(screen.queryByText("Extra details")).toBeNull();

  const button = screen.getByRole("button");
  await user.click(button);

  await screen.findByText("Extra details");

  await user.click(button);

  await waitFor(() => {
    expect(screen.queryByText("Extra details")).toBeNull();
  });
});
