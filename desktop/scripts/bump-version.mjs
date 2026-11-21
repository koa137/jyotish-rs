// Set the app's version everywhere it's recorded: tauri.conf.json (what the
// updater compares), package.json and the desktop crate's Cargo.toml.
//
//   bun scripts/bump-version.mjs 0.2.0
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const version = process.argv[2];
if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version ?? "")) {
  console.error("usage: bun scripts/bump-version.mjs <major.minor.patch>");
  process.exit(1);
}
const root = join(dirname(fileURLToPath(import.meta.url)), "..");

const editJson = (path, set) => {
  const file = join(root, path);
  const data = JSON.parse(readFileSync(file, "utf8"));
  set(data);
  writeFileSync(file, JSON.stringify(data, null, 2) + "\n");
};
editJson("src-tauri/tauri.conf.json", (c) => (c.version = version));
editJson("package.json", (p) => (p.version = version));

const cargo = join(root, "src-tauri/Cargo.toml");
const before = readFileSync(cargo, "utf8");
const after = before.replace(/^version = "[^"]*"/m, `version = "${version}"`);
if (after === before && !before.includes(`version = "${version}"`)) throw new Error("no version line in Cargo.toml");
writeFileSync(cargo, after);

console.log(`jyotish-rs is now ${version}. Next: commit, merge, then tag v${version} on main.`);
