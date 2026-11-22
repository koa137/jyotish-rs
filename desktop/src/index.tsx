/* @refresh reload */
import { render } from "@solidjs/web";
import App from "./App";
import { IS_WINDOWS } from "./lib/platform";

// Platform-specific styling hooks (e.g. Windows scrollbars in App.css).
if (IS_WINDOWS) document.documentElement.dataset.platform = "windows";

render(() => <App />, document.getElementById("root") as HTMLElement);
