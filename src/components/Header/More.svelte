<script lang="ts">
import { fade } from "svelte/transition";

import { BUCKET_URL } from "../../constants";
import BuildIcon from "../icons/BuildIcon.svelte";
import EmailIcon from "../icons/EmailIcon.svelte";
import GithubIcon from "../icons/GithubIcon.svelte";
import LinkIcon from "../icons/LinkIcon.svelte";
import MoreIcon from "../icons/MoreIcon.svelte";
import ResumeIcon from "../icons/ResumeIcon.svelte";

let showMore = $state(false);
let button: HTMLButtonElement;
let menu: HTMLUListElement | undefined = $state();

const toggleMore = () => {
  showMore = !showMore;
};

const handleWindowClick = (event: MouseEvent) => {
  const target = event.target as Node | null;
  if (
    showMore &&
    target &&
    !menu?.contains(target) &&
    !button?.contains(target)
  ) {
    showMore = false;
  }
};
</script>

<svelte:window onclick={handleWindowClick} />

<button
  aria-label="more"
  bind:this={button}
  class="p-3 rounded-full hover:bg-pink-500 z-20"
  type="button"
  onclick={toggleMore}
>
  <MoreIcon />
</button>

{#if showMore}
  <ul
    bind:this={menu}
    class="absolute px-4 py-2 bg-indigo-900 border-neon top-16 right-5 z-20"
    transition:fade={{ duration: 200 }}
  >
      <li class="hover:text-pink-500">
        <a
          aria-label="frank@gairal.com"
          class="flex w-full p-3 justify-between"
          href="mailto:frank@gairal.com"
          rel="noopener noreferrer"
          tabindex="0"
          target="_blank"
          title="frank@gairal.com"
          ><EmailIcon class="fill-current" fill="" /><span class="ml-2"
            >frank@gairal.com</span
          ></a
        >
      </li>
      <li class="hover:text-pink-500">
        <a
          aria-label="LinkedIn"
          class="flex w-full p-3 justify-between"
          href="https://linkedin.com/in/gairal"
          rel="noopener noreferrer"
          tabindex="-1"
          target="_blank"
          title="LinkedIn"><LinkIcon class="fill-current" fill="" />LinkedIn</a
        >
      </li>
      <li class="hover:text-pink-500">
        <a
          class="flex w-full p-3 justify-between"
          href="{BUCKET_URL}/pdf/frank.gairal.pdf"
          download=""
          target="_blank"
          rel="noopener noreferrer"
          title="CV"
          tabindex="-1"><ResumeIcon class="fill-current" fill="" />resume.pdf</a
        >
      </li>
      <li class="hover:text-pink-500">
        <a
          aria-label="Github"
          class="flex w-full p-3 justify-between"
          href="https://github.com/gairal"
          target="_blank"
          rel="noopener noreferrer"
          title="Github"
          tabindex="-1"><GithubIcon class="fill-current" fill="" />Github</a
        >
      </li>
      <li
        class="flex w-full p-3 justify-between hover:text-pink-500 border-t border-t-pink-500"
      >
        <BuildIcon class="fill-current" fill="" />v5.0.0-svelte
      </li>
    </ul>
{/if}
