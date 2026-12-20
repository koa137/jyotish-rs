import { Show, For } from "solid-js";
import type { JSX } from "@solidjs/web";
import type { City, DstWarning } from "../lib/types";
import { INPUT, BTN_PRIMARY, BTN_SECONDARY, FIELD_LABEL, SELECT_FIELD } from "../lib/ui";
import { pickerCanShow, type Calendar } from "../lib/calendar";
import { sexOf, type Sex } from "../lib/chartTabs";
import { RODDEN_RATINGS, parseRoddenRating, type RoddenRating } from "../lib/rodden";
import { DmsInput } from "./DmsInput";

/** The birth-data modal's signals/handlers, lifted from `App` so this
 * component stays presentational — App owns all the state. */
export interface BirthSheetProps {
  /** Editing the current chart (vs. creating a new one) — drives the title/CTA copy. */
  editing: () => boolean;
  name: () => string;
  setName: (v: string) => void;
  /** Category this chart belongs to (null = Uncategorized). */
  category: () => string | null;
  setCategory: (v: string | null) => void;
  /** Existing categories, offered as autocomplete suggestions. */
  categories: () => string[];
  /** Rodden rating of the birth-time source (null = unrated). */
  roddenRating: () => RoddenRating | null;
  setRoddenRating: (v: RoddenRating | null) => void;
  /** The native's sex (null = not recorded). */
  sex: () => Sex | null;
  setSex: (v: Sex | null) => void;
  place: () => string;
  /** Debounced city search, mirrors the place input's value. */
  onPlaceInput: (v: string) => void;
  suggestions: () => City[];
  selectCity: (c: City) => void;
  date: () => string;
  setDate: (v: string) => void;
  time: () => string;
  setTime: (v: string) => void;
  timezone: () => string;
  setTimezone: (v: string) => void;
  /** The calendar the date is written in (Julian for historical records). */
  calendar: () => Calendar;
  setCalendar: (v: Calendar) => void;
  /** Set when IANA guesses DST for this date/zone (pre-standardization era) —
   * rendered as a warning with a one-click switch to the standard offset. */
  dstWarning: () => DstWarning | null;
  latitude: () => number;
  setLatitude: (v: number) => void;
  longitude: () => number;
  setLongitude: (v: number) => void;
  loading: () => boolean;
  error: () => string | null;
  /** Submit (cast the chart) without saving. */
  onCast: () => void;
  /** The place a Prashna would be cast for. */
  prashnaPlace: () => string;
  /** Fill the sheet for a Prashna (horary) chart of this moment at that place. */
  onPrashna: () => void;
  /** Save the chart record, then cast it. */
  onSaveAndCast: () => void;
  onCancel: () => void;
}

/** The birth-data entry/edit sheet: name, place (with city autocomplete),
 * date/time/timezone, and lat/lon (via `DmsInput`). Purely presentational —
 * all state and the cast/save behavior live in `App`. */
export function BirthSheet(props: BirthSheetProps): JSX.Element {
  return (
    // The overlay scrolls, so a tall sheet (e.g. with the DST warning showing) can
    // always reach its buttons. The sheet itself doesn't scroll: the place
    // suggestions drop down past its edge and must not be clipped.
    <div class="fixed inset-0 z-[100] flex items-start justify-center overflow-y-auto bg-black/40 pt-[12vh] pb-[6vh]">
      <form
        class={`flex w-[420px] max-w-[90vw] shrink-0 flex-col gap-[0.9rem] rounded-2xl border border-line-strong bg-panel p-6 shadow-[var(--shadow)]`}
        onSubmit={(e) => {
          e.preventDefault();
          props.onCast();
        }}
      >
        <div class="mb-1 flex items-center justify-between gap-3">
          <h2 class="text-[1.15rem] font-semibold">{props.editing() ? "Edit birth data" : "New chart"}</h2>
          <Show when={!props.editing()}>
            <button
              type="button"
              class={`${BTN_SECONDARY} shrink-0`}
              disabled={props.loading()}
              title={`Fill in this moment at ${props.prashnaPlace()} for a horary chart. Pick a city below first to use somewhere else.`}
              onClick={props.onPrashna}
            >
              ✦ Prashna — now
            </button>
          </Show>
        </div>
        <Show when={!props.editing()}>
          <p class="-mt-2 truncate text-[0.76rem] text-faint">Prashna at {props.prashnaPlace()}</p>
        </Show>

        <div class="flex gap-[0.7rem]">
          <label class="min-w-0 flex-1">
            <span class={FIELD_LABEL}>Name</span>
            <input
              class={INPUT}
              type="text"
              autocomplete="off"
              autocorrect="off"
              autocapitalize="off"
              spellcheck="false"
              value={props.name()}
              onInput={(e) => props.setName(e.currentTarget.value)}
              placeholder="Chart name (optional)"
            />
          </label>
          <label class="min-w-0 flex-1">
            <span class={FIELD_LABEL}>Category</span>
            <input
              class={INPUT}
              type="text"
              autocomplete="off"
              autocorrect="off"
              autocapitalize="off"
              spellcheck="false"
              list="birth-categories"
              value={props.category() ?? ""}
              onInput={(e) => props.setCategory(e.currentTarget.value.trim() || null)}
              placeholder="Uncategorized"
            />
            <datalist id="birth-categories">
              <For each={props.categories()}>{(c) => <option value={c} />}</For>
            </datalist>
          </label>
        </div>

        <div class="grid grid-cols-[1fr_auto] gap-3">
          {/* Optional — how well the birth time is sourced (Astro-Databank's
            convention). Left unrated for hand-entered charts. */}
          <label class="block">
            <span class={FIELD_LABEL}>Rodden rating</span>
            <select
              class={`${INPUT} cursor-pointer`}
              value={props.roddenRating() ?? ""}
              onChange={(e) => props.setRoddenRating(parseRoddenRating(e.currentTarget.value))}
            >
              <option value="">Unrated</option>
              <For each={RODDEN_RATINGS}>
                {(r) => (
                  <option value={r.code}>
                    {r.code} — {r.label}
                  </option>
                )}
              </For>
            </select>
          </label>
          {/* Optional — some yogas read differently for men and women. */}
          <label class="block">
            <span class={FIELD_LABEL}>Sex</span>
            <select
              class={`${INPUT} cursor-pointer`}
              title="Some yogas read differently for men and women; unrecorded charts show both readings"
              value={props.sex() ?? ""}
              onChange={(e) => props.setSex(sexOf(e.currentTarget.value))}
            >
              <option value="">Not recorded</option>
              <option value="Male">Male</option>
              <option value="Female">Female</option>
            </select>
          </label>
        </div>

        <label class="relative block">
          <span class={FIELD_LABEL}>Place</span>
          <input
            class={INPUT}
            type="text"
            autocomplete="off"
            autocorrect="off"
            autocapitalize="off"
            spellcheck="false"
            value={props.place()}
            onInput={(e) => props.onPlaceInput(e.currentTarget.value)}
            placeholder="Search a city…"
          />
          <Show when={props.suggestions().length > 0}>
            <ul class="absolute inset-x-0 top-full z-20 mt-1 max-h-[240px] overflow-y-auto rounded-[10px] border border-line-strong bg-panel p-1 shadow-[var(--shadow)]">
              <For each={props.suggestions()}>
                {(c) => (
                  <li
                    class="flex cursor-pointer items-baseline justify-between gap-3 rounded-md px-[0.55rem] py-[0.42rem] text-[0.85rem] hover:bg-panel-2"
                    onMouseDown={() => props.selectCity(c)}
                  >
                    <span>{c.label}</span>
                    <span class="whitespace-nowrap text-[0.72rem] text-muted">{c.timezone}</span>
                  </li>
                )}
              </For>
            </ul>
          </Show>
        </label>

        <div class="flex gap-[0.7rem]">
          <label class="min-w-0 flex-1">
            <span class={FIELD_LABEL}>Date</span>
            {/* The browser's date picker only knows the Gregorian calendar
                (it refuses Julian-only days such as 29 Feb 1500), so a Julian
                date — or any value it would blank out — is typed as text. */}
            <input
              class={INPUT}
              type={props.calendar() === "Julian" || !pickerCanShow(props.date()) ? "text" : "date"}
              placeholder="YYYY-MM-DD"
              value={props.date()}
              onInput={(e) => props.setDate(e.currentTarget.value)}
            />
          </label>
          <label class="shrink-0">
            <span class={FIELD_LABEL}>Calendar</span>
            <select
              class={SELECT_FIELD}
              title="The calendar the date is recorded in: Julian for dates before 1582, and later where the switch came later (Britain 1752, Russia 1918)"
              value={props.calendar()}
              onChange={(e) => props.setCalendar(e.currentTarget.value as Calendar)}
            >
              <option value="Gregorian">Gregorian</option>
              <option value="Julian">Julian</option>
            </select>
          </label>
          <label class="min-w-0 flex-1">
            <span class={FIELD_LABEL}>Time</span>
            <input
              class={INPUT}
              type="time"
              step="1"
              value={props.time()}
              onInput={(e) => props.setTime(e.currentTarget.value)}
            />
          </label>
        </div>

        <label class="block">
          <span class={FIELD_LABEL}>Time zone</span>
          <input
            class={INPUT}
            type="text"
            autocomplete="off"
            autocorrect="off"
            autocapitalize="off"
            spellcheck="false"
            value={props.timezone()}
            onInput={(e) => props.setTimezone(e.currentTarget.value)}
            placeholder="America/Chicago or -06:00"
          />
          <span class="mt-[0.3rem] block text-[0.72rem] text-muted">
            An IANA name, or a fixed UTC offset (e.g. <code>-06:00</code>) for historical dates.
          </span>
        </label>
        {/* DST was a local patchwork before standardization — IANA's offset is a
            guess here. Offer standard time; the user verifies against JHora. */}
        <Show when={props.dstWarning()} keyed>
          {(w) => (
            <div class="flex flex-wrap items-center gap-x-2 gap-y-1 rounded-md border border-line bg-panel-2 px-2.5 py-1.5 text-[0.76rem] text-muted">
              <span>
                ⚠️ DST uncertain: IANA assumes {w.ianaOffset}, but observance was local before standardization. Verify
                against a historical source.
              </span>
              <button
                type="button"
                class="rounded border border-line px-1.5 py-0.5 text-fg hover:border-accent hover:text-accent"
                onClick={() => props.setTimezone(w.standardOffset)}
              >
                Use {w.standardOffset}
              </button>
            </div>
          )}
        </Show>

        <div class="flex flex-col gap-[0.6rem]">
          <label class="block">
            <span class={FIELD_LABEL}>Latitude</span>
            <DmsInput value={props.latitude()} axis="lat" onChange={props.setLatitude} />
          </label>
          <label class="block">
            <span class={FIELD_LABEL}>Longitude</span>
            <DmsInput value={props.longitude()} axis="lon" onChange={props.setLongitude} />
          </label>
        </div>

        <Show when={props.error()}>
          <p class="text-[0.84rem] text-error">{props.error()}</p>
        </Show>

        <div class="mt-[0.4rem] flex justify-end gap-[0.65rem]">
          <button type="button" class={BTN_SECONDARY} onClick={props.onCancel}>
            Cancel
          </button>
          <button type="button" class={BTN_SECONDARY} onClick={props.onSaveAndCast}>
            Save
          </button>
          <button type="submit" class={BTN_PRIMARY} disabled={props.loading()}>
            {props.loading() ? "Casting…" : props.editing() ? "Update chart" : "Cast chart"}
          </button>
        </div>
      </form>
    </div>
  );
}
