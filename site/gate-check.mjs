// Headless proof of the page's gate: the same decide() the page runs, against three statuses.
import { readFileSync } from 'node:fs';
import { decide } from './forge-gate.js';

const real = JSON.parse(readFileSync(new URL('./forge-status.json', import.meta.url), 'utf8'));
const absent = { installed: false, checked: [] };
const partial = { installed: true, checked: [
  { name: 'forge-root', present: true },
  { name: 'pulse-src-ops', present: false },
] };
let failed = false;
for (const [label, status, expectRun] of [
  ['real', real, real.installed === true],
  ['absent', absent, false],
  ['partial', partial, false],
]) {
  const verdict = decide(status);
  const ok = verdict.run === expectRun && verdict.missing.length === (label === 'partial' ? 1 : 0);
  if (!ok) failed = true;
  console.log(label.padEnd(8), verdict.run ? 'RUN ' : 'REFUSED', verdict.code,
    '| missing:', verdict.missing.join(',') || 'none', '|', ok ? 'OK' : 'MISMATCH');
}
if (failed) process.exit(1);
