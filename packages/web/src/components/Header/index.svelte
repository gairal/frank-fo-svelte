<script lang="ts">
import { handleRouteClick } from "../../router.svelte.ts";

import { type AppRoute, ROUTES } from "../../routes.ts";
import Menu from "./Menu.svelte";
import More from "./More.svelte";
import Nav from "./Nav.svelte";

interface Props {
  routes?: readonly AppRoute[];
  title?: string;
}

let { routes = ROUTES, title = "" }: Props = $props();

let expanded = $state(false);

const handleClick = () => {
  expanded = !expanded;
};
</script>

<header
  class="relative w-full rounded-2xl mx-auto px-3 sm:px-4 mb-4 sm:mb-6 md:mb-8 text-white border-4 border-purple-200 font-cursive border-neon"
>
  <div class="h-20 flex items-center justify-between">
    <a
      class="md:flex-1 text-2xl sm:text-3xl md:text-4xl text-purple-200 text-neon"
      href="/"
      onclick={(event) => handleRouteClick(event, "/")}
      >frank g.</a
    >
    <h1
      class="md:absolute md:inset-x-0 top-[4.6rem] md:top-[4.2rem] lg:top-[3.6rem] flex justify-center text-4xl sm:text-5xl md:text-6xl lg:text-7xl font-cursive text-neon text-white z-10"
    >
      {title}
    </h1>
    <Nav class="hidden md:flex space-x-4 z-20" {routes} />
    <div>
      <Menu onclick={handleClick} />
      <More />
    </div>
  </div>
  {#if expanded}
    <Nav
      class="flex flex-col md:hidden space-y-4"
      onclick={handleClick}
      {routes}
    />
  {/if}
</header>

<style>
a {
  animation: flicker 1.5s infinite alternate;
}

h1 {
  animation: pulsate 1.5s infinite alternate;
}
</style>
