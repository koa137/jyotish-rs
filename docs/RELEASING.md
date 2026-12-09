# Releasing jyotish-rs

Installers for macOS (universal `.dmg`) and Windows (NSIS `.exe` and `.msi`) are built by
`.github/workflows/release.yml` and published, with the updater manifest `latest.json`, to the
public [koa137/jyotish-rs-releases](https://github.com/koa137/jyotish-rs-releases) repo.
Installed apps check that manifest at launch and from **Check for Updates…** in the app menu,
and only install updates signed with the project's updater key.

To cut a release:

```sh
cd desktop
bun scripts/bump-version.mjs 0.2.0   # tauri.conf.json, package.json, Cargo.toml
# add a "## [0.2.0] - YYYY-MM-DD" section to CHANGELOG.md (required)
# commit on a branch, open a PR and merge it, then tag main:
git checkout main && git pull
git tag v0.2.0 && git push origin v0.2.0
```

The tag starts the workflow: it takes the version's section of `CHANGELOG.md` as the release
notes (and the in-app update's notes), refusing to release without one, creates a draft release, builds both platforms, uploads the
installers and `latest.json`, then publishes the release. It can also be re-run for an existing
tag from the Actions tab.

One-time setup (repo secrets):

| Secret | Value |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | the updater private key, `~/.tauri/jyotish-rs.key` |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | its password, `~/.tauri/jyotish-rs.key.password` |
| `RELEASES_TOKEN` | a fine-grained token with *Contents: read and write* on `jyotish-rs-releases` |
| `VIRUSTOTAL_API_KEY` | optional: the API key of a free VirusTotal account (Profile → API key) |

Keep a backup of the updater key: without it, installed apps can't receive further updates.
The installers aren't yet signed with Apple or Microsoft certificates, so macOS and Windows each
ask once before the first launch (see the releases repo's README).

Because they're unsigned, each release's installers are also scanned on VirusTotal after it is
published (`.github/workflows/virustotal.yml`): the results and links are added to the release
notes, and the website links each download's report. To scan an existing release, run the
**VirusTotal** workflow by hand with its tag. Without `VIRUSTOTAL_API_KEY` the scan is skipped.
