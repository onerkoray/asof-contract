import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { diff, guard } from "./pkg/asof_contract_browser.js";

const read = (path) => readFile(new URL(path, import.meta.url));
await init({ module_or_path: await read("./pkg/asof_contract_browser_bg.wasm") });

const payroll = await read("../examples/bordro-2023.csv");
const juneJuly = JSON.parse(diff(payroll, "2023-06-30", "2023-07-01", "2026-12-08", "2026-12-08"));
assert.deepEqual(juneJuly.changes.map((change) => [change.before.value, change.after.value]),
  [["10008.00", "13414.50"], ["19982.83", "23489.83"], ["75060.00", "100608.90"]]);

const baseline = await read("../examples/retroactive-before.csv");
const candidate = await read("../examples/retroactive.csv");
const compare = (on) => JSON.parse(guard(baseline, candidate, "2025-07-01", "2026-01-01", on));
assert.equal(compare("2025-08-14").changes.length, 0);
assert.deepEqual(compare("2025-08-15").changes, [{
  key: "starter-plan", valid_from: "2025-07-01", valid_until: "2026-01-01",
  baseline: { value: "19.00", unit: "USD/month" },
  candidate: { value: "20.00", unit: "USD/month" },
}]);
assert.throws(() => diff(new Uint8Array(), "2023-06-30", "2023-07-01", "2026-12-08", "2026-12-08"), /expected CSV headers/);
console.log("WebAssembly: payroll comparison, historical guard and invalid CSV verified.");
