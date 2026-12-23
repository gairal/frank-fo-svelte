<script lang="ts">
import { title } from "../stores/appStore.ts";

const pageTitle = $derived(
  $title ? `Frank Gairal \u2014 ${$title}` : "Frank Gairal",
);

$effect(() => {
  document.title = pageTitle;
});
</script>

<svelte:head>
  <title>{pageTitle}</title>
  <script
    async
    defer
    src="https://maps.googleapis.com/maps/api/js?key=AIzaSyCVZYWskW77D4KBnltvWzEShaaiTUx3SwA&callback=initMap"
  >
  </script>
</svelte:head>
