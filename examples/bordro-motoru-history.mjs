// Rebuilds examples/bordro-motoru-history.csv from the public git history of
// Bordro Motoru's parameter file (onerkoray/onerkoray.github.io, bordro/parametreler.js):
//   git clone https://github.com/onerkoray/onerkoray.github.io
//   TZ=Europe/Istanbul node examples/bordro-motoru-history.mjs onerkoray.github.io d9b8bbfc > examples/bordro-motoru-history.csv
// d9b8bbfc (2026-12-06) is the last commit included in the checked-in table.
// valid_* comes from the year and month blocks of each version of the file;
// known_* is the Istanbul calendar day of the last commit of that day.
import { execFileSync } from 'node:child_process';
import vm from 'node:vm';
const repo = process.argv[2], ref = process.argv[3] || 'HEAD';
const git = (...a) => execFileSync('git', ['-C', repo, ...a], { encoding: 'utf8', maxBuffer: 1 << 26 });
const commits = git('log', ref, '--reverse', '--format=%H %ad', '--date=format-local:%Y-%m-%d', '--', 'bordro/parametreler.js')
  .trim().split('\n').map((l) => { const [sha, day] = l.split(' '); return { sha, day }; });
// last commit of each day
const days = new Map(); for (const c of commits) days.set(c.day, c.sha);

const money = (v) => v.toFixed(2), pct = (v) => (Math.round(v * 10000) / 100).toFixed(2);
function load(sha) {
  const code = git('show', `${sha}:bordro/parametreler.js`);
  const sandbox = { module: { exports: {} }, globalThis: {} }; sandbox.globalThis = sandbox;
  vm.runInNewContext(code, sandbox); return sandbox.module.exports;
}
const byMonth = (list, m, field) => { let v; for (const p of list || []) if (p.ay <= m && p[field] != null) v = p[field]; return v; };
function facts(P) {
  const out = [];
  for (const y of Object.keys(P).map(Number).sort()) {
    const b = P[y]; const series = {};
    const put = (key, unit, m, v) => { if (v == null || Number.isNaN(v)) return; ((series[key] ??= { unit, m: {} }).m[m] = v); };
    for (let m = 1; m <= 12; m++) {
      put('minimum-wage-gross', 'TRY/month', m, byMonth(b.donemler, m, 'asgariBrut') && money(byMonth(b.donemler, m, 'asgariBrut')));
      put('minimum-wage-net', 'TRY/month', m, byMonth(b.donemler, m, 'asgariNet') && money(byMonth(b.donemler, m, 'asgariNet')));
      put('sgk-contribution-ceiling', 'TRY/month', m, byMonth(b.donemler, m, 'sgkTavan') && money(byMonth(b.donemler, m, 'sgkTavan')));
      put('severance-ceiling', 'TRY/year-of-service', m, byMonth(b.kidemTavanlari, m, 'tutar') && money(byMonth(b.kidemTavanlari, m, 'tutar')));
      const rates = { ...(b.oranlar || {}) }; for (const c of b.oranDegisimleri || []) if (c.ay <= m) Object.assign(rates, c);
      if (rates.sgkIsveren != null) put('sgk-employer-share', '%', m, pct(rates.sgkIsveren));
      if (rates.sgkIsverenIndirim != null) put('sgk-employer-discount', 'percentage-points', m, pct(rates.sgkIsverenIndirim));
      if (rates.kisaVadeli != null) put('short-term-insurance-rate', '%', m, pct(rates.kisaVadeli));
      if (b.tavanKatsayisi != null) put('contribution-ceiling-multiple', 'x-minimum-wage', m, String(b.tavanKatsayisi));
      const bag = b.sirket?.bagkurOrani ?? b.sigortalilik?.bagkurOrani; if (bag != null) put('bagkur-rate', '%', m, pct(bag));
      (b.dilimler || []).slice(0, 4).forEach(([lim], i) => put(`income-tax-bracket-${i + 1}-limit`, 'TRY/year', m, money(lim)));
      (b.engellilik || []).forEach((v, i) => put(`disability-deduction-degree-${i + 1}`, 'TRY/month', m, money(v)));
    }
    for (const [key, { unit, m }] of Object.entries(series)) {
      let start = null, val = null;
      const flush = (end) => { if (val != null) out.push([key, iso(y, start), end, val, unit].join('\u0001')); };
      for (let mo = 1; mo <= 13; mo++) {
        const v = mo <= 12 ? m[mo] ?? null : null;
        if (v !== val) { flush(iso(y, mo)); start = mo; val = v; }
      }
    }
  }
  return new Set(out);
}
const iso = (y, m) => m === 13 ? `${y + 1}-01-01` : `${y}-${String(m).padStart(2, '0')}-01`;
const open = new Map(); const rows = [];
const src = (sha) => `https://github.com/onerkoray/onerkoray.github.io/blob/${sha}/bordro/parametreler.js`;
for (const [day, sha] of days) {
  const F = facts(load(sha));
  for (const [f, o] of open) if (!F.has(f)) { rows.push([f, o.day, day, o.sha]); open.delete(f); }
  for (const f of F) if (!open.has(f)) open.set(f, { day, sha });
}
for (const [f, o] of open) rows.push([f, o.day, '', o.sha]);
rows.sort((a, b) => { const [ka, va] = a[0].split('\u0001'), [kb, vb] = b[0].split('\u0001'); return ka.localeCompare(kb) || va.localeCompare(vb) || a[1].localeCompare(b[1]); });
console.log('key,valid_from,valid_until,known_from,known_until,value,unit,source');
for (const [f, kf, ku, sha] of rows) { const [key, vf, vu, value, unit] = f.split('\u0001'); console.log([key, vf, vu, kf, ku, value, unit, src(sha)].join(',')); }
console.error(`${days.size} days, ${commits.length} commits, ${rows.length} rows`);
