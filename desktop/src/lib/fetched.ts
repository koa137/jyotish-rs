import { createEffect, createSignal } from "solid-js";

export type Fetched<T> = (() => T | undefined) & { readonly loading: boolean };

/** A value fetched whenever `source` changes — Solid 1's `createResource`
 * shape: no fetch while the source is null/undefined/false, the last value
 * stays on screen while the next one loads, and a slower stale reply never
 * overwrites a newer one. A rejected fetch leaves the value as it was. */
export function createFetched<S, T>(
  source: () => S | null | undefined | false,
  fetcher: (s: S) => Promise<T>,
): Fetched<T> {
  const [value, setValue] = createSignal<T | undefined>(undefined);
  const [loading, setLoading] = createSignal(false);
  let run = 0;
  createEffect(source, (s) => {
    // An empty source also makes a reply still in flight stale.
    if (s === null || s === undefined || s === false) {
      ++run;
      setLoading(false);
      return;
    }
    const id = ++run;
    setLoading(true);
    fetcher(s).then(
      (v) => {
        if (id !== run) return;
        setValue(() => v);
        setLoading(false);
      },
      () => {
        if (id === run) setLoading(false);
      },
    );
  });
  const read = () => value();
  Object.defineProperty(read, "loading", { get: loading });
  return read as Fetched<T>;
}
