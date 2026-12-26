#!/usr/bin/env bash
# Scan a release's installers on VirusTotal and add the results to its notes.
#
# The builds aren't code-signed, so each release links an independent scan of
# every installer. Runs after the release is published; a failure here never
# affects the release itself (the workflow step continues on error).
#
# Env: VT_API_KEY (VirusTotal API key; without it this does nothing),
#      GH_TOKEN (Contents read/write on the releases repo), RELEASES_REPO, TAG.
set -euo pipefail

if [ -z "${VT_API_KEY:-}" ]; then
  echo "::notice::VIRUSTOTAL_API_KEY isn't set; skipping the VirusTotal scan."
  exit 0
fi

dir=$(mktemp -d)
gh release download "$TAG" --repo "$RELEASES_REPO" --dir "$dir" \
  --pattern '*.dmg' --pattern '*-setup.exe' --pattern '*.msi'

API=https://www.virustotal.com/api/v3
vt() { curl -sS --fail-with-body --retry 3 -H "x-apikey: $VT_API_KEY" "$@"; }
# The free API allows 4 requests a minute.
pause() { sleep 16; }

# Per installer, in $meta: <name>.sha (SHA-256), .id (analysis), .res (result).
meta="$dir/.meta"
mkdir -p "$meta"
installers=()
for f in "$dir"/*; do
  [ -f "$f" ] && installers+=("$(basename "$f")")
done
[ "${#installers[@]}" -gt 0 ] || { echo "::warning::No installers found in $TAG."; exit 0; }

for name in "${installers[@]}"; do
  shasum -a 256 "$dir/$name" | cut -d' ' -f1 >"$meta/$name.sha"
  # Installers are over 32 MB, so they go to a one-off upload address.
  url=$(vt "$API/files/upload_url" | jq -r .data)
  pause
  vt -F "file=@$dir/$name" "$url" | jq -r .data.id >"$meta/$name.id"
  pause
  echo "Uploaded $name ($(cat "$meta/$name.sha"))"
done

# Wait for each analysis (large files take a few minutes), up to 30 minutes.
deadline=$((SECONDS + 1800))
while :; do
  pending=0
  for name in "${installers[@]}"; do
    [ -f "$meta/$name.res" ] && continue
    r=$(vt "$API/analyses/$(cat "$meta/$name.id")")
    pause
    if [ "$(jq -r .data.attributes.status <<<"$r")" = completed ]; then
      # Report the file's latest result, the one its VirusTotal page shows.
      # Re-uploading a known file can return its first analysis, which would
      # ignore a later reanalysis; fall back to this upload's analysis.
      stats=$(jq .data.attributes.stats <<<"$r")
      latest=$(vt "$API/files/$(cat "$meta/$name.sha")" | jq '.data.attributes.last_analysis_stats // empty') || latest=
      pause
      [ -n "$latest" ] && stats=$latest
      # Engines that gave a verdict; "flagged" is malicious or suspicious.
      flagged=$(jq '.malicious + .suspicious' <<<"$stats")
      total=$(jq '.malicious + .suspicious + .undetected + .harmless' <<<"$stats")
      echo "$flagged of $total engines flagged it" >"$meta/$name.res"
      echo "$name: $(cat "$meta/$name.res")"
    else
      pending=1
    fi
  done
  [ "$pending" = 0 ] && break
  if [ "$SECONDS" -gt "$deadline" ]; then
    echo "::warning::Some VirusTotal analyses were still running; linking them anyway."
    break
  fi
done

section="<!-- virustotal -->
### VirusTotal

The installers aren't code-signed, so here is an independent scan of each by
VirusTotal's antivirus engines:

| File | Result |
| --- | --- |"
for name in "${installers[@]}"; do
  res=$(cat "$meta/$name.res" 2>/dev/null || echo "scan in progress")
  section+=$'\n'"| [\`$name\`](https://www.virustotal.com/gui/file/$(cat "$meta/$name.sha")) | $res |"
done

# Replace an earlier VirusTotal section (a re-run), keep the rest of the notes.
body=$(gh release view "$TAG" --repo "$RELEASES_REPO" --json body --jq .body)
body=${body%%<!-- virustotal -->*}
while [[ $body == *$'\n' ]]; do body=${body%$'\n'}; done
printf '%s\n\n%s\n' "$body" "$section" >"$dir/notes.md"
gh release edit "$TAG" --repo "$RELEASES_REPO" --notes-file "$dir/notes.md"
echo "Added the VirusTotal results to the $TAG release notes."
