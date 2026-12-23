<script lang="ts">
import type { Snippet } from "svelte";
import { Link } from "svelte-routing";
import type { GetPropsParams } from "svelte-routing/types/Link";

interface Props {
  to: string;
  children?: Snippet;
}

let { to, children }: Props = $props();

const getProps = ({ isCurrent }: GetPropsParams) => ({
  class: `flex justify-center items-center p-3 rounded-xl bg-indigo-900 nav-link${
    isCurrent ? " nav-link--active" : ""
  }`,
});
</script>

<Link {to} {getProps}>{@render children?.()}</Link>
