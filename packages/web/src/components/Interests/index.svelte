<script lang="ts">
import { onMount } from "svelte";

import { fetchData } from "../../fetch.ts";
import { interests, isMapReady, title, travels } from "../../stores/index.ts";
import Loader from "../Loader.svelte";
import MapComponent from "../Map.svelte";

onMount(() => {
  title.set("Interests");

  if ($travels.length === 0) {
    Promise.all([
      fetchData("interests", interests),
      fetchData("travels", travels),
    ]);
  }
});
</script>

<section class="h-full flex flex-col">
  {#if $isMapReady}
    <MapComponent />
  {/if}
  <div class="flex-1 p-4 flex justify-center items-center">
    {#if $interests.length > 0}
      <ul class="text-center font-semibold">
        {#each $interests as { description, label } (label)}
          <li title={description}>
            {label}
          </li>
        {/each}
        <li>...</li>
      </ul>
    {:else}
      <Loader />
    {/if}
  </div>
</section>
