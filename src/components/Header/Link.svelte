<script lang="ts">
import type { Snippet } from "svelte";
import { Link } from "svelte-routing";

interface Props {
  children?: Snippet;
  to: string;
}

let { to, children }: Props = $props();

const getProps = ({ isCurrent }: { isCurrent: boolean }) => ({
  class: `flex justify-center items-center p-3 rounded-xl bg-indigo-900 nav-link${
    isCurrent ? " nav-link--active" : ""
  }`,
});
</script>

<Link {getProps} {to}>{@render children?.()}</Link>
