<script lang="ts">
import { quintInOut as easing } from "svelte/easing";
import { slide } from "svelte/transition";

import { type AppRoute, ROUTES } from "../../routes.ts";
import Link from "./Link.svelte";

interface Props {
  class?: string;
  onclick?: () => void;
  routes?: readonly AppRoute[];
}

let { class: className = "", onclick, routes = ROUTES }: Props = $props();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<!-- biome-ignore lint/a11y/useKeyWithClickEvents: links inside nav are keyboard accessible -->
<nav
  class={className}
  {onclick}
  transition:slide|global={{ duration: 300, easing }}
>
  {#each routes as route (route.to)}
    <Link to={route.to}>{route.title}</Link>
  {/each}
  <div></div>
</nav>
