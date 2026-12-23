<script lang="ts">
import { onMount } from "svelte";

import { travels } from "../stores/apiStore.ts";

let container: HTMLDivElement | undefined = $state();
let map = $state<google.maps.Map>();
onMount(() => {
  if (!container) {
    return;
  }
  map = new globalThis.google.maps.Map(container, {
    backgroundColor: "#5271ff",
    center: { lat: 48.856_149, lng: 2.338_638_3 },
    clickableIcons: false,
    // biome-ignore lint/style/useNamingConvention: exception
    disableDefaultUI: true,
    gestureHandling: "none",
    mapId: "2c0abd81847fd58d",
    zoom: 8,
  });
});

const travel = (index = 0) => {
  const current = $travels[index];
  if (!(current && map)) {
    return;
  }
  const { place, coordinates } = current;

  const position = new google.maps.LatLng({
    lat: coordinates.latitude,
    lng: coordinates.longitude,
  });

  // biome-ignore lint/correctness/noUnusedInstantiation: Marker attaches to map on construction
  new google.maps.Marker({
    animation: google.maps.Animation.DROP,
    map,
    position,
    title: place,
  });

  map.setCenter(position);

  setTimeout(() => travel(index + 1), 2000);
};

$effect(() => {
  if (map && $travels.length > 0) {
    travel();
  }
});
</script>

<div class="w-full h-1/3" bind:this={container}></div>
