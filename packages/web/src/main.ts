import { registerSW } from "virtual:pwa-register";
import { mount } from "svelte";

import App from "./App.svelte";
import "./app.css";
import "./scss/global.scss";

registerSW();

// biome-ignore lint/style/noDefaultExport: exception
export default mount(App, { target: document.body });
