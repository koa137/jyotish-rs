// Shared Tailwind class strings for the repeated form controls.
export const CONTROL =
  "text-fg bg-panel-2 border border-line-strong rounded-lg focus:outline-none focus:border-accent focus:ring-2 focus:ring-accent-soft";
export const INPUT = `w-full text-[0.9rem] px-2.5 py-2 ${CONTROL}`;
export const SELECT = `text-[0.85rem] px-2.5 py-1.5 cursor-pointer ${CONTROL}`;
/** A select in a form row, the same height as `INPUT` beside it. */
export const SELECT_FIELD = `text-[0.9rem] px-2.5 py-2 cursor-pointer ${CONTROL}`;
export const BTN_PRIMARY =
  "px-4 py-2 text-[0.9rem] font-semibold text-on-accent bg-accent rounded-[9px] cursor-pointer disabled:opacity-60 disabled:cursor-default";
/** The Compute button on the tabs that cast on demand (Tithi Pravesha, Tajaka, Progressions). */
export const COMPUTE_BTN =
  "rounded-md bg-accent px-3 py-1 text-[0.82rem] font-semibold text-on-accent cursor-pointer hover:opacity-90";
export const BTN_SECONDARY =
  "px-4 py-2 text-[0.9rem] font-semibold text-fg bg-panel-2 border border-line-strong rounded-[9px] cursor-pointer";
export const FIELD_LABEL = "block text-[0.72rem] font-semibold uppercase tracking-[0.04em] text-faint mb-[0.3rem]";
/** A table's header row: small spaced capitals over a rule (per-table padding
 * and alignment go alongside it on the <tr>). */
export const TH_ROW =
  "[&>th]:border-b [&>th]:border-line [&>th]:text-[0.66rem] [&>th]:font-semibold [&>th]:uppercase [&>th]:tracking-[0.05em] [&>th]:text-faint";
export const PANEL = "bg-panel border border-line rounded-panel";
