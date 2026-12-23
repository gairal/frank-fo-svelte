<script lang="ts">
import { onMount } from "svelte";

import { fetchData } from "../../fetch.ts";
import { skills, title } from "../../stores/index.ts";
import Loader from "../Loader.svelte";
import Skill from "./Skill.svelte";

onMount(() => {
  title.set("Skills");

  if ($skills.length === 0) {
    fetchData("skills", skills);
  }
});
</script>

<section class={["p-4 pb-0", { "h-full": $skills.length === 0 }]}>
  {#if $skills.length > 0}
    <div class="columns-1 md:columns-2 lg:columns-3 xl:columns-4">
      {#each $skills as category (category.label)}
        <Skill {category} />
      {/each}
    </div>
  {:else}
    <Loader />
  {/if}
</section>
