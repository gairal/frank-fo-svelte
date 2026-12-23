<script lang="ts">
import { quartOut as easing } from "svelte/easing";

interface Props {
  level: number;
}

let { level }: Props = $props();

const expand = (
  _node: Element,
  { duration, width }: { duration: number; width: number },
) => ({
  css: (t: number) => `width: ${width * t}%;`,
  duration,
  easing,
});
</script>

<div
  class="absolute h-full bg-pink-500 rounded-r-sm transition-all ease-in-out delay-1000"
  style:width={`${level}%`}
  in:expand|global={{ duration: level * 10, width: level }}
></div>
