import { createSignal, For, onSettled, Show } from "solid-js";
import { Portal, type JSX } from "@solidjs/web";
import { type Dashboard, MAX_WORKSPACES, newWorkspace } from "./layout";
import { toast } from "../lib/toast";

/** The Chart tab's workspace switcher: the current workspace's name opens a
 * list to switch to, rename or delete any workspace, or add one (up to
 * MAX_WORKSPACES). */
export function WorkspaceMenu(p: { dashboard: Dashboard; onChange: (d: Dashboard) => void }): JSX.Element {
  const [open, setOpen] = createSignal(false);
  // The workspace being renamed, and its draft name.
  const [editing, setEditing] = createSignal<string | null>(null);
  const [draft, setDraft] = createSignal("");
  let root!: HTMLDivElement;
  let menu: HTMLDivElement | undefined;
  // Where the list opens: under the button, right-aligned to it. The list is
  // portalled to the body, since the tab bar clips (it scrolls sideways).
  const [pos, setPos] = createSignal({ top: 0, right: 0 });
  const toggle = () => {
    if (open()) return close();
    const r = root.getBoundingClientRect();
    setPos({ top: r.bottom + 6, right: window.innerWidth - r.right });
    setOpen(true);
  };

  const active = () => p.dashboard.workspaces.find((w) => w.id === p.dashboard.active) ?? p.dashboard.workspaces[0];
  const full = () => p.dashboard.workspaces.length >= MAX_WORKSPACES;

  onSettled(() => {
    // Close on a click elsewhere or Escape.
    const away = (e: PointerEvent) => {
      const t = e.target as Node;
      if (open() && !root.contains(t) && !menu?.contains(t)) close();
    };
    const esc = (e: KeyboardEvent) => {
      if (e.key === "Escape" && open()) close();
    };
    // The list doesn't follow the button, so a scroll or resize closes it.
    const gone = () => open() && close();
    window.addEventListener("pointerdown", away);
    window.addEventListener("keydown", esc);
    window.addEventListener("resize", gone);
    window.addEventListener("scroll", gone, true);
    return () => {
      window.removeEventListener("pointerdown", away);
      window.removeEventListener("keydown", esc);
      window.removeEventListener("resize", gone);
      window.removeEventListener("scroll", gone, true);
    };
  });

  const close = () => {
    commitRename();
    setOpen(false);
  };
  const choose = (id: string) => {
    p.onChange({ ...p.dashboard, active: id });
    close();
  };
  const add = () => {
    if (full()) return;
    const w = newWorkspace(p.dashboard);
    p.onChange({ workspaces: [...p.dashboard.workspaces, w], active: w.id });
    setOpen(false);
    toast(`Added ${w.name}`, { kind: "success" });
  };
  const startRename = (id: string, name: string) => {
    commitRename();
    setEditing(id);
    setDraft(name);
  };
  const commitRename = () => {
    const id = editing();
    if (!id) return;
    const name = draft().trim();
    setEditing(null);
    if (!name) return;
    p.onChange({ ...p.dashboard, workspaces: p.dashboard.workspaces.map((w) => (w.id === id ? { ...w, name } : w)) });
  };
  const remove = (id: string) => {
    const d = p.dashboard;
    if (d.workspaces.length <= 1) return;
    const i = d.workspaces.findIndex((w) => w.id === id);
    const gone = d.workspaces[i];
    const workspaces = d.workspaces.filter((w) => w.id !== id);
    const nextActive = d.active === id ? workspaces[Math.max(0, i - 1)].id : d.active;
    p.onChange({ workspaces, active: nextActive });
    toast(`Deleted ${gone.name}`, {
      action: {
        label: "Undo",
        run: () => {
          const cur = p.dashboard;
          if (cur.workspaces.length >= MAX_WORKSPACES) return;
          const ws = [...cur.workspaces];
          ws.splice(Math.min(i, ws.length), 0, gone);
          p.onChange({ workspaces: ws, active: gone.id });
        },
      },
    });
  };

  const ROW = "group flex items-center gap-1 rounded-md px-2 py-1.5 text-[0.82rem]";
  const ICON = "rounded px-1 text-faint opacity-60 hover:opacity-100";

  return (
    <div ref={root} class="relative mr-1 self-center">
      <button
        class={[
          "flex items-center gap-2 rounded-lg border border-line-strong bg-panel-2 px-3 py-1 text-[0.82rem] font-medium",
          { "border-accent": open() },
        ]}
        aria-haspopup="menu"
        aria-expanded={open() ? "true" : "false"}
        title="Switch, add or rename chart workspaces"
        onClick={toggle}
      >
        <span class="max-w-[12rem] truncate">{active().name}</span>
        <span class="text-[0.7rem] text-faint">
          {p.dashboard.workspaces.length > 1
            ? `${p.dashboard.workspaces.findIndex((w) => w.id === active().id) + 1}/${p.dashboard.workspaces.length}`
            : ""}
        </span>
        <svg
          width="10"
          height="6"
          viewBox="0 0 10 6"
          class={["transition-transform", { "rotate-180": open() }]}
          aria-hidden="true"
        >
          <path d="M1 1l4 4 4-4" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" />
        </svg>
      </button>
      <Show when={open()}>
        <Portal>
          <div
            ref={(el) => (menu = el)}
            role="menu"
            class="fixed z-[120] w-64 rounded-xl border border-line-strong bg-panel p-1.5 shadow-[var(--shadow)]"
            style={{ top: `${pos().top}px`, right: `${pos().right}px` }}
          >
            <div class="max-h-[60vh] overflow-y-auto">
              <For each={p.dashboard.workspaces}>
                {(w) => (
                  <div
                    class={[
                      ROW,
                      w.id === p.dashboard.active ? "bg-accent-soft text-accent" : "text-fg hover:bg-panel-2",
                    ]}
                  >
                    <Show
                      when={editing() === w.id}
                      fallback={
                        <button class="flex-1 truncate text-left" role="menuitem" onClick={() => choose(w.id)}>
                          {w.name}
                        </button>
                      }
                    >
                      <input
                        class="min-w-0 flex-1 rounded border border-accent bg-panel-2 px-1.5 py-0.5 text-[0.82rem] text-fg outline-none"
                        value={draft()}
                        maxlength="40"
                        autocomplete="off"
                        autocorrect="off"
                        spellcheck="false"
                        ref={(el) => requestAnimationFrame(() => el.select())}
                        onInput={(e) => setDraft(e.currentTarget.value)}
                        onKeyDown={(e) => {
                          if (e.key === "Enter") commitRename();
                          if (e.key === "Escape") {
                            e.stopPropagation();
                            setEditing(null);
                          }
                        }}
                        onBlur={commitRename}
                      />
                    </Show>
                    <button class={ICON} title="Rename" onClick={() => startRename(w.id, w.name)}>
                      ✎
                    </button>
                    <Show when={p.dashboard.workspaces.length > 1}>
                      <button class={`${ICON} hover:text-error`} title="Delete workspace" onClick={() => remove(w.id)}>
                        ✕
                      </button>
                    </Show>
                  </div>
                )}
              </For>
            </div>
            <div class="mt-1 border-t border-line pt-1">
              <button
                class="w-full rounded-md px-2 py-1.5 text-left text-[0.82rem] text-accent hover:bg-panel-2 disabled:cursor-default disabled:text-faint disabled:hover:bg-transparent"
                disabled={full()}
                onClick={add}
              >
                {full() ? `${MAX_WORKSPACES} workspaces is the most` : "+ New workspace"}
              </button>
            </div>
          </div>
        </Portal>
      </Show>
    </div>
  );
}
