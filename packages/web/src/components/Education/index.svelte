<script lang="ts">
import { onMount } from "svelte";

import { type ResumeData, resumeData } from "../../resumeData.ts";
import Loader from "../Loader.svelte";
import XpCard from "../XpCard.svelte";

interface Props {
  data?: ResumeData;
}

let { data = resumeData }: Props = $props();

const educations = $derived(data.educations);

onMount(() => {
  data.load("educations");
});
</script>

<section
  class={[
    "p-2 sm:p-4 pb-0",
    {
      "h-full":
        $educations.status === "idle" || $educations.status === "loading",
    },
  ]}
>
  {#if $educations.status === "idle" || $educations.status === "loading"}
    <Loader />
  {:else if $educations.status === "error"}
    <p class="p-4 text-center text-pink-200" role="alert">
      {$educations.error}
    </p>
  {:else}
    {#each $educations.data as {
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
    {/each}
  {/if}
</section>
