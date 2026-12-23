<div aria-busy="true" class="h-full flex items-center" role="alert">
  <div class="loader">Loading...</div>
</div>

<style>
@reference "tailwindcss";

@keyframes loading {
  0%,
  80%,
  100% {
    height: 4em;
    box-shadow: 0 0;
  }
  40% {
    height: 5em;
    box-shadow: 0 -2em;
  }
}

.loader,
.loader:before,
.loader:after {
  @apply bg-pink-500;
  width: 1em;
  height: 4em;
  animation: loading 1s infinite ease-in-out;
}

.loader {
  @apply relative text-pink-500 text-xs;
  margin: 88px auto;
  text-indent: -9999em;
  transform: translateZ(0);
  animation-delay: -0.16s;
}

.loader:before,
.loader:after {
  @apply absolute top-0;
  content: "";
}

.loader:before {
  left: -1.5em;
  animation-delay: -0.32s;
}

.loader:after {
  left: 1.5em;
}
</style>
