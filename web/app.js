const byId = (id) => document.getElementById(id);
const form = byId("query");
const run = byId("run");
const status = byId("message");
const output = byId("report");
const download = byId("download");
const worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
const fixtures = {
  diff: { name: "Örnek · Bordro Motoru, 2023", candidate: "bordro-2023.csv",
    dates: ["2023-06-30", "2023-07-01", "2026-12-08", "2026-12-08"] },
  guard: { name: "Örnek · Geriye dönük fiyat düzeltmesi", candidate: "retroactive.csv",
    baseline: "retroactive-before.csv", dates: ["2025-07-01", "2026-01-01", "2025-08-15", "2025-08-15"] },
};
const parameters = {
  "minimum-wage-gross": "Brüt asgari ücret",
  "sgk-contribution-ceiling": "SGK prim tavanı",
  "severance-ceiling": "Kıdem tazminatı tavanı",
};
const dates = ["before", "after", "known", "known-after"].map(byId);
let mode = "diff";
let sequence = 0;
let result = null;

function element(tag, text, className) {
  const el = document.createElement(tag);
  if (text !== undefined) el.textContent = text;
  if (className) el.className = className;
  return el;
}

function caption(label, value) {
  const item = element("span");
  item.append(element("small", label), element("strong", value));
  return item;
}

function valueCell(value) {
  const td = element("td", value ? value.value + " " + value.unit : "—", "value");
  if (value?.source) {
    try {
      const url = new URL(value.source);
      if (url.protocol === "https:" || url.protocol === "http:") {
        const link = element("a", "Kaynak ↗");
        link.href = url.href;
        link.target = "_blank";
        link.rel = "noopener noreferrer";
        td.append(link);
      }
    } catch { /* Source identifiers need not be URLs. */ }
  }
  return td;
}

function render(report) {
  const isGuard = mode === "guard";
  const changes = report.changes;
  const summary = element("div", undefined, "summary");
  if (isGuard) {
    summary.append(caption("Geçerlilik aralığı", report.from + " → " + report.until),
      caption("Bilgi tarihi", report.known_on));
  } else {
    summary.append(caption("Geçerlilik tarihleri", report.before + " → " + report.after),
      caption("Bilgi tarihleri", report.before_known_on + " → " + report.after_known_on));
  }
  output.replaceChildren(summary);
  if (!changes.length) {
    status.textContent = "Değer veya birim değişikliği bulunmadı.";
    return;
  }
  status.textContent = changes.length + (isGuard ? " tarih aralığında değişiklik bulundu." : " kuralda değişiklik bulundu.");
  const wrapper = element("div", undefined, "table-wrap");
  const table = element("table");
  const header = table.createTHead().insertRow();
  const labels = isGuard ? ["Kural", "Aralık", "Önceki tablo", "Yeni tablo"] : ["Kural", "İlk değer", "İkinci değer"];
  for (const label of labels) {
    const th = element("th", label);
    th.scope = "col";
    header.append(th);
  }
  const body = table.createTBody();
  for (const change of changes) {
    const row = body.insertRow();
    const key = element("th", Object.hasOwn(parameters, change.key) ? parameters[change.key] : change.key);
    key.scope = "row";
    row.append(key);
    if (isGuard) {
      row.append(element("td", change.valid_from + " → " + change.valid_until),
        valueCell(change.baseline), valueCell(change.candidate));
    } else {
      row.append(valueCell(change.before), valueCell(change.after));
    }
  }
  wrapper.append(table);
  output.append(wrapper);
}

function fileOf(id) {
  return byId(id).files[0];
}

function refreshInputs() {
  const selected = [fileOf("candidate")?.name, fileOf("baseline")?.name].filter(Boolean);
  byId("dataset").textContent = selected.length ? selected.join(" · ") : fixtures[mode].name;
}

async function readCsv(id, fallback) {
  const file = fileOf(id);
  if (file) {
    if (file.size > 1024 * 1024) throw new Error(file.name + " 1 MiB sınırını aşıyor.");
    return new Uint8Array(await file.arrayBuffer());
  }
  const response = await fetch(new URL("./examples/" + fallback, import.meta.url));
  if (!response.ok) throw new Error("Örnek dosya yüklenemedi.");
  return new Uint8Array(await response.arrayBuffer());
}

function settled() {
  run.disabled = false;
  output.parentElement.setAttribute("aria-busy", "false");
}

function fail(error) {
  settled();
  status.textContent = String(error?.message ?? error);
  status.classList.add("error");
}

async function submit(event) {
  event?.preventDefault();
  if (!form.reportValidity()) return;
  const id = ++sequence;
  const activeMode = mode;
  const sample = fixtures[mode];
  const filter = dates.map((date) => date.value);
  download.disabled = true;
  result = null;
  status.classList.remove("error");
  status.textContent = "Kurallar okunuyor…";
  output.replaceChildren();
  output.parentElement.setAttribute("aria-busy", "true");
  run.disabled = true;
  try {
    const candidate = await readCsv("candidate", sample.candidate);
    const baseline = activeMode === "guard" ? await readCsv("baseline", sample.baseline) : null;
    if (id !== sequence) return;
    worker.postMessage({ id, mode: activeMode, candidate, baseline, filter },
      baseline ? [candidate.buffer, baseline.buffer] : [candidate.buffer]);
  } catch (error) {
    if (id === sequence) fail(error);
  }
}

worker.addEventListener("message", ({ data }) => {
  if (data.id !== sequence) return;
  if (data.error) {
    fail(data.error);
    return;
  }
  result = data.report;
  render(result);
  download.disabled = false;
  settled();
});
worker.addEventListener("error", () => fail("Rust motoru yüklenemedi. Sayfayı yenileyip tekrar dene."));

function useExample() {
  const isGuard = mode === "guard";
  byId("candidate").value = "";
  byId("baseline").value = "";
  byId("baseline-field").hidden = !isGuard;
  byId("known-after-field").hidden = isGuard;
  dates[3].required = !isGuard;
  byId("before-label").textContent = isGuard ? "Geçerlilik başlangıcı" : "İlk geçerlilik tarihi";
  byId("after-label").textContent = isGuard ? "Hariç bitiş tarihi" : "İkinci geçerlilik tarihi";
  byId("known-label").textContent = isGuard ? "Bilgi tarihi" : "İlk bilgi tarihi";
  run.textContent = isGuard ? "Denetle" : "Karşılaştır";
  fixtures[mode].dates.forEach((value, i) => { dates[i].value = value; });
  refreshInputs();
  submit();
}

form.addEventListener("submit", submit);
for (const button of form.elements.mode) {
  button.addEventListener("change", () => { mode = button.value; useExample(); });
}
for (const id of ["candidate", "baseline"]) byId(id).addEventListener("change", refreshInputs);
byId("example").addEventListener("click", useExample);
download.addEventListener("click", () => {
  if (!result) return;
  const url = URL.createObjectURL(new Blob([JSON.stringify(result, null, 2) + "\n"], { type: "application/json" }));
  const link = element("a");
  link.href = url;
  link.download = "asof-" + mode + ".json";
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
});

useExample();
