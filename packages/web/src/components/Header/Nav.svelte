<script lang="ts">
import { quintInOut as easing } from "svelte/easing";
import { slide } from "svelte/transition";

import Link from "./Link.svelte";

interface Props {
  class?: string;
  onclick?: () => void;
}

let { class: className = "", onclick }: Props = $props();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<!-- biome-ignore lint/a11y/useKeyWithClickEvents: links inside nav are keyboard accessible -->
<nav class={className} {onclick} transition:slide={{ duration: 300, easing }}>
  <Link to="/">Work</Link>
  <Link to="education">Education</Link>
  <Link to="skills">Skills</Link>
  <Link to="interests">Interests</Link>
  <div></div>
</nav>
