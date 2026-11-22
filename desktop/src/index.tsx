/* @refresh reload */
import { render } from "@solidjs/web";
import App from "./App";

// Platform-specific styling hooks (e.g. Windows scrollbars in App.css).
if (/Win/i.test(navigator.platform)) document.documentElement.dataset.platform = "windows";

render(() => <App />, document.getElementById("root") as HTMLElement);
