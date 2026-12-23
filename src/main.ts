import { registerSW } from "virtual:pwa-register";
import { mount } from "svelte";

import App from "./App.svelte";
import { isMapReady } from "./stores/appStore.ts";
import "./app.css";
import "./scss/global.scss";

registerSW();

// @ts-expect-error adding initMap onto the window
globalThis.initMap = () => isMapReady.set(true);

// biome-ignore lint/style/noDefaultExport: exception
export default mount(App, { target: document.body });
