import { normalizePath } from "./routes.ts";

class RouterState {
  pathname = $state(normalizePath(globalThis.location.pathname));

  constructor() {
    globalThis.addEventListener("popstate", () => {
      this.sync();
    });
  }

  navigate(to: string): void {
    const normalized = normalizePath(to);
    if (normalized === this.pathname) {
      return;
    }

    globalThis.history.pushState({}, "", normalized);
    this.pathname = normalized;
  }

  sync(): void {
    this.pathname = normalizePath(globalThis.location.pathname);
  }
}

export const router = new RouterState();

export const handleRouteClick = (event: MouseEvent, to: string): void => {
  if (
    event.defaultPrevented ||
    event.button !== 0 ||
    event.metaKey ||
    event.ctrlKey ||
    event.shiftKey ||
    event.altKey
  ) {
    return;
  }

  event.preventDefault();
  router.navigate(to);
};
