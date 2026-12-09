/** Call `fn` at once, then at most once every `ms` while calls keep coming,
 * and once more after the last call, so the final input always lands. */
export function throttle(fn: () => void, ms: number): () => void {
  let last = -Infinity;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const run = () => {
    timer = undefined;
    last = Date.now();
    fn();
  };
  return () => {
    const wait = last + ms - Date.now();
    if (wait <= 0 && timer === undefined) return run();
    if (timer === undefined) timer = setTimeout(run, Math.max(0, wait));
  };
}
