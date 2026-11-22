import { createSignal, For, onSettled, Show } from "solid-js";
import { Portal, type JSX } from "@solidjs/web";
import { invoke } from "@tauri-apps/api/core";

/** A menu entry, as the Rust menu describes it (`nav_menu_model`). */
type NavItem =
  | { kind: "item"; id: string; text: string; enabled: boolean }
  | { kind: "check"; id: string; text: string; enabled: boolean; checked: boolean }
  | { kind: "submenu"; text: string; enabled: boolean; items: NavItem[] }
  | { kind: "separator" };

const MENUS = [
  ["file", "File"],
  ["view", "View"],
  ["calculation", "Calculation"],
] as const;

const MAC = /Mac/i.test(navigator.platform);
const SHORTCUTS: Record<string, string> = {
  new_chart: "N",
  open_chart: "O",
  save_chart: "S",
  __close_window: "W",
};
const shortcut = (id: string) => (SHORTCUTS[id] ? (MAC ? "⌘" : "Ctrl+") + SHORTCUTS[id] : "");

/** The app's own menu bar across the top of the window. The menus' items and
 * checkmarks come from the native menu (built in Rust), and picking one acts
 * exactly as picking it there would; only the drawing is the app's. */
export function MenuBar(): JSX.Element {
  const [open, setOpen] = createSignal<{ name: string; x: number; y: number; items: NavItem[] } | null>(null);
  let bar!: HTMLElement;
  // When hovering last switched menus: a click straight after (on the menu it
  // opened) shouldn't close it again.
  let hoveredAt = 0;

  const show = async (name: string, el: HTMLElement) => {
    const r = el.getBoundingClientRect();
    const items = await invoke<NavItem[]>("nav_menu_model", { name });
    setOpen({ name, x: r.left, y: r.bottom + 4, items });
  };
  const close = () => setOpen(null);
  const pick = (id: string) => {
    close();
    void invoke("activate_nav_item", { id });
  };

  onSettled(() => {
    const away = (e: PointerEvent) => {
      const t = e.target as Element;
      if (open() && !bar.contains(t) && !t.closest?.("[data-nav-menu]")) close();
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape" && open()) close();
    };
    const gone = () => open() && close();
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("keydown", esc);
    window.addEventListener("resize", gone);
    window.addEventListener("blur", gone);
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("keydown", esc);
      window.removeEventListener("resize", gone);
      window.removeEventListener("blur", gone);
    };
  });

  return (
    <nav
      ref={bar}
      class="sticky top-0 z-[90] flex h-11 shrink-0 items-center gap-1 border-b border-line bg-panel/85 px-3 backdrop-blur-md"
    >
      <span class="mr-3 flex items-center gap-2 pl-1 text-[0.86rem] font-semibold tracking-tight text-fg">
        <span
          class="grid h-6 w-6 place-items-center rounded-md bg-accent-soft text-[0.8rem] text-accent"
          aria-hidden="true"
        >
          ✦
        </span>
        jyotish-rs
      </span>
      <For each={MENUS}>
        {([id, label]) => (
          <button
            class={[
              "rounded-md px-2.5 py-1 text-[0.82rem] font-medium transition-colors",
              open()?.name === id
                ? "bg-accent-soft text-accent"
                : "text-muted hover:bg-panel-2 hover:text-fg active:bg-line",
            ]}
            aria-haspopup="menu"
            aria-expanded={open()?.name === id ? "true" : "false"}
            onClick={(e) => {
              if (open()?.name !== id) void show(id, e.currentTarget);
              else if (Date.now() - hoveredAt > 400) close();
            }}
            // Like a menu bar: with one menu open, hovering another opens it.
            onPointerEnter={(e) => {
              if (!open() || open()!.name === id) return;
              hoveredAt = Date.now();
              void show(id, e.currentTarget);
            }}
          >
            {label}
          </button>
        )}
      </For>
      <Show when={open()} keyed>
        {(m) => (
          <Portal>
            <Panel items={m.items} x={m.x} y={m.y} onPick={pick} />
          </Portal>
        )}
      </Show>
    </nav>
  );
}

/** One dropdown, or a submenu's flyout beside its row (`flip` is the x to
 * open at instead when there's no room on the right). */
function Panel(p: {
  items: NavItem[];
  x: number;
  y: number;
  flip?: number;
  onPick: (id: string) => void;
}): JSX.Element {
  // The open submenu: its row's index and where to put it.
  const [sub, setSub] = createSignal<{ i: number; x: number; y: number; flip: number } | null>(null);
  let timer: number | undefined;
  const later = (f: () => void) => {
    clearTimeout(timer);
    timer = window.setTimeout(f, 140);
  };

  // Keep the panel on screen: shift it up, or open a flyout to the left.
  const place = (el: HTMLDivElement) =>
    requestAnimationFrame(() => {
      const r = el.getBoundingClientRect();
      if (r.right > window.innerWidth - 8)
        el.style.left = `${Math.max(8, (p.flip ?? window.innerWidth - 8) - r.width)}px`;
      if (r.bottom > window.innerHeight - 8) el.style.top = `${Math.max(8, window.innerHeight - 8 - r.height)}px`;
      el.style.opacity = "1";
    });

  const ROW = "flex w-full items-center gap-2 rounded-md px-2 py-[0.3rem] text-left text-[0.8rem] whitespace-nowrap";

  return (
    <>
      <div
        data-nav-menu
        role="menu"
        ref={place}
        class="nav-menu fixed z-[130] max-h-[80vh] min-w-[13rem] max-w-[30rem] overflow-y-auto rounded-xl border border-line-strong bg-panel p-1 opacity-0 shadow-[var(--shadow)]"
        style={{ left: `${p.x}px`, top: `${p.y}px` }}
        onScroll={() => setSub(null)}
      >
        <For each={p.items}>
          {(it, i) => {
            if (it.kind === "separator") return <div class="mx-2 my-1 h-px bg-line" />;
            if (it.kind === "submenu")
              return (
                <button
                  role="menuitem"
                  aria-haspopup="menu"
                  disabled={!it.enabled}
                  class={[
                    ROW,
                    sub()?.i === i() ? "bg-accent-soft text-accent" : "text-fg hover:bg-panel-2",
                    "disabled:text-faint",
                  ]}
                  onPointerEnter={(e) => {
                    const r = e.currentTarget.getBoundingClientRect();
                    const at = { i: i(), x: r.right + 2, y: r.top - 5, flip: r.left - 2 };
                    later(() => setSub(at));
                  }}
                  onClick={(e) => {
                    const r = e.currentTarget.getBoundingClientRect();
                    clearTimeout(timer);
                    setSub({ i: i(), x: r.right + 2, y: r.top - 5, flip: r.left - 2 });
                  }}
                >
                  <span class="w-3.5 shrink-0" />
                  <span class="flex-1 truncate">{it.text}</span>
                  <svg width="6" height="10" viewBox="0 0 6 10" class="shrink-0 text-faint" aria-hidden="true">
                    <path
                      d="M1 1l4 4-4 4"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="1.5"
                      stroke-linecap="round"
                    />
                  </svg>
                </button>
              );
            return (
              <button
                role={it.kind === "check" ? "menuitemcheckbox" : "menuitem"}
                aria-checked={it.kind === "check" ? (it.checked ? "true" : "false") : undefined}
                disabled={!it.enabled}
                class={[
                  ROW,
                  "text-fg hover:bg-accent-soft hover:text-accent disabled:text-faint disabled:hover:bg-transparent",
                ]}
                onPointerEnter={() => later(() => setSub(null))}
                onClick={() => p.onPick(it.id)}
              >
                <span class="w-3.5 shrink-0 text-center text-[0.75rem]">
                  {it.kind === "check" && it.checked ? "✓" : ""}
                </span>
                <span class="flex-1 truncate">{it.text}</span>
                <Show when={shortcut(it.id)}>
                  <span class="pl-4 text-[0.74rem] opacity-60">{shortcut(it.id)}</span>
                </Show>
              </button>
            );
          }}
        </For>
      </div>
      <Show when={sub()} keyed>
        {(s) => {
          const it = p.items[s.i];
          return it.kind === "submenu" ? (
            <Panel items={it.items} x={s.x} y={s.y} flip={s.flip} onPick={p.onPick} />
          ) : null;
        }}
      </Show>
    </>
  );
}
