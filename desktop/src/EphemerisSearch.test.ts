// @vitest-environment jsdom
import { afterEach, expect, it, vi } from "vitest";
import { createComponent } from "solid-js";
import { render } from "solid-js/web";
import { EphemerisSearch } from "./EphemerisSearch";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke }));

afterEach(() => { document.body.innerHTML = ""; invoke.mockReset().mockResolvedValue([]); });

function renderSearch() {
  const host = document.createElement("div");
  document.body.append(host);
  const dispose = render(() => createComponent(EphemerisSearch, {
    ayanamsa: "Lahiri", node: "True", nakshatras: ["Ashwini"],
    vargaMethods: { D12: 2 }, vargaMethodLabel: (code: string) => (code === "D12" ? "Reverse" : ""),
  }), host);
  return { host, dispose };
}

function selectValue(host: HTMLElement, index: number, value: string) {
  const select = host.querySelectorAll<HTMLSelectElement>("select")[index]!;
  select.value = value;
  select.dispatchEvent(new Event("change", { bubbles: true }));
}

function typeInput(host: HTMLElement, index: number, value: string) {
  const input = host.querySelectorAll<HTMLInputElement>('input[type="number"]')[index]!;
  input.value = value;
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

function submitForm(host: HTMLElement) {
  host.querySelector("form")!.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
}

it("submits a D12 degree search with the selected method and settings", async () => {
  const { host, dispose } = renderSearch();
  selectValue(host, 0, "Mars");
  selectValue(host, 1, "D12");
  selectValue(host, 2, "degree");
  typeInput(host, 0, "12.25");
  typeInput(host, 1, "12.75");
  submitForm(host);
  await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("search_ephemeris", { input: expect.objectContaining({
    mode: "and", ayanamsa: "Lahiri", node: "True",
    conditions: [expect.objectContaining({
      body: "Mars", varga: "D12", method: 2, kind: "degree", target: "*",
      degreeFrom: 12.25, degreeTo: 12.75,
    })],
  }) }));
  dispose();
});

it("sends the selected pada with a nakshatra-pada placement", async () => {
  const { host, dispose } = renderSearch();
  selectValue(host, 2, "pada");
  // The nakshatra target defaults to the first option; pick its quarter.
  selectValue(host, 4, "3");
  submitForm(host);
  await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("search_ephemeris", { input: expect.objectContaining({
    conditions: [expect.objectContaining({ kind: "pada", target: "Ashwini", pada: 3 })],
  }) }));
  dispose();
});

it("joins two placements through OR and the chosen match mode", async () => {
  const { host, dispose } = renderSearch();
  [...host.querySelectorAll("button")].find((button) => button.textContent === "+ Add placement")!.click();
  // The Match selector appears once two rows exist; it precedes the rows.
  selectValue(host, 0, "or");
  selectValue(host, 5, "Jupiter");
  selectValue(host, 6, "D1");
  submitForm(host);
  await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("search_ephemeris", { input: expect.objectContaining({
    mode: "or",
    conditions: [
      expect.objectContaining({ body: "Moon", varga: "D1", kind: "sign", target: "Aries" }),
      expect.objectContaining({ body: "Jupiter", varga: "D1", kind: "sign", target: "Aries" }),
    ],
  }) }));
  dispose();
});

it("exports displayed intervals to a CSV file when asked", async () => {
  invoke.mockResolvedValueOnce([{ startJd: 2460311.5, endJd: 2460311.6 }])
    .mockResolvedValueOnce("C:/exports/ephemeris.csv");
  const { host, dispose } = renderSearch();
  submitForm(host);
  await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("search_ephemeris", expect.anything()));
  const exportButton = [...host.querySelectorAll("button")].find((button) => button.textContent === "Export CSV");
  expect(exportButton).toBeTruthy();
  exportButton!.click();
  await vi.waitFor(() => expect(invoke).toHaveBeenCalledWith("export_ephemeris_csv", {
    summary: expect.stringContaining("Moon · D1 in Aries"),
    matches: [{ startJd: 2460311.5, endJd: 2460311.6 }],
  }));
  dispose();
});
