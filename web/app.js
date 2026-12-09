// asof workbench. Every answer on this page (the value on a day, as known on
// another day, and why) comes from the asof-contract Rust engine compiled to
// WebAssembly. Files are read on this device; the page's Content-Security-
// Policy only lets it fetch its own example tables.
import init, { Workbench, guard, query, version } from './pkg/asof_contract_browser.js';

const $ = (id) => document.getElementById(id);
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const SVGNS = 'http://www.w3.org/2000/svg';

// ---------------------------------------------------------------- text
const T = {
  tr: {
    tagline: 'geçerlilik ve bilgi tarihli kurallar', on: 'Geçerli', known: 'Bilinen', today: 'Bugün',
    search: 'Kural ara', keys: 'Kurallar', upload: 'CSV yükle', drop: 'Kural tablosunu bırak (CSV)',
    tabs: { map: 'Zaman haritası', compare: 'Karşılaştır', guard: 'Geçmiş denetimi', lint: 'Bulgular', rows: 'Satırlar', sql: 'SQL' },
    q: (on, kn) => `${on} tarihinde geçerli değer, ${kn} itibarıyla bilindiği hâliyle`,
    none: 'Değer yok', row: 'Satır', valid: 'Geçerlilik', knownAx: 'Bilgi', source: 'Kaynak', retro: 'Geriye dönük', days: 'gün', open: 'açık',
    drift: (v, row, since) => `Bu değer sonradan değişti. Bugün bilinen: <b>${v}</b> (satır ${row}, ${since} tarihinden beri).`,
    driftNone: 'Bugün bilinen tabloda bu tarih için değer yok.',
    driftNew: (v, row, since) => `O gün bu değer henüz kayıtlı değildi. Bugün bilinen: <b>${v}</b> (satır ${row}, ${since} tarihinden beri).`,
    why: 'Neden bu satır', more: (n) => `${n} satır daha`, cli: 'Aynı sorgu, komut satırında', copy: 'Kopyala', copied: 'Kopyalandı',
    verdict: { selected: 'seçildi', not_yet_known: 'bilgi tarihinde henüz bilinmiyordu', no_longer_known: 'bilgi tarihinden önce yerini başka satıra bıraktı', not_yet_effective: 'geçerlilik tarihinde henüz yürürlükte değildi', no_longer_effective: 'geçerlilik tarihinde artık yürürlükte değildi' },
    mapTitle: 'Zaman haritası', mapSub: 'Her dikdörtgen bir satır: yatayda geçerli olduğu dönem, dikeyde o hâliyle bilindiği dönem. Haritaya tıklayınca iki tarih birden seçilir.',
    lgCur: 'bugün de geçerli bilgi', lgOld: 'sonradan yerini başkasına bırakmış', lgAns: 'seçili tarihlerdeki cevap', axV: 'geçerlilik tarihi →', axK: 'bilgi tarihi →', todayLine: 'bugün',
    chartTitle: 'Geçerlilik tarihine göre değer', chartSub: (kn) => `${kn} itibarıyla bilinen değerler ile bugün bilinenler. Kırmızı bantlar, sonradan değişen dönemleri gösterir.`,
    lgThen: (kn) => `${kn} itibarıyla`, lgNow: 'bugün bilinen', lgGap: 'sonradan değişen', notNumeric: 'Bu kuralın değerleri sayı değil; grafik yerine satırlara bakın.',
    cmpLead: 'İki (geçerlilik, bilgi) tarih çifti arasında değeri ya da birimi değişen bütün kurallar. Aynı geçerlilik tarihini iki bilgi tarihiyle karşılaştırmak, sonradan yapılan düzeltmeleri gösterir.',
    a: 'A', b: 'B', run: 'Karşılaştır', presetFix: 'Düzeltmeler: bilinen → bugün', presetPeriod: 'Dönem değişimi: önceki gün → bu gün',
    cmpNone: 'Bu iki nokta arasında değer veya birim farkı yok.', cmpN: (n) => `${n} kuralda fark var.`,
    rule: 'Kural', status: 'Durum', changed: 'Değişti', added: 'Eklendi', removed: 'Kalktı',
    guardLead: 'Yeni bir tablo sürümünün geçmişi yeniden yazıp yazmadığını sınar: aynı bilgi tarihinde, verilen geçerlilik aralığının her gününde iki tablo aynı cevabı vermeli. CI\'daki `asof-contract guard` komutunun aynısı.',
    baseline: 'Önceki sürüm (CSV)', candidate: 'Yeni sürüm', from: 'Başlangıç', until: 'Bitiş (hariç)', guardRun: 'Denetle',
    guardNeed: 'Önceki sürümü seçin. Örnek “Geriye dönük fiyat düzeltmesi” tablosunda önceki sürüm hazır gelir.',
    guardOk: 'Geçmiş korunmuş: bu bilgi tarihinde iki sürüm aralığın her gününde aynı cevabı veriyor.', guardBad: (n) => `${n} aralıkta geçmiş yeniden yazılmış.`, range: 'Aralık', before: 'Önceki sürüm', after: 'Yeni sürüm',
    lintLead: 'Geçerli CSV olduğu hâlde büyük olasılıkla hatalı olan durumlar. `asof-contract lint` ile aynı kontroller.',
    maxRetro: 'Geç düzeltme eşiği (gün)', off: 'kapalı', lintNone: 'Bulgu yok.', lintN: (n) => `${n} bulgu.`,
    coverage: 'Kapsama', coverageLead: 'Her kuralın verilen aralığın tamamında, bu bilgi tarihinde bir değeri olmalı.', covOk: 'Bütün kurallar aralığın tamamında kapsanıyor.',
    lints: { 'mixed-units': 'Karışık birim', 'effective-gap': 'Geçerlilik boşluğu', withdrawn: 'Geri çekilmiş', 'late-correction': 'Geç düzeltme' },
    rowsThis: 'Seçili kural', rowsAll: 'Tüm kurallar', state: 'Durum', cur: 'Güncel', old: 'Eskimiş', ans: 'Cevap', value: 'Değer', unit: 'Birim',
    sqlLead: 'Tabloyu bir veritabanına aynı sözleşmeyle taşıyın: CREATE TABLE ve INSERT\'ler. Altındaki sorgu, veritabanının da aynı as-of sorusunu aynı biçimde cevaplamasını sağlar.',
    dialect: 'Lehçe', table: 'Tablo adı', enforce: 'Çakışmayı veritabanı reddetsin (btree_gist)', download: 'İndir', asofQuery: 'As-of sorgusu',
    by: 'Geliştiren:', foot: 'Dosyalar bu cihazda, Rust/WebAssembly ile işlenir; sayfa yalnız kendi örnek tablolarını indirebilir.', format: 'CSV biçimi', code: 'Kaynak kodu',
    loaded: (n, r, k) => `${n}: ${r} satır, ${k} kural`, badFile: 'Tablo okunamadı', tooBig: 'Dosya 2 MiB sınırını aşıyor.',
    uploaded: 'Yüklenen', rowsN: 'satır', keysN: 'kural', eventsN: 'bilgi günü', engineFail: 'Rust motoru yüklenemedi',
  },
  en: {
    tagline: 'effective-dated rules, as they were known', on: 'Effective', known: 'Known', today: 'Today',
    search: 'Search rules', keys: 'Rules', upload: 'Load CSV', drop: 'Drop a rule table (CSV)',
    tabs: { map: 'Time map', compare: 'Compare', guard: 'History guard', lint: 'Findings', rows: 'Rows', sql: 'SQL' },
    q: (on, kn) => `Value effective on ${on}, as known on ${kn}`,
    none: 'No value', row: 'Row', valid: 'Effective', knownAx: 'Known', source: 'Source', retro: 'Retroactive', days: 'days', open: 'open',
    drift: (v, row, since) => `This value changed later. Known today: <b>${v}</b> (row ${row}, since ${since}).`,
    driftNone: 'The table as known today has no value for this date.',
    driftNew: (v, row, since) => `No value was recorded for this date yet. Known today: <b>${v}</b> (row ${row}, since ${since}).`,
    why: 'Why this row', more: (n) => `${n} more row${n === 1 ? '' : 's'}`, cli: 'The same lookup on the command line', copy: 'Copy', copied: 'Copied',
    verdict: { selected: 'selected', not_yet_known: 'not yet known on the knowledge date', no_longer_known: 'superseded before the knowledge date', not_yet_effective: 'not yet effective on the date', no_longer_effective: 'no longer effective on the date' },
    mapTitle: 'Time map', mapSub: 'Each rectangle is one row: across, the period it applies to; up, the period it was known in that form. Click the map to pick both dates at once.',
    lgCur: 'still known today', lgOld: 'superseded later', lgAns: 'answer at the chosen dates', axV: 'effective date →', axK: 'knowledge date →', todayLine: 'today',
    chartTitle: 'Value by effective date', chartSub: (kn) => `Values as known on ${kn} against values known today. Red bands mark periods that changed afterwards.`,
    lgThen: (kn) => `as known on ${kn}`, lgNow: 'known today', lgGap: 'changed later', notNumeric: 'This rule\'s values are not numbers; see its rows instead.',
    cmpLead: 'Every rule whose value or unit differs between two (effective, knowledge) date pairs. Comparing one effective date at two knowledge dates shows the corrections made in between.',
    a: 'A', b: 'B', run: 'Compare', presetFix: 'Corrections: known → today', presetPeriod: 'Period change: previous day → this day',
    cmpNone: 'No value or unit differs between these two points.', cmpN: (n) => `${n} rule${n === 1 ? '' : 's'} differ.`,
    rule: 'Rule', status: 'Status', changed: 'Changed', added: 'Added', removed: 'Removed',
    guardLead: 'Checks that a new version of a table does not rewrite history: at one knowledge date, both tables must give the same answer on every day of the effective interval. The same check as `asof-contract guard` in CI.',
    baseline: 'Previous version (CSV)', candidate: 'New version', from: 'From', until: 'Until (exclusive)', guardRun: 'Check',
    guardNeed: 'Choose the previous version. The “Retroactive price correction” example comes with one.',
    guardOk: 'History kept: at this knowledge date both versions give the same answer on every day of the interval.', guardBad: (n) => `History rewritten in ${n} interval${n === 1 ? '' : 's'}.`, range: 'Interval', before: 'Previous version', after: 'New version',
    lintLead: 'Valid CSV that is probably wrong. The same checks as `asof-contract lint`.',
    maxRetro: 'Late correction after (days)', off: 'off', lintNone: 'No findings.', lintN: (n) => `${n} finding${n === 1 ? '' : 's'}.`,
    coverage: 'Coverage', coverageLead: 'Every rule must have a value throughout the interval at this knowledge date.', covOk: 'Every rule is covered throughout the interval.',
    lints: { 'mixed-units': 'Mixed units', 'effective-gap': 'Effective gap', withdrawn: 'Withdrawn', 'late-correction': 'Late correction' },
    rowsThis: 'Selected rule', rowsAll: 'All rules', state: 'State', cur: 'Current', old: 'Superseded', ans: 'Answer', value: 'Value', unit: 'Unit',
    sqlLead: 'Move the table into a database under the same contract: CREATE TABLE and INSERTs. The query below makes the database answer the same as-of question the same way.',
    dialect: 'Dialect', table: 'Table name', enforce: 'Let the database reject overlaps (btree_gist)', download: 'Download', asofQuery: 'As-of query',
    by: 'Built by', foot: 'Files are processed on this device with Rust/WebAssembly; the page can fetch only its own example tables.', format: 'CSV contract', code: 'Source code',
    loaded: (n, r, k) => `${n}: ${r} rows, ${k} rules`, badFile: 'Could not read the table', tooBig: 'The file is over the 2 MiB limit.',
    uploaded: 'Loaded', rowsN: 'rows', keysN: 'rules', eventsN: 'knowledge days', engineFail: 'The Rust engine could not be loaded',
  },
};
let lang = (navigator.language || '').toLowerCase().startsWith('tr') ? 'tr' : 'en';
try { const saved = localStorage.getItem('asof-lang'); if (saved === 'tr' || saved === 'en') lang = saved; } catch { /* storage unavailable */ }
const t = () => T[lang];

const LABELS = {
  'minimum-wage-gross': ['Brüt asgari ücret', 'Gross minimum wage'],
  'minimum-wage-net': ['Net asgari ücret', 'Net minimum wage'],
  'sgk-contribution-ceiling': ['SGK prim tavanı', 'Social security contribution ceiling'],
  'contribution-ceiling-multiple': ['Tavan katsayısı', 'Ceiling as a multiple of minimum wage'],
  'severance-ceiling': ['Kıdem tazminatı tavanı', 'Severance pay ceiling'],
  'sgk-employer-share': ['SGK işveren payı', 'Employer social security share'],
  'sgk-employer-discount': ['İşveren prim indirimi', 'Employer contribution discount'],
  'short-term-insurance-rate': ['Kısa vadeli sigorta primi', 'Short-term insurance rate'],
  'bagkur-rate': ['Bağ-Kur prim oranı', 'Self-employed (Bağ-Kur) rate'],
  'income-tax-bracket-1-limit': ['Gelir vergisi 1. dilim sınırı', 'Income tax bracket 1 limit'],
  'income-tax-bracket-2-limit': ['Gelir vergisi 2. dilim sınırı', 'Income tax bracket 2 limit'],
  'income-tax-bracket-3-limit': ['Gelir vergisi 3. dilim sınırı', 'Income tax bracket 3 limit'],
  'income-tax-bracket-4-limit': ['Gelir vergisi 4. dilim sınırı', 'Income tax bracket 4 limit'],
  'disability-deduction-degree-1': ['Engellilik indirimi, 1. derece', 'Disability deduction, degree 1'],
  'disability-deduction-degree-2': ['Engellilik indirimi, 2. derece', 'Disability deduction, degree 2'],
  'disability-deduction-degree-3': ['Engellilik indirimi, 3. derece', 'Disability deduction, degree 3'],
  'starter-plan': ['Başlangıç paketi fiyatı', 'Starter plan price'],
};
const label = (k) => LABELS[k] ? LABELS[k][lang === 'tr' ? 0 : 1] : k;

const DATASETS = {
  'bordro-history': {
    file: 'bordro-motoru-history.csv', name: ['Bordro Motoru parametre geçmişi', 'Bordro Motoru parameter history'],
    about: [
      'Türkiye bordro parametreleri, 2020–2026. Geçerlilik tarihleri yıl ve dönem bloklarından; bilgi tarihleri, korayoner.dev’deki <a href="https://github.com/onerkoray/onerkoray.github.io/commits/main/bordro/parametreler.js">parametre dosyasının herkese açık commit geçmişinden</a>. Düzeltmeler gerçek: işveren payı 25 Eylül 2026’ya kadar bütün yıllarda %21,75 yazıyordu.',
      'Turkish payroll parameters, 2020–2026. Effective dates come from the year and period blocks; knowledge dates from the <a href="https://github.com/onerkoray/onerkoray.github.io/commits/main/bordro/parametreler.js">public commit history</a> of the parameter file behind korayoner.dev. The corrections are real: until 25 September 2026 the employer share read 21.75% for every year.',
    ],
    key: 'sgk-employer-share', on: '2023-07-01', known: '2026-09-20',
  },
  retroactive: {
    file: 'retroactive.csv', baseline: 'retroactive-before.csv', name: ['Geriye dönük fiyat düzeltmesi', 'Retroactive price correction'],
    about: [
      'Sentetik örnek: 1 Temmuz’dan geçerli 19,00 USD’lik fiyat, 15 Ağustos’ta aynı tarihten geçerli 20,00 USD olarak düzeltiliyor. 14 Ağustos bilgisiyle Temmuz sorgusu eski fiyatı verir.',
      'Synthetic: a 19.00 USD price effective 1 July is corrected on 15 August to 20.00 USD from the same date. A July lookup with an August 14 knowledge date returns the old price.',
    ],
    key: 'starter-plan', on: '2025-07-01', known: '2025-08-14', guard: { from: '2025-07-01', until: '2026-01-01', known: '2025-08-15' },
  },
  'bordro-2023': {
    file: 'bordro-2023.csv', name: ['Bordro 2023 anlık görüntüsü', 'Payroll 2023 snapshot'],
    about: [
      'Bordro Motoru API’sinden 8 Aralık 2026’da alınmış üç parametre; 2023’ün iki dönemi.',
      'Three parameters from the Bordro Motoru API, captured on 8 December 2026; the two periods of 2023.',
    ],
    key: 'minimum-wage-gross', on: '2023-07-01', known: '2026-12-08',
  },
};

// ---------------------------------------------------------------- dates
const todayStr = (() => { const d = new Date(); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`; })();
const ms = (d) => Date.UTC(+d.slice(0, 4), +d.slice(5, 7) - 1, +d.slice(8, 10));
const iso = (n) => new Date(n).toISOString().slice(0, 10);
const addDays = (d, n) => iso(ms(d) + n * 864e5);
const DAY = 864e5;
const fmtNum = new Intl.NumberFormat('en-US');
const showVal = (r) => r ? `${r.value} ${r.unit}` : '—';
const isNum = (v) => /^-?\d+(\.\d+)?$/.test(v);

// ---------------------------------------------------------------- state
const S = { ds: null, wb: null, bytes: null, name: '', tl: [], byKey: new Map(), key: null, on: null, known: null, tab: 'map', q: '',
  baseline: null, baselineName: '', cmp: null, guardDates: null, lintMax: '', cov: null, rowsAll: false, sql: { dialect: 'postgres', table: 'asof_rules', enforce: false }, events: [] };

function toast(text, error = false) {
  const el = $('toast'); el.textContent = text; el.classList.toggle('error', error); el.hidden = false;
  clearTimeout(toast.t); toast.t = setTimeout(() => { el.hidden = true; }, 3200);
}

function load(bytes, name, dsId) {
  let wb;
  try { wb = new Workbench(bytes); } catch (e) { toast(`${t().badFile}: ${e}`, true); return false; }
  S.wb?.free?.();
  S.wb = wb; S.bytes = bytes; S.name = name; S.ds = dsId;
  S.tl = JSON.parse(wb.timelines());
  S.byKey = new Map(S.tl.map((x) => [x.key, x]));
  const ev = new Set();
  for (const k of S.tl) for (const e of k.entries) { ev.add(e.rule.known_from); if (e.rule.known_until) ev.add(e.rule.known_until); }
  S.events = [...ev].sort();
  S.cmp = null; S.guardDates = null; S.cov = null;
  return true;
}

function answer(key, on, known) {
  if (!S.wb || !key) return null;
  try { return JSON.parse(S.wb.explain(key, on, known)); } catch { return null; }
}
const ruleOf = (x) => x?.selected != null ? x.rows.find((r) => r.row === x.selected) : null;

// ---------------------------------------------------------------- hash
function writeHash() {
  const p = new URLSearchParams({ d: S.ds, k: S.key || '', on: S.on, kn: S.known, t: S.tab });
  history.replaceState(null, '', `#${p}`);
}
function readHash() { const p = new URLSearchParams(location.hash.slice(1)); return Object.fromEntries(p); }

// ---------------------------------------------------------------- chrome
function chrome() {
  document.documentElement.lang = lang;
  $('tagline').textContent = t().tagline;
  $('lbl-on').textContent = t().on; $('lbl-known').textContent = t().known; $('today').textContent = t().today;
  $('q').placeholder = t().search; $('keys-title').textContent = t().keys;
  $('upload-btn').title = t().upload; $('drop-text').textContent = t().drop;
  $('lang').textContent = lang === 'tr' ? 'EN' : 'TR';
  $('lang').title = lang === 'tr' ? 'English' : 'Türkçe';
  const sel = $('dataset');
  sel.innerHTML = Object.entries(DATASETS).map(([id, d]) => `<option value="${id}">${esc(d.name[lang === 'tr' ? 0 : 1])}</option>`).join('')
    + (S.ds === 'upload' ? `<option value="upload">${esc(t().uploaded)}: ${esc(S.name)}</option>` : '');
  sel.value = S.ds;
  $('foot').innerHTML = `<span class="by">${esc(t().by)} <a href="https://korayoner.dev/koray-oner/">Koray Öner</a></span><span>asof-contract <span class="mono" id="ver"></span></span><span>${esc(t().foot)}</span><a href="https://github.com/onerkoray/asof-contract#csv-contract">${esc(t().format)}</a><a href="https://github.com/onerkoray/asof-contract">${esc(t().code)}</a><span>Apache-2.0</span>`;
  try { $('ver').textContent = version(); } catch { /* not loaded yet */ }
}

function renderAll() {
  if (S.whyKey !== S.key) { S.whyAll = false; S.whyKey = S.key; }
  $('on').value = S.on; $('known').value = S.known;
  $('today').setAttribute('aria-pressed', String(S.known === todayStr));
  renderKeys(); renderInsp(); renderTabs(); renderTab(); writeHash();
}

// ---------------------------------------------------------------- sidebar
function renderKeys() {
  const q = S.q.toLowerCase();
  const list = S.tl.filter((k) => !q || k.key.includes(q) || label(k.key).toLowerCase().includes(q));
  $('keys-count').textContent = `${list.length}/${S.tl.length}`;
  $('keys').innerHTML = list.map((k) => {
    const then = ruleOf(answer(k.key, S.on, S.known)), now = ruleOf(answer(k.key, S.on, todayStr));
    const drift = (then?.row ?? null) !== (now?.row ?? null) && showVal(then?.rule) !== showVal(now?.rule);
    const v = then ? short(then.rule.value, then.rule.unit) : '—';
    return `<button class="key" role="option" data-key="${esc(k.key)}" aria-selected="${k.key === S.key}">
      <span class="n">${esc(label(k.key))}</span><span class="id">${esc(k.key)}</span>
      <span class="v${then ? '' : ' none'}">${esc(v)}${drift ? `<span class="mark">~ ${now ? esc(short(now.rule.value, now.rule.unit)) : '—'}</span>` : ''}</span></button>`;
  }).join('');
  const d = DATASETS[S.ds];
  const rows = S.tl.reduce((a, k) => a + k.entries.length, 0);
  $('ds-card').innerHTML = `<b>${esc(d ? d.name[lang === 'tr' ? 0 : 1] : S.name)}</b>${d ? d.about[lang === 'tr' ? 0 : 1] : ''}
    <div class="facts"><span>${fmtNum.format(rows)} ${t().rowsN}</span><span>${S.tl.length} ${t().keysN}</span><span>${S.events.length} ${t().eventsN}</span></div>`;
}
function short(v, unit) {
  const u = { '%': '%', 'percentage-points': 'pp', 'x-minimum-wage': '×' }[unit] ?? unit.split('/')[0];
  return isNum(v) && Math.abs(+v) >= 10000 ? `${fmtNum.format(Math.round(+v))} ${u}` : `${v} ${u}`;
}
$('keys').addEventListener('click', (e) => { const b = e.target.closest('[data-key]'); if (b) { S.key = b.dataset.key; renderAll(); } });
$('q').addEventListener('input', () => { S.q = $('q').value.trim(); renderKeys(); });

// ---------------------------------------------------------------- inspector
function renderInsp() {
  const x = answer(S.key, S.on, S.known), sel = ruleOf(x);
  const nowX = answer(S.key, S.on, todayStr), now = ruleOf(nowX);
  const r = sel?.rule;
  const L = t();
  let drift = '';
  if (S.known < todayStr && showVal(r) !== showVal(now?.rule)) {
    drift = now ? (r ? L.drift(esc(showVal(now.rule)), now.row, now.rule.known_from) : L.driftNew(esc(showVal(now.rule)), now.row, now.rule.known_from)) : L.driftNone;
    drift = `<div class="drift">${drift}</div>`;
  }
  const entry = S.byKey.get(S.key)?.entries.find((e) => e.row === sel?.row);
  const src = r?.source ? sourceLink(r.source) : '';
  const qText = L.q(`<span class="d v">${S.on}</span>`, `<span class="d k">${S.known}</span>`);
  const file = S.ds === 'upload' ? S.name : `examples/${DATASETS[S.ds].file}`;
  const cmd = `asof-contract get ${file} \\\n  --key ${S.key} --on ${S.on} --known-on ${S.known}\nasof-contract explain ${file} \\\n  --key ${S.key} --on ${S.on} --known-on ${S.known}`;
  $('insp').innerHTML = `
    <div class="ans-card">
      <div class="q"><b style="color:var(--text);font-weight:600">${esc(label(S.key))}</b><br>${qText}</div>
      ${r ? `<div class="big">${esc(r.value)}</div><div class="unit">${esc(r.unit)}</div>` : `<div class="big none">${L.none}</div>`}
      ${r ? `<dl class="meta">
        <dt>${L.row}</dt><dd>${sel.row}</dd>
        <dt>${L.valid}</dt><dd>${r.valid_from} → ${r.valid_until || L.open}</dd>
        <dt>${L.knownAx}</dt><dd>${r.known_from} → ${r.known_until || L.open}</dd>
        ${entry && entry.retroactive_days > 0 ? `<dt>${L.retro}</dt><dd>${fmtNum.format(entry.retroactive_days)} ${L.days}</dd>` : ''}
        ${src ? `<dt>${L.source}</dt><dd>${src}</dd>` : ''}</dl>` : ''}
      ${drift}
    </div>
    <div class="sec"><h4>${L.why}<span class="faint mono" style="font-weight:400">${x?.rows.length ?? 0} ${L.rowsN}</span></h4><ul class="why">${whyRows(x).map((c, i) => `
      <li data-row="${c.row}" style="cursor:pointer"${i >= 4 && !S.whyAll ? ' hidden' : ''}><span class="g ${c.verdict === 'selected' ? 'sel' : 'no'}">${c.verdict === 'selected' ? '✓' : '×'}</span>
      <span class="t"><b>${esc(c.rule.value)} ${esc(c.rule.unit)}</b> · ${L.verdict[c.verdict] || c.verdict}
      <small>${L.row} ${c.row} · ${c.rule.valid_from}→${c.rule.valid_until || '∞'} · ${c.rule.known_from}→${c.rule.known_until || '∞'}</small></span></li>`).join('')}</ul>
      ${(x?.rows.length ?? 0) > 4 && !S.whyAll ? `<button class="copy" id="why-all" style="margin-top:8px">${L.more(x.rows.length - 4)}</button>` : ''}</div>
    <div class="sec"><h4>${L.cli}<button class="copy" id="copy-cmd">${L.copy}</button></h4><pre class="cmd">${esc(cmd)}</pre></div>`;
  if ($('why-all')) $('why-all').onclick = () => { S.whyAll = true; renderInsp(); };
  $('copy-cmd').onclick = () => navigator.clipboard?.writeText(cmd.replace(/\\\n\s+/g, '')).then(() => toast(L.copied));
}
// The selected row first, then rows that cover the same effective date (they
// lost on the knowledge axis), then the rest in file order.
function whyRows(x) {
  if (!x) return [];
  const rank = (c) => c.verdict === 'selected' ? 0 : (c.verdict === 'not_yet_known' || c.verdict === 'no_longer_known') && c.rule.valid_from <= S.on && (!c.rule.valid_until || S.on < c.rule.valid_until) ? 1 : 2;
  return [...x.rows].sort((a, b) => rank(a) - rank(b) || a.row - b.row);
}
$('insp').addEventListener('click', (e) => {
  const li = e.target.closest('[data-row]'); if (!li) return;
  const en = S.byKey.get(S.key)?.entries.find((x) => x.row === +li.dataset.row); if (!en) return;
  S.on = en.rule.valid_from; S.known = en.rule.known_from; renderAll();
});
function sourceLink(s) {
  try {
    const u = new URL(s);
    if (u.protocol !== 'https:' && u.protocol !== 'http:') return esc(s);
    let txt = u.hostname.replace(/^www\./, '');
    const m = u.pathname.match(/\/blob\/([0-9a-f]{7})[0-9a-f]*\//);
    if (u.hostname === 'github.com' && m) txt = `github.com · commit ${m[1]}`;
    return `<a href="${esc(u.href)}" target="_blank" rel="noopener noreferrer">${esc(txt)} ↗</a>`;
  } catch { return esc(s); }
}

// ---------------------------------------------------------------- tabs
const TABS = ['map', 'compare', 'guard', 'lint', 'rows', 'sql'];
function renderTabs() {
  let findings = null;
  try { findings = JSON.parse(S.wb.lint(S.lintMax === '' ? -1 : +S.lintMax)).length; } catch { /* shown in the tab */ }
  $('tabs').innerHTML = TABS.map((id) => `<button role="tab" data-tab="${id}" aria-selected="${S.tab === id}">${t().tabs[id]}${id === 'lint' && findings != null ? `<span class="count${findings ? ' warn' : ''}">${findings}</span>` : ''}${id === 'rows' ? `<span class="count">${S.byKey.get(S.key)?.entries.length ?? ''}</span>` : ''}</button>`).join('');
}
$('tabs').addEventListener('click', (e) => { const b = e.target.closest('[data-tab]'); if (b) { S.tab = b.dataset.tab; renderTabs(); renderTab(); writeHash(); } });
function renderTab() {
  for (const id of TABS) $(`tab-${id}`).hidden = id !== S.tab;
  ({ map: renderMap, compare: renderCompare, guard: renderGuard, lint: renderLint, rows: renderRows, sql: renderSql })[S.tab]();
}

// ---------------------------------------------------------------- time map
function el(tag, attrs = {}, parent) {
  const n = document.createElementNS(SVGNS, tag);
  for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
  parent?.append(n); return n;
}
function ticks(a, b) {
  const span = (b - a) / DAY, out = [];
  const d0 = new Date(a);
  let y = d0.getUTCFullYear(), m = d0.getUTCMonth();
  const step = span > 1500 ? 12 : span > 500 ? 6 : span > 160 ? 3 : span > 45 ? 1 : 0;
  if (step === 0) { for (let n = Math.ceil(a / (7 * DAY)) * 7 * DAY; n <= b; n += 7 * DAY) out.push(n); return out.map((n) => [n, iso(n).slice(5)]); }
  m = Math.ceil(m / step) * step;
  for (;;) { const n = Date.UTC(y + Math.floor(m / 12), m % 12, 1); if (n > b) break; if (n >= a) out.push(n); m += step; }
  return out.map((n) => [n, step >= 12 ? iso(n).slice(0, 4) : iso(n).slice(0, 7)]);
}
function domains(entries) {
  let v0 = Infinity, v1 = -Infinity, k0 = Infinity, k1 = -Infinity, vOpen = false, kOpen = false;
  for (const e of entries) {
    const r = e.rule;
    v0 = Math.min(v0, ms(r.valid_from)); v1 = Math.max(v1, ms(r.valid_until || r.valid_from)); vOpen ||= !r.valid_until;
    k0 = Math.min(k0, ms(r.known_from)); k1 = Math.max(k1, ms(r.known_until || r.known_from)); kOpen ||= !r.known_until;
  }
  v0 = Math.min(v0, ms(S.on)); v1 = Math.max(v1, ms(S.on) + DAY);
  k0 = Math.min(k0, ms(S.known)); k1 = Math.max(k1, ms(S.known) + DAY, ms(todayStr));
  const pv = Math.max((v1 - v0) * (vOpen ? 0.12 : 0.03), (vOpen ? 150 : 15) * DAY), pk = Math.max((k1 - k0) * 0.06, 3 * DAY);
  return { v0: v0 - pv * 0.25, v1: v1 + pv, k0: k0 - pk * 0.3, k1: k1 + pk };
}
function renderMap() {
  const L = t(), k = S.byKey.get(S.key);
  const tab = $('tab-map');
  if (!k) { tab.innerHTML = ''; return; }
  tab.innerHTML = `
    <div class="card"><div class="card-head"><div><h3>${L.mapTitle} · ${esc(label(S.key))}</h3><p class="sub">${L.mapSub}</p></div></div>
      <div class="legend"><span><i class="cur"></i>${L.lgCur}</span><span><i class="old"></i>${L.lgOld}</span><span><i class="ans"></i>${L.lgAns}</span></div>
      <div id="map-host"></div></div>
    <div class="card"><div class="card-head"><div><h3>${L.chartTitle}</h3><p class="sub">${L.chartSub(S.known)}</p></div></div>
      <div class="legend"><span><i class="line" style="background:var(--known)"></i>${L.lgThen(S.known)}</span><span><i class="line" style="background:repeating-linear-gradient(90deg,var(--muted) 0 5px,transparent 5px 9px)"></i>${L.lgNow}</span><span><i style="background:var(--drift-bg)"></i>${L.lgGap}</span></div>
      <div id="chart-host"></div></div>`;
  drawMap($('map-host'), k);
  drawChart($('chart-host'), k);
}
function drawMap(host, k) {
  const L = t(), W = Math.max(host.clientWidth, 320), H = 300, ml = 70, mr = 14, mt = 14, mb = 40;
  const D = domains(k.entries);
  const x = (d) => ml + (ms(d) - D.v0) / (D.v1 - D.v0) * (W - ml - mr);
  const y = (d) => H - mb - (ms(d) - D.k0) / (D.k1 - D.k0) * (H - mt - mb);
  const svg = el('svg', { class: 'map', viewBox: `0 0 ${W} ${H}`, width: W, height: H, role: 'img', 'aria-label': `${L.mapTitle}: ${label(S.key)}` });
  const defs = el('defs', {}, svg);
  const pat = el('pattern', { id: 'hatch', width: 6, height: 6, patternUnits: 'userSpaceOnUse', patternTransform: 'rotate(45)' }, defs);
  el('line', { x1: 0, y1: 0, x2: 0, y2: 6, class: 'hatch-line' }, pat);
  const clip = el('clipPath', { id: 'plot' }, defs); el('rect', { x: ml, y: mt, width: W - ml - mr, height: H - mt - mb }, clip);
  for (const [n, txt] of ticks(D.v0, D.v1)) { const px = x(iso(n)); el('line', { x1: px, x2: px, y1: mt, y2: H - mb, class: 'grid' }, svg); el('text', { x: px, y: H - mb + 15, 'text-anchor': 'middle', class: 'tick' }, svg).textContent = txt; }
  for (const [n, txt] of ticks(D.k0, D.k1)) { const py = y(iso(n)); el('line', { x1: ml, x2: W - mr, y1: py, y2: py, class: 'grid' }, svg); el('text', { x: ml - 8, y: py + 4, 'text-anchor': 'end', class: 'tick' }, svg).textContent = txt; }
  el('text', { x: W - mr, y: H - 6, 'text-anchor': 'end', class: 'axis-t v' }, svg).textContent = L.axV;
  el('text', { x: 10, y: mt + 4, class: 'axis-t k', transform: `rotate(-90 10 ${mt + 4})`, 'text-anchor': 'end' }, svg).textContent = L.axK;
  const ty = y(todayStr);
  if (ty > mt && ty < H - mb) { el('line', { x1: ml, x2: W - mr, y1: ty, y2: ty, class: 'now' }, svg); el('text', { x: W - mr - 2, y: ty - 4, 'text-anchor': 'end', class: 'tick' }, svg).textContent = L.todayLine; }
  const ans = ruleOf(answer(S.key, S.on, S.known))?.row;
  const g = el('g', { 'clip-path': 'url(#plot)' }, svg);
  for (const e of k.entries) {
    const r = e.rule;
    const x1 = x(r.valid_from), x2 = r.valid_until ? x(r.valid_until) : W - mr + 4;
    const yb = y(r.known_from), yt = r.known_until ? y(r.known_until) : mt - 4;
    const grp = el('g', { class: `r ${e.superseded ? 'old' : 'cur'}${e.row === ans ? ' ans' : ''}`, 'data-row': e.row }, g);
    const w = Math.max(x2 - x1 - 1, 2), h = Math.max(yb - yt - 1, 3);
    el('rect', { x: x1 + 0.5, y: yt + 0.5, width: w, height: h }, grp);
    const txt = r.value, tw = txt.length * 6.7 + 10;
    if (w > tw && h > 17) el('text', { x: x1 + 6, y: Math.min(yb - 6, Math.max(yt + 15, mt + 15)) }, grp).textContent = txt;
  }
  // crosshair
  const cx = x(S.on), cy = y(S.known);
  el('line', { x1: cx, x2: cx, y1: mt, y2: H - mb, class: 'cross-v' }, svg);
  el('line', { x1: ml, x2: W - mr, y1: cy, y2: cy, class: 'cross-k' }, svg);
  el('circle', { cx, cy, r: 5, class: 'cross-dot' }, svg);
  const lv = el('text', { x: Math.min(Math.max(cx, ml + 34), W - mr - 34), y: H - mb + 29, 'text-anchor': 'middle', class: 'cross-lbl v' }, svg); lv.textContent = S.on;
  const lk = el('text', { x: ml - 8, y: Math.min(Math.max(cy - 7, mt + 8), H - mb - 4), 'text-anchor': 'end', class: 'cross-lbl k' }, svg); lk.textContent = S.known.slice(2);
  host.replaceChildren(svg);
  const inv = (ev) => {
    const b = svg.getBoundingClientRect(), px = (ev.clientX - b.left) * W / b.width, py = (ev.clientY - b.top) * H / b.height;
    return { on: iso(Math.round((D.v0 + (px - ml) / (W - ml - mr) * (D.v1 - D.v0)) / DAY) * DAY), known: iso(Math.round((D.k0 + (H - mb - py) / (H - mt - mb) * (D.k1 - D.k0)) / DAY) * DAY), px, py };
  };
  svg.addEventListener('click', (ev) => { const p = inv(ev); if (p.px < ml || p.py > H - mb) return; S.on = p.on; S.known = p.known; renderAll(); });
  svg.addEventListener('mousemove', (ev) => {
    const r = ev.target.closest?.('.r'); const tip = $('tip');
    if (!r) { tip.hidden = true; return; }
    const en = k.entries.find((e) => e.row === +r.dataset.row), ru = en.rule;
    tip.innerHTML = `<b>${esc(ru.value)}</b> <span class="muted">${esc(ru.unit)}</span><div class="r"><span>${L.row}</span><span>${en.row}</span><span>${L.valid}</span><span>${ru.valid_from} → ${ru.valid_until || L.open}</span><span>${L.knownAx}</span><span>${ru.known_from} → ${ru.known_until || L.open}</span><span>${L.state}</span><span>${en.superseded ? L.old : L.cur}</span></div>`;
    tip.hidden = false; tip.style.left = `${Math.min(ev.clientX + 14, innerWidth - 330)}px`; tip.style.top = `${ev.clientY + 14}px`;
  });
  svg.addEventListener('mouseleave', () => { $('tip').hidden = true; });
}

function segments(k, known) {
  const b = new Set();
  for (const e of k.entries) { b.add(e.rule.valid_from); if (e.rule.valid_until) b.add(e.rule.valid_until); }
  const pts = [...b].sort(), out = [];
  for (let i = 0; i < pts.length; i++) {
    const sel = ruleOf(answer(k.key, pts[i], known));
    const end = pts[i + 1] || null;
    if (sel) out.push({ from: pts[i], to: end, value: sel.rule.value, unit: sel.rule.unit, row: sel.row });
    else out.push({ from: pts[i], to: end, value: null });
  }
  return out;
}
function drawChart(host, k) {
  const L = t();
  if (!k.entries.every((e) => isNum(e.rule.value))) { host.innerHTML = `<p class="empty">${L.notNumeric}</p>`; return; }
  const W = Math.max(host.clientWidth, 320), H = 210, ml = 70, mr = 14, mt = 14, mb = 26;
  const D = domains(k.entries);
  const x = (d) => ml + (ms(d) - D.v0) / (D.v1 - D.v0) * (W - ml - mr);
  const xEnd = (d) => d ? x(d) : W - mr;
  const then = segments(k, S.known), now = segments(k, todayStr);
  const vals = [...then, ...now].filter((s) => s.value != null).map((s) => +s.value);
  if (!vals.length) { host.innerHTML = ''; return; }
  let lo = Math.min(...vals), hi = Math.max(...vals);
  if (lo === hi) { lo -= Math.abs(lo) * 0.1 || 1; hi += Math.abs(hi) * 0.1 || 1; }
  const pad = (hi - lo) * 0.12; lo = lo >= 0 && lo - pad < 0 ? 0 : lo - pad; hi += pad;
  const y = (v) => H - mb - (v - lo) / (hi - lo) * (H - mt - mb);
  const svg = el('svg', { class: 'chart', viewBox: `0 0 ${W} ${H}`, width: W, height: H, role: 'img', 'aria-label': L.chartTitle });
  for (const v of niceTicks(lo, hi, 4)) { const py = y(v); el('line', { x1: ml, x2: W - mr, y1: py, y2: py, class: 'grid' }, svg); el('text', { x: ml - 8, y: py + 4, 'text-anchor': 'end', class: 'tick' }, svg).textContent = compact(v); }
  for (const [n, txt] of ticks(D.v0, D.v1)) el('text', { x: x(iso(n)), y: H - 8, 'text-anchor': 'middle', class: 'tick' }, svg).textContent = txt;
  // amber bands where the value then differs from the value now
  for (const s of then) {
    const n = now.find((z) => z.from <= s.from && (!z.to || (s.to && s.to <= z.to)) ) || now.find((z) => z.from === s.from);
    const differs = !n || n.value !== s.value;
    if (differs && (s.value != null || n?.value != null)) el('rect', { x: x(s.from), y: mt, width: Math.max(xEnd(s.to) - x(s.from), 1), height: H - mt - mb, class: 'gap' }, svg);
  }
  const path = (segs) => segs.filter((s) => s.value != null).map((s) => `M${x(s.from)},${y(+s.value)}H${xEnd(s.to)}`).join('');
  el('path', { d: path(now), class: 'now' }, svg);
  el('path', { d: path(then), class: 'then' }, svg);
  for (const s of then) if (s.value != null) {
    const w = xEnd(s.to) - x(s.from), txt = compact(+s.value);
    if (w > txt.length * 6.6 + 8) el('text', { x: x(s.from) + 4, y: y(+s.value) - 6, class: 'lbl' }, svg).textContent = txt;
  }
  const vx = x(S.on); el('line', { x1: vx, x2: vx, y1: mt, y2: H - mb, class: 'vline' }, svg);
  const cur = then.find((s) => s.from <= S.on && (!s.to || S.on < s.to));
  if (cur?.value != null) el('circle', { cx: vx, cy: y(+cur.value), r: 4.5, class: 'dot' }, svg);
  host.replaceChildren(svg);
  svg.addEventListener('click', (ev) => {
    const b = svg.getBoundingClientRect(), px = (ev.clientX - b.left) * W / b.width; if (px < ml) return;
    S.on = iso(Math.round((D.v0 + (px - ml) / (W - ml - mr) * (D.v1 - D.v0)) / DAY) * DAY); renderAll();
  });
  svg.style.cursor = 'crosshair';
}
function niceTicks(lo, hi, n) {
  const raw = (hi - lo) / n, mag = 10 ** Math.floor(Math.log10(raw)), f = raw / mag;
  const step = (f <= 1 ? 1 : f <= 2 ? 2 : f <= 2.5 ? 2.5 : f <= 5 ? 5 : 10) * mag, out = [];
  for (let v = Math.ceil(lo / step) * step; v <= hi + step * 1e-9; v += step) out.push(+v.toFixed(10));
  return out;
}
function compact(v) {
  const a = Math.abs(v);
  if (a >= 1e6) return `${(v / 1e6).toFixed(a >= 1e7 ? 0 : 1)}M`;
  if (a >= 1e4) return `${(v / 1e3).toFixed(a >= 1e5 ? 0 : 1)}k`;
  return Number.isInteger(v) ? String(v) : v.toFixed(2).replace(/\.?0+$/, '');
}

// ---------------------------------------------------------------- compare
function renderCompare() {
  const L = t();
  S.cmp ??= { a: [S.on, S.known], b: [S.on, todayStr] };
  const [a, b] = [S.cmp.a, S.cmp.b];
  let rep = null, err = '';
  try { rep = JSON.parse(S.wb.diff(a[0], b[0], a[1], b[1])); } catch (e) { err = String(e); }
  const status = (c) => !c.before ? ['p-add', '+', L.added] : !c.after ? ['p-del', '−', L.removed] : ['p-chg', '~', L.changed];
  $('tab-compare').innerHTML = `<p class="lead">${L.cmpLead}</p>
    <div class="controls">
      <div class="pair"><b>${L.a}</b>${dateField('ca-on', L.on, a[0], 'v')}${dateField('ca-kn', L.known, a[1], 'k')}</div>
      <span class="arrow">→</span>
      <div class="pair"><b>${L.b}</b>${dateField('cb-on', L.on, b[0], 'v')}${dateField('cb-kn', L.known, b[1], 'k')}</div>
    </div>
    <div class="controls"><button class="btn" id="preset-fix">${L.presetFix}</button><button class="btn" id="preset-period">${L.presetPeriod}</button></div>
    ${err ? `<p class="bad">${esc(err)}</p>` : `<p><b>${rep.changes.length ? L.cmpN(rep.changes.length) : L.cmpNone}</b></p>`}
    ${rep?.changes.length ? `<div class="wrap-tbl"><table class="tbl"><thead><tr><th>${L.rule}</th><th>${L.status}</th><th class="r">A · ${a[0]} / ${a[1]}</th><th class="r">B · ${b[0]} / ${b[1]}</th></tr></thead><tbody>
      ${rep.changes.map((c) => { const [cls, g, w] = status(c); return `<tr class="click" data-key="${esc(c.key)}"><td>${esc(label(c.key))}<div class="faint mono" style="font-size:11px">${esc(c.key)}</div></td><td><span class="pill ${cls}"><i>${g}</i>${w}</span></td><td class="r"><span class="${c.before && c.after ? 'from' : ''}">${esc(showVal(c.before))}</span></td><td class="r"><span class="${c.before && c.after ? 'to' : ''}">${esc(showVal(c.after))}</span></td></tr>`; }).join('')}
    </tbody></table></div>` : ''}`;
  const upd = () => { S.cmp = { a: [$('ca-on').value, $('ca-kn').value], b: [$('cb-on').value, $('cb-kn').value] }; if (S.cmp.a.concat(S.cmp.b).every(Boolean)) renderCompare(); };
  for (const id of ['ca-on', 'ca-kn', 'cb-on', 'cb-kn']) $(id).addEventListener('change', upd);
  $('preset-fix').onclick = () => { S.cmp = { a: [S.on, S.known], b: [S.on, todayStr] }; renderCompare(); };
  $('preset-period').onclick = () => { S.cmp = { a: [addDays(S.on, -1), S.known], b: [S.on, S.known] }; renderCompare(); };
  $('tab-compare').querySelector('tbody')?.addEventListener('click', (e) => { const r = e.target.closest('[data-key]'); if (r) { S.key = r.dataset.key; S.tab = 'map'; renderAll(); } });
}
const dateField = (id, lab, val, cls) => `<label class="field ${cls}"><span>${lab}</span><input type="date" id="${id}" value="${val}" required></label>`;

// ---------------------------------------------------------------- guard
function renderGuard() {
  const L = t(), d = DATASETS[S.ds];
  S.guardDates ??= d?.guard ? { ...d.guard } : { from: S.on, until: addDays(S.on, 365), known: S.known };
  const g = S.guardDates;
  let out = '';
  if (S.baseline) {
    try {
      const rep = JSON.parse(guard(S.baseline, S.bytes, g.from, g.until, g.known));
      out = rep.changes.length ? `<p class="bad"><b>× ${L.guardBad(rep.changes.length)}</b></p><div class="wrap-tbl"><table class="tbl"><thead><tr><th>${L.rule}</th><th>${L.range}</th><th class="r">${L.before}</th><th class="r">${L.after}</th></tr></thead><tbody>${rep.changes.map((c) => `<tr><td>${esc(label(c.key))}</td><td class="mono">${c.valid_from} → ${c.valid_until}</td><td class="r"><span class="from">${esc(showVal(c.baseline))}</span></td><td class="r"><span class="to">${esc(showVal(c.candidate))}</span></td></tr>`).join('')}</tbody></table></div>`
        : `<p class="ok"><b>✓ ${L.guardOk}</b></p>`;
    } catch (e) { out = `<p class="bad">${esc(e)}</p>`; }
  } else out = `<p class="empty">${L.guardNeed}</p>`;
  $('tab-guard').innerHTML = `<p class="lead">${L.guardLead.replace(/`([^`]+)`/g, '<code class="mono">$1</code>')}</p>
    <div class="controls">
      <label class="field"><span>${L.baseline}</span><input type="file" id="g-base" accept=".csv,text/csv"></label>
      <div class="field"><span>${L.candidate}</span><div class="mono" style="height:32px;display:flex;align-items:center">${esc(S.name)}</div></div>
    </div>
    ${S.baseline ? `<p class="faint mono" style="font-size:12px;margin-top:-6px">${L.baseline}: ${esc(S.baselineName)}</p>` : ''}
    <div class="controls">${dateField('g-from', L.from, g.from, 'v')}${dateField('g-until', L.until, g.until, 'v')}${dateField('g-kn', L.known, g.known, 'k')}</div>
    ${out}`;
  $('g-base').addEventListener('change', async (e) => { const f = e.target.files[0]; if (!f) return; S.baseline = new Uint8Array(await f.arrayBuffer()); S.baselineName = f.name; renderGuard(); });
  for (const id of ['g-from', 'g-until', 'g-kn']) $(id).addEventListener('change', () => { S.guardDates = { from: $('g-from').value, until: $('g-until').value, known: $('g-kn').value }; renderGuard(); });
}

// ---------------------------------------------------------------- lint
function renderLint() {
  const L = t();
  let findings = [], err = '';
  try { findings = JSON.parse(S.wb.lint(S.lintMax === '' ? -1 : +S.lintMax)); } catch (e) { err = String(e); }
  const all = S.tl.flatMap((k) => k.entries.map((e) => e.rule));
  S.cov ??= { from: all.reduce((m, r) => r.valid_from < m ? r.valid_from : m, '9999'), until: all.reduce((m, r) => (r.valid_until || '0000') > m ? r.valid_until : m, '0000'), known: todayStr };
  let cov = '';
  try { const c = S.wb.coverage(S.cov.from, S.cov.until, S.cov.known); cov = c ? `<p class="bad">× ${esc(c)}</p>` : `<p class="ok">✓ ${L.covOk}</p>`; } catch (e) { cov = `<p class="bad">${esc(e)}</p>`; }
  const cls = { 'mixed-units': 'p-del', 'effective-gap': 'p-chg', withdrawn: 'p-old', 'late-correction': 'p-ans' };
  $('tab-lint').innerHTML = `<p class="lead">${L.lintLead.replace(/`([^`]+)`/g, '<code class="mono">$1</code>')}</p>
    <div class="controls"><label class="field"><span>${L.maxRetro}</span><input type="number" min="0" id="l-max" value="${S.lintMax}" placeholder="${L.off}" style="width:150px"></label></div>
    <div class="card">${err ? `<p class="bad">${esc(err)}</p>` : `<h3>${findings.length ? L.lintN(findings.length) : L.lintNone}</h3>`}
      ${findings.map((f) => `<div class="finding"><span class="pill ${cls[f.lint] || 'p-chg'}">${esc(L.lints[f.lint] || f.lint)}</span><div><a href="#" data-key="${esc(f.key)}" class="mono" style="font-size:12.5px">${esc(f.key)}</a> <span class="faint mono" style="font-size:11px">${L.row} ${f.rows.join(', ')}</span><div class="m">${esc(f.message)}</div></div></div>`).join('')}</div>
    <div class="card"><h3>${L.coverage}</h3><p class="sub">${L.coverageLead}</p>
      <div class="controls">${dateField('c-from', L.from, S.cov.from, 'v')}${dateField('c-until', L.until, S.cov.until, 'v')}${dateField('c-kn', L.known, S.cov.known, 'k')}</div>${cov}</div>`;
  $('l-max').addEventListener('change', () => { S.lintMax = $('l-max').value; renderTabs(); renderLint(); });
  for (const id of ['c-from', 'c-until', 'c-kn']) $(id).addEventListener('change', () => { S.cov = { from: $('c-from').value, until: $('c-until').value, known: $('c-kn').value }; renderLint(); });
  $('tab-lint').addEventListener('click', (e) => { const a = e.target.closest('[data-key]'); if (a) { e.preventDefault(); S.key = a.dataset.key; S.tab = 'rows'; renderAll(); } });
}

// ---------------------------------------------------------------- rows
function renderRows() {
  const L = t();
  const keys = S.rowsAll ? S.tl : [S.byKey.get(S.key)].filter(Boolean);
  const ans = ruleOf(answer(S.key, S.on, S.known))?.row;
  const rows = keys.flatMap((k) => k.entries.map((e) => ({ k: k.key, e })));
  $('tab-rows').innerHTML = `<div class="controls"><label class="check"><input type="radio" name="rows" value="0" ${S.rowsAll ? '' : 'checked'}>${L.rowsThis}</label><label class="check"><input type="radio" name="rows" value="1" ${S.rowsAll ? 'checked' : ''}>${L.rowsAll} <span class="faint">(${S.tl.reduce((a, k) => a + k.entries.length, 0)})</span></label></div>
    <div class="wrap-tbl"><table class="tbl"><thead><tr><th class="r">${L.row}</th>${S.rowsAll ? `<th>${L.rule}</th>` : ''}<th>${L.valid}</th><th>${L.knownAx}</th><th class="r">${L.value}</th><th>${L.unit}</th><th>${L.state}</th><th class="r">${L.retro}</th><th>${L.source}</th></tr></thead><tbody>
    ${rows.map(({ k, e }) => { const r = e.rule, isAns = k === S.key && e.row === ans; return `<tr class="click${isAns ? ' ans' : ''}" data-key="${esc(k)}" data-row="${e.row}"><td class="r">${e.row}</td>${S.rowsAll ? `<td>${esc(label(k))}</td>` : ''}<td class="mono">${r.valid_from} → ${r.valid_until || '∞'}</td><td class="mono">${r.known_from} → ${r.known_until || '∞'}</td><td class="r">${esc(r.value)}</td><td class="mono faint">${esc(r.unit)}</td><td>${isAns ? `<span class="pill p-ans"><i>✓</i>${L.ans}</span>` : e.superseded ? `<span class="pill p-old"><i>×</i>${L.old}</span>` : `<span class="pill p-cur"><i>=</i>${L.cur}</span>`}</td><td class="r">${e.retroactive_days ? fmtNum.format(e.retroactive_days) : '—'}</td><td>${sourceLink(r.source)}</td></tr>`; }).join('')}
    </tbody></table></div>`;
  for (const r of document.querySelectorAll('input[name=rows]')) r.addEventListener('change', () => { S.rowsAll = r.value === '1'; renderRows(); });
  $('tab-rows').querySelector('tbody').addEventListener('click', (e) => {
    if (e.target.closest('a')) return;
    const tr = e.target.closest('[data-row]'); if (!tr) return;
    const en = S.byKey.get(tr.dataset.key).entries.find((x) => x.row === +tr.dataset.row);
    S.key = tr.dataset.key; S.on = en.rule.valid_from; S.known = en.rule.known_from; renderAll();
  });
}

// ---------------------------------------------------------------- sql
function highlight(sql) {
  const kw = (s) => esc(s).replace(/\b(CREATE TABLE|CREATE EXTENSION IF NOT EXISTS|INSERT INTO|VALUES|SELECT|FROM|WHERE|AND|OR|IS NULL|NOT NULL|PRIMARY KEY|CHECK|CONSTRAINT|EXCLUDE USING|DATE|NULL|BEGIN|COMMIT|GO)\b/g, '<span class="k">$1</span>');
  return sql.split('\n').map((line) => line.trimStart().startsWith('--') ? `<span class="c">${esc(line)}</span>` : line.split(/(N?'(?:[^']|'')*')/).map((p, i) => i % 2 ? `<span class="s">${esc(p)}</span>` : kw(p)).join('')).join('\n');
}
function renderSql() {
  const L = t(), q = S.sql;
  let sql = '', qq = '';
  try { sql = S.wb.export(q.dialect, q.table, q.dialect === 'postgres' && q.enforce); qq = query(q.dialect, q.table); } catch (e) { sql = `-- ${e}`; }
  $('tab-sql').innerHTML = `<p class="lead">${L.sqlLead}</p>
    <div class="controls"><label class="field"><span>${L.dialect}</span><select id="s-d">${[['postgres', 'PostgreSQL'], ['sqlite', 'SQLite'], ['mysql', 'MySQL / MariaDB'], ['sqlserver', 'SQL Server']].map(([v, n]) => `<option value="${v}" ${v === q.dialect ? 'selected' : ''}>${n}</option>`).join('')}</select></label>
      <label class="field"><span>${L.table}</span><input id="s-t" value="${esc(q.table)}" style="width:180px" class="mono"></label>
      ${q.dialect === 'postgres' ? `<label class="check"><input type="checkbox" id="s-e" ${q.enforce ? 'checked' : ''}>${L.enforce}</label>` : ''}
      <span style="flex:1"></span><button class="btn" id="s-copy">${L.copy}</button><button class="btn primary" id="s-dl">${L.download} .sql</button></div>
    <div class="card"><h3>${L.asofQuery}</h3><pre class="code" style="margin-top:10px">${highlight(qq)}</pre></div>
    <pre class="code">${highlight(sql)}</pre>`;
  $('s-d').onchange = () => { q.dialect = $('s-d').value; renderSql(); };
  $('s-t').onchange = () => { q.table = $('s-t').value.trim() || 'asof_rules'; renderSql(); };
  if ($('s-e')) $('s-e').onchange = () => { q.enforce = $('s-e').checked; renderSql(); };
  $('s-copy').onclick = () => navigator.clipboard?.writeText(sql).then(() => toast(L.copied));
  $('s-dl').onclick = () => { const a = Object.assign(document.createElement('a'), { href: URL.createObjectURL(new Blob([sql], { type: 'text/plain' })), download: `${q.table}.${q.dialect}.sql` }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); };
}

// ---------------------------------------------------------------- controls
function stepDate(axis, dir) {
  let pts;
  if (axis === 'on') { const b = new Set(); for (const e of S.byKey.get(S.key)?.entries || []) { b.add(e.rule.valid_from); if (e.rule.valid_until) b.add(e.rule.valid_until); } pts = [...b].sort(); }
  else pts = [...S.events, todayStr].sort();
  const cur = S[axis];
  const next = dir > 0 ? pts.find((p) => p > cur) : [...pts].reverse().find((p) => p < cur);
  if (next) { S[axis] = next; renderAll(); }
}
document.querySelector('.asof').addEventListener('click', (e) => { const b = e.target.closest('[data-step]'); if (!b) return; const [a, d] = b.dataset.step.split(':'); stepDate(a, +d); });
$('on').addEventListener('change', () => { if ($('on').value) { S.on = $('on').value; renderAll(); } });
$('known').addEventListener('change', () => { if ($('known').value) { S.known = $('known').value; renderAll(); } });
$('today').addEventListener('click', () => { S.known = todayStr; renderAll(); });
$('theme').addEventListener('click', () => {
  const th = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  document.documentElement.dataset.theme = th; try { localStorage.setItem('asof-theme', th); } catch { /* ignore */ }
});
$('lang').addEventListener('click', () => { lang = lang === 'tr' ? 'en' : 'tr'; try { localStorage.setItem('asof-lang', lang); } catch { /* ignore */ } chrome(); renderAll(); });
$('dataset').addEventListener('change', () => { const id = $('dataset').value; if (DATASETS[id]) openDataset(id); });

async function fetchCsv(file) {
  const r = await fetch(`examples/${file}`); if (!r.ok) throw new Error(`examples/${file}: HTTP ${r.status}`);
  return new Uint8Array(await r.arrayBuffer());
}
async function openDataset(id, at = {}) {
  const d = DATASETS[id];
  try {
    const bytes = await fetchCsv(d.file);
    if (!load(bytes, d.file, id)) return;
    S.baseline = d.baseline ? await fetchCsv(d.baseline) : null; S.baselineName = d.baseline || '';
    S.key = at.k && S.byKey.has(at.k) ? at.k : d.key; S.on = at.on || d.on; S.known = at.kn || d.known;
    if (at.t && TABS.includes(at.t)) S.tab = at.t;
    chrome(); renderAll();
  } catch (e) { toast(String(e), true); }
}
async function openFile(file) {
  if (file.size > 2 * 1024 * 1024) { toast(t().tooBig, true); return; }
  const bytes = new Uint8Array(await file.arrayBuffer());
  if (!load(bytes, file.name, 'upload')) return;
  S.baseline = null; S.baselineName = '';
  const first = S.tl[0];
  S.key = first.key;
  const last = first.entries[first.entries.length - 1].rule;
  S.on = last.valid_from; S.known = todayStr;
  chrome(); renderAll();
  toast(t().loaded(file.name, S.tl.reduce((a, k) => a + k.entries.length, 0), S.tl.length));
}
$('file').addEventListener('change', (e) => { if (e.target.files[0]) openFile(e.target.files[0]); e.target.value = ''; });
let dragDepth = 0;
addEventListener('dragenter', (e) => { if ([...(e.dataTransfer?.types || [])].includes('Files')) { dragDepth++; $('drop').hidden = false; } });
addEventListener('dragleave', () => { if (--dragDepth <= 0) { dragDepth = 0; $('drop').hidden = true; } });
addEventListener('dragover', (e) => e.preventDefault());
addEventListener('drop', (e) => { e.preventDefault(); dragDepth = 0; $('drop').hidden = true; const f = e.dataTransfer.files[0]; if (f) openFile(f); });

addEventListener('keydown', (e) => {
  const typing = /input|select|textarea/i.test(document.activeElement?.tagName);
  if (e.key === '/' && !typing) { e.preventDefault(); $('q').focus(); return; }
  if (e.key === 'Escape' && document.activeElement === $('q')) { $('q').blur(); return; }
  if (typing || e.metaKey || e.ctrlKey || e.altKey) return;
  if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') { e.preventDefault(); stepDate(e.shiftKey ? 'known' : 'on', e.key === 'ArrowRight' ? 1 : -1); }
  else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault();
    const ids = [...document.querySelectorAll('#keys [data-key]')].map((b) => b.dataset.key), i = ids.indexOf(S.key);
    const n = ids[Math.max(0, Math.min(ids.length - 1, i + (e.key === 'ArrowDown' ? 1 : -1)))];
    if (n && n !== S.key) { S.key = n; renderAll(); document.querySelector(`#keys [data-key="${CSS.escape(n)}"]`)?.scrollIntoView({ block: 'nearest' }); }
  } else if (/^[1-6]$/.test(e.key)) { S.tab = TABS[+e.key - 1]; renderTabs(); renderTab(); writeHash(); }
});
let rt; addEventListener('resize', () => { clearTimeout(rt); rt = setTimeout(() => { if (S.tab === 'map' && S.wb) renderMap(); }, 120); });

// ---------------------------------------------------------------- start
try {
  await init();
  const h = readHash();
  chrome();
  await openDataset(DATASETS[h.d] ? h.d : 'bordro-history', h);
} catch (e) { toast(`${t().engineFail}: ${e}`, true); }
