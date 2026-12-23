<script lang="ts">
import type { Work } from "@frank/types";
import { onMount } from "svelte";

import { type ResumeData, resumeData } from "../../resumeData.ts";
import Loader from "../Loader.svelte";
import XpCard from "../XpCard.svelte";

type Achievement = Work["achievements"][number];

interface Props {
  data?: ResumeData;
}

let { data = resumeData }: Props = $props();

const works = $derived(data.works);

onMount(() => {
  data.load("works");
});
</script>

{#snippet achievementItem(achievement: Achievement)}
  <li
    class="border border-l-2 rounded-r-sm border-transparent border-l-pink-300 hover:border-pink-300 p-1 mt-3"
  >
    {achievement.description}
    {#if (achievement.highlights?.length ?? 0) > 0}
      <ul class="pl-2">
        {#each achievement.highlights as highlight}
          <li
            class="border border-l-2 rounded-r-sm border-transparent border-l-pink-400 hover:border-pink-400 px-1 mt-2"
          >
            {highlight}
          </li>
        {/each}
      </ul>
    {/if}
  </li>
{/snippet}

<section
  class={[
    "p-2 sm:p-4 pb-0",
    { "h-full": $works.status === "idle" || $works.status === "loading" },
  ]}
>
  {#if $works.status === "idle" || $works.status === "loading"}
    <Loader />
  {:else if $works.status === "error"}
    <p class="p-4 text-center text-pink-200" role="alert">{$works.error}</p>
  {:else}
    {#each $works.data as {
      achievements,
      company,
      dateIn,
      dateOut,
      description,
      image,
      place,
      title,
    } (`${company}-${dateIn}`)}
      <XpCard
        {dateIn}
        {dateOut}
        headline={description}
        img={image}
        name={company}
        {place}
        {title}
      >
        <ul class="pt-2">
          {#each achievements as achievement (achievement.description)}
            {@render achievementItem(achievement)}
          {/each}
        </ul>
      </XpCard>
    {/each}
  {/if}
</section>
