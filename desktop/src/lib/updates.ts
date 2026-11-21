import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { toast } from "./toast";

let busy = false;

/** Download and install `update` (verified against the bundled public key),
 * then restart into the new version. */
async function install(update: Update) {
  if (busy) return;
  busy = true;
  toast(`Downloading jyotish-rs ${update.version}…`);
  try {
    let total = 0;
    let got = 0;
    let lastPct = 0;
    await update.downloadAndInstall((e) => {
      if (e.event === "Started") total = e.data.contentLength ?? 0;
      else if (e.event === "Progress" && total) {
        got += e.data.chunkLength;
        const pct = Math.floor((got / total) * 100);
        if (pct >= lastPct + 25 && pct < 100) {
          lastPct = pct;
          toast(`Downloading update… ${pct}%`);
        }
      }
    });
    toast("Update installed. Restarting…", { kind: "success" });
    await relaunch();
  } catch (err) {
    toast(`Couldn't install the update: ${err}`, { kind: "error" });
  } finally {
    busy = false;
  }
}

/** Look for a newer release. `quiet` (the check at startup) says nothing
 * unless an update is found; from the menu it reports every outcome. */
export async function checkForUpdates(quiet = false) {
  if (busy) return;
  try {
    const update = await check();
    if (!update) {
      if (!quiet) toast("You're on the latest version.", { kind: "success" });
      return;
    }
    toast(`jyotish-rs ${update.version} is available.`, {
      action: { label: "Install & restart", run: () => void install(update) },
    });
  } catch (err) {
    if (!quiet) toast(`Couldn't check for updates: ${err}`, { kind: "error" });
  }
}
