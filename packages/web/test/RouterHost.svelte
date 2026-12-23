<script lang="ts">
import { Router } from "svelte-routing";

import Header from "../src/components/Header/index.svelte";
import { type AppRoute, ROUTES } from "../src/routes.ts";

interface Props {
  routes?: readonly AppRoute[];
  title?: string;
}

let { routes = ROUTES, title = "Work" }: Props = $props();
</script>

<Router>
  <Header {routes} {title} />
</Router>
