<script lang="ts">
import { intlFormat } from "date-fns";
import type { Snippet } from "svelte";
import { expoInOut as easing } from "svelte/easing";
import { slide } from "svelte/transition";

import { BUCKET_URL } from "../constants.ts";
import Card from "./Card.svelte";
import H2 from "./H2.svelte";
import FoldIcon from "./icons/FoldIcon.svelte";
import UnfoldIcon from "./icons/UnfoldIcon.svelte";

interface Props {
  children?: Snippet;
  dateIn: string;
  dateOut?: string;
  headline: string;
  img: string;
  name: string;
  place: string;
  title: string;
}

let {
  dateIn,
  dateOut = "",
  headline,
  img,
  name,
  place,
  title,
  children,
}: Props = $props();

const inDate = $derived(
  intlFormat(new Date(dateIn), {
    month: "numeric",
    year: "numeric",
  }),
);

const outDate = $derived(
  dateOut
    ? intlFormat(new Date(dateOut), {
        month: "numeric",
        year: "numeric",
      })
    : "current",
);

let expanded = $state(false);
const handleClick = () => {
  expanded = !expanded;
};
</script>

<Card class="mb-2 sm:mb-4 w-full hover:bg-pink-500 transition-colors">
  <button
    class={["flex space-x-4 w-full text-left", { "cursor-default": !children }]}
    onclick={children ? handleClick : undefined}
    type="button"
  >
    <img
      alt={name}
      class="rounded bg-purple-200 p-1"
      src="{BUCKET_URL}/img/{img}"
      style="height: 100px;"
      width="100"
    >
    <div class="flex flex-col items-start flex-1">
      <div class="flex flex-col flex-1">
        <H2>{title}</H2>
        <div class="flex space-x-2 mb-3">
          <span class="px-2 rounded bg-pink-600 text-xs"
            >{inDate} - {outDate}</span
          >
          <span class="px-2 rounded bg-pink-600 text-xs">{place}</span>
        </div>
      </div>
      <p>{headline}</p>
    </div>

    {#if children}
      <div class="hidden sm:block self-center">
        {#if expanded}
          <FoldIcon class="w-12" />
        {:else}
          <UnfoldIcon class="w-12" />
        {/if}
      </div>
    {/if}
  </button>
  {#if children}
    {#if expanded}
      <div
        class="font-mono text-sm"
        transition:slide={{ duration: 500, easing }}
      >
        {@render children()}
      </div>
    {/if}
  {/if}
</Card>
