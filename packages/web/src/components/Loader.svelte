<div aria-busy="true" class="h-full flex items-center" role="alert">
  <div class="loader relative text-pink-500 text-xs">Loading...</div>
</div>

<style>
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
  width: 1em;
  height: 4em;
  background-color: var(--color-pink-500);
  animation: loading 1s infinite ease-in-out;
}

.loader {
  margin: 88px auto;
  text-indent: -9999em;
  transform: translateZ(0);
  animation-delay: -0.16s;
}

.loader:before,
.loader:after {
  position: absolute;
  top: 0;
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
