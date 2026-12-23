<script lang="ts">
interface Props {
  title: string;
}

let { title }: Props = $props();

const pageTitle = $derived(
  title ? `Frank Gairal \u2014 ${title}` : "Frank Gairal",
);

$effect(() => {
  document.title = pageTitle;
});
</script>

<svelte:head>
  <title>{pageTitle}</title>
</svelte:head>
