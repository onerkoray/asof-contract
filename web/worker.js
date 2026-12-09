import init, { diff, guard } from "./pkg/asof_contract_browser.js";

let ready;
self.addEventListener("message", async ({ data }) => {
  const { id, mode, candidate, baseline, filter } = data;
  try {
    ready ??= init();
    await ready;
    const json = mode === "guard"
      ? guard(baseline, candidate, ...filter.slice(0, 3))
      : diff(candidate, ...filter);
    self.postMessage({ id, report: JSON.parse(json) });
  } catch (error) {
    self.postMessage({ id, error: String(error?.message ?? error) });
  }
});
