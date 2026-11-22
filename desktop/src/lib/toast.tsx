import { createSignal, For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";

export type ToastKind = "info" | "success" | "error";
type Toast = {
  id: number;
  message: string;
  kind: ToastKind;
  action?: { label: string; run: () => void };
  leaving: boolean;
};

// The app renders on the client only, so one module-level list serves it.
const [toasts, setToasts] = createSignal<Toast[]>([]);
let nextId = 0;
const timers = new Map<number, number>();

const LEAVE_MS = 180;

function dismiss(id: number) {
  clearTimeout(timers.get(id));
  timers.delete(id);
  setToasts((ts) => ts.map((t) => (t.id === id ? { ...t, leaving: true } : t)));
  setTimeout(() => setToasts((ts) => ts.filter((t) => t.id !== id)), LEAVE_MS);
}

function arm(id: number, ms: number) {
  clearTimeout(timers.get(id));
  timers.set(id, setTimeout(() => dismiss(id), ms) as unknown as number);
}

/** Show a short notification at the bottom of the window. Errors and toasts
 * with an action stay longer; hovering one keeps it open. */
export function toast(message: string, opts: { kind?: ToastKind; action?: { label: string; run: () => void } } = {}) {
  const id = nextId++;
  const kind = opts.kind ?? "info";
  // Keep the stack short: the oldest goes when a fourth arrives.
  setToasts((ts) => [
    ...ts.filter((t) => !t.leaving).slice(-2),
    { id, message, kind, action: opts.action, leaving: false },
  ]);
  arm(id, kind === "error" || opts.action ? 6000 : 2800);
}

const ICON: Record<ToastKind, string> = { info: "•", success: "✓", error: "!" };

/** The toast stack; render once, near the root. */
export function Toaster(): JSX.Element {
  return (
    <div class="pointer-events-none fixed bottom-5 left-1/2 z-[200] flex -translate-x-1/2 flex-col items-center gap-2">
      <For each={toasts()} keyed={(t) => t.id}>
        {(t) => (
          <div
            role="status"
            class={[
              "toast pointer-events-auto flex min-w-[220px] max-w-[min(520px,90vw)] items-center gap-2.5 rounded-xl border bg-panel px-3.5 py-2 text-[0.84rem] text-fg shadow-[var(--shadow)]",
              t().kind === "error" ? "border-error/50" : "border-line-strong",
              { "toast-leave": t().leaving },
            ]}
            onMouseEnter={() => clearTimeout(timers.get(t().id))}
            onMouseLeave={() => arm(t().id, 2000)}
          >
            <span
              class={[
                "flex h-5 w-5 shrink-0 items-center justify-center rounded-full text-[0.72rem] font-bold",
                t().kind === "error" ? "bg-error/15 text-error" : "bg-accent-soft text-accent",
              ]}
            >
              {ICON[t().kind]}
            </span>
            <span class="flex-1">{t().message}</span>
            <Show when={t().action}>
              {(a) => (
                <button
                  class="rounded-md px-2 py-0.5 text-[0.8rem] font-semibold text-accent hover:bg-accent-soft"
                  onClick={() => {
                    a().run();
                    dismiss(t().id);
                  }}
                >
                  {a().label}
                </button>
              )}
            </Show>
            <button class="px-1 text-faint hover:text-fg" aria-label="Dismiss" onClick={() => dismiss(t().id)}>
              ✕
            </button>
          </div>
        )}
      </For>
    </div>
  );
}
