<script lang="ts">
import MenuIcon from "../icons/MenuIcon.svelte";

interface Props {
  onclick?: () => void;
}

let { onclick }: Props = $props();
</script>

<button
  aria-label="menu"
  class="p-3 rounded-full hover:bg-pink-500 md:hidden z-20"
  {onclick}
  type="button"
>
  <MenuIcon />
</button>
