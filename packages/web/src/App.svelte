<script lang="ts">
import CookieConsent from "./components/CookieConsent.svelte";
import Education from "./components/Education/index.svelte";
import Head from "./components/Head.svelte";
import Header from "./components/Header/index.svelte";
import Skills from "./components/Skills/index.svelte";
import Sunset from "./components/Sunset.svelte";
import Work from "./components/Work/index.svelte";
import { type ResumeData, resumeData } from "./resumeData.ts";
import { router } from "./router.svelte.ts";
import { ROUTES, titleForPath } from "./routes.ts";

interface Props {
  data?: ResumeData;
}

let { data = resumeData }: Props = $props();

const activeTitle = $derived(titleForPath(router.pathname));
</script>

<Head title={activeTitle} />
<Header routes={ROUTES} title={activeTitle} />

<main
  class="flex-1 w-full rounded-2xl font-sans text-white mx-auto overflow-y-auto border border-purple-200 border-neon"
>
  {#if router.pathname === "/education"}
    <Education {data} />
  {:else if router.pathname === "/skills"}
    <Skills {data} />
  {:else}
    <Work {data} />
  {/if}
</main>

<Sunset />
<CookieConsent />
