<script lang="ts">
import type { Snippet } from "svelte";

interface Props {
  children?: Snippet;
  class?: string;
}

let { class: className = "", children }: Props = $props();
</script>

<h2 class={`text-purple-200 text-xl font-bold ${className}`}>
  {@render children?.()}
</h2>
