/** Guards async replies so a slow, older request can't overwrite a newer one:
 * `const isLatest = next()` when sending, then apply the reply only while
 * `isLatest()`. `next.cancel()` makes every request in flight stale. */
export function latestOnly(): (() => () => boolean) & { cancel: () => void } {
  let n = 0;
  const next = () => {
    const id = ++n;
    return () => id === n;
  };
  return Object.assign(next, { cancel: () => void ++n });
}
