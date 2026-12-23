<script lang="ts">
import { Route, useLocation } from "svelte-routing";

import { type ResumeData, resumeData } from "../resumeData.ts";
import { ROUTES, titleForPath } from "../routes.ts";
import CookieConsent from "./CookieConsent.svelte";
import Education from "./Education/index.svelte";
import Head from "./Head.svelte";
import Header from "./Header/index.svelte";
import Skills from "./Skills/index.svelte";
import Sunset from "./Sunset.svelte";
import Work from "./Work/index.svelte";

interface Props {
  data?: ResumeData;
}

let { data = resumeData }: Props = $props();

const location = useLocation();
const activeTitle = $derived(titleForPath($location.pathname));
</script>

<Head title={activeTitle} />
<Header routes={ROUTES} title={activeTitle} />

<main
  class="flex-1 w-full rounded-2xl font-sans text-white mx-auto overflow-y-auto border border-purple-200 border-neon"
>
  <Route path="/"><Work {data} /></Route>
  <Route path="education"><Education {data} /></Route>
  <Route path="skills"><Skills {data} /></Route>
</main>

<Sunset />
<CookieConsent />
