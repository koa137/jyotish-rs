import type { JSX } from "@solidjs/web";
import { dmsParts, fromDms } from "../lib/format";
import { CONTROL } from "../lib/ui";

/** DMS coordinate entry (deg ° min ′ sec ″ hemisphere), matching JHora's atlas
 * format, bound to a decimal-degrees signal so places can be replicated exactly. */
export function DmsInput(props: { value: number; axis: "lat" | "lon"; onChange: (v: number) => void }): JSX.Element {
  const p = () => dmsParts(props.value, props.axis);
  const set = (patch: Partial<ReturnType<typeof dmsParts>>) => {
    const c = { ...p(), ...patch };
    props.onChange(fromDms(c.deg, c.min, c.sec, c.hemi));
  };
  const box = `w-12 text-center text-[0.9rem] px-1 py-2 ${CONTROL}`;
  return (
    <div class="flex items-center gap-1">
      <input
        class={box}
        type="number"
        value={p().deg}
        onInput={(e) => set({ deg: parseInt(e.currentTarget.value) || 0 })}
      />
      <span class="text-faint">°</span>
      <input
        class={box}
        type="number"
        value={p().min}
        onInput={(e) => set({ min: parseInt(e.currentTarget.value) || 0 })}
      />
      <span class="text-faint">′</span>
      <input
        class={box}
        type="number"
        value={p().sec}
        onInput={(e) => set({ sec: parseInt(e.currentTarget.value) || 0 })}
      />
      <span class="text-faint">″</span>
      <select class={`${box} w-14`} value={p().hemi} onChange={(e) => set({ hemi: e.currentTarget.value })}>
        <option>{props.axis === "lat" ? "N" : "E"}</option>
        <option>{props.axis === "lat" ? "S" : "W"}</option>
      </select>
    </div>
  );
}
