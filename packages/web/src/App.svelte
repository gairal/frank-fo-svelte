<script lang="ts">
import { Router } from "svelte-routing";

import Shell from "./components/Shell.svelte";
import { type ResumeData, resumeData } from "./resumeData.ts";

interface Props {
  data?: ResumeData;
}

let { data = resumeData }: Props = $props();
</script>

<Router>
  <Shell {data} />
</Router>
