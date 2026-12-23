<script lang="ts">
import { onMount } from "svelte";

import { fetchData } from "../../fetch.ts";
import { educations, title } from "../../stores/index.ts";
import Loader from "../Loader.svelte";
import XpCard from "../XpCard.svelte";

onMount(() => {
  title.set("Education");

  if ($educations.length === 0) {
    fetchData("educations", educations);
  }
});
</script>

<section class={["p-2 sm:p-4 pb-0", { "h-full": $educations.length === 0 }]}>
  {#each $educations as {
    dateIn,
    dateOut,
    diploma,
    extra,
    image,
    name,
    place,
    shortDescription,
  } (name)}
    {#if extra}
      <XpCard
        {dateIn}
        {dateOut}
        headline={diploma}
        img={image}
        {name}
        {place}
        title={`${name} | ${shortDescription}`}
      >
        <p class="pt-4">{extra}</p>
      </XpCard>
    {:else}
      <XpCard
        {dateIn}
        {dateOut}
        headline={diploma}
        img={image}
        {name}
        {place}
        title={`${name} | ${shortDescription}`}
      />
    {/if}
  {:else}
    <Loader />
  {/each}
</section>
