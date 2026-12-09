// Node smoke test of the WebAssembly build: node web/smoke.mjs (after wasm-bindgen).
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import init, { Workbench, guard, query, version } from "./pkg/asof_contract_browser.js";

const read = (path) => readFile(new URL(path, import.meta.url));
await init({ module_or_path: await read("./pkg/asof_contract_browser_bg.wasm") });

const payroll = new Workbench(await read("../examples/bordro-2023.csv"));
const juneJuly = JSON.parse(payroll.diff("2023-06-30", "2023-07-01", "2026-12-08", "2026-12-08"));
assert.deepEqual(juneJuly.changes.map((change) => [change.before.value, change.after.value]),
  [["10008.00", "13414.50"], ["19982.83", "23489.83"], ["75060.00", "100608.90"]]);

// The parameter history: a correction published on 2026-09-25 rewrote the
// 2023 employer share; explain() names the row and why the others lost.
const history = new Workbench(await read("../examples/bordro-motoru-history.csv"));
const timelines = JSON.parse(history.timelines());
assert.equal(timelines.length, 16);
const before = JSON.parse(history.explain("sgk-employer-share", "2023-07-01", "2026-09-24"));
const after = JSON.parse(history.explain("sgk-employer-share", "2023-07-01", "2026-09-25"));
const value = (x) => x.rows.find((r) => r.row === x.selected).rule.value;
assert.equal(value(before), "21.75");
assert.equal(value(after), "20.50");
assert.ok(after.rows.some((r) => r.verdict === "no_longer_known"));
assert.deepEqual(JSON.parse(history.lint(-1)), []);
assert.equal(history.coverage("2025-01-01", "2027-01-01", "2026-12-08"), undefined);
assert.match(history.coverage("2020-01-01", "2027-01-01", "2026-12-08"), /bagkur-rate/);
assert.match(history.export("postgres", "rules", true), /EXCLUDE USING gist/);
assert.match(query("sqlite", "rules"), /:known_on/);

const baseline = await read("../examples/retroactive-before.csv");
const candidate = await read("../examples/retroactive.csv");
const compare = (on) => JSON.parse(guard(baseline, candidate, "2025-07-01", "2026-01-01", on));
assert.equal(compare("2025-08-14").changes.length, 0);
assert.deepEqual(compare("2025-08-15").changes, [{
  key: "starter-plan", valid_from: "2025-07-01", valid_until: "2026-01-01",
  baseline: { value: "19.00", unit: "USD/month" },
  candidate: { value: "20.00", unit: "USD/month" },
}]);
assert.throws(() => new Workbench(new Uint8Array()), /expected CSV headers/);
console.log(`asof-contract ${version()} in WebAssembly: lookups, history, lint, export and guard verified.`);
