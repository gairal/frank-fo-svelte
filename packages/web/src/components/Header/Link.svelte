<script lang="ts">
import type { Snippet } from "svelte";

import { handleRouteClick, router } from "../../router.svelte.ts";

interface Props {
  children?: Snippet;
  to: string;
}

let { to, children }: Props = $props();

const isCurrent = $derived(router.pathname === to);
</script>

<a
  aria-current={isCurrent ? "page" : undefined}
  class={[
    "flex justify-center items-center p-3 rounded-xl bg-indigo-900 nav-link",
    isCurrent && "nav-link--active",
  ]}
  href={to}
  onclick={(event) => handleRouteClick(event, to)}
  >{@render children?.()}</a
>
