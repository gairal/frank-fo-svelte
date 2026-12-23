<script lang="ts">
import { onMount } from "svelte";

import { type ResumeData, resumeData } from "../../resumeData.ts";
import Loader from "../Loader.svelte";
import Skill from "./Skill.svelte";

interface Props {
  data?: ResumeData;
}

let { data = resumeData }: Props = $props();

const skills = $derived(data.skills);

onMount(() => {
  data.load("skills");
});
</script>

<section
  class={[
    "p-4 pb-0",
    { "h-full": $skills.status === "idle" || $skills.status === "loading" },
  ]}
>
  {#if $skills.status === "idle" || $skills.status === "loading"}
    <Loader />
  {:else if $skills.status === "error"}
    <p class="p-4 text-center text-pink-200" role="alert">{$skills.error}</p>
  {:else if $skills.data.length > 0}
    <div class="columns-1 md:columns-2 lg:columns-3 xl:columns-4">
      {#each $skills.data as category (category.label)}
        <Skill {category} />
      {/each}
    </div>
  {/if}
</section>
