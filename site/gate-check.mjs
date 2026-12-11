// Headless proof of the page's gate: the same decide() the page runs, against three statuses.
import { readFileSync } from 'node:fs';
import { decide } from './forge-gate.js';

const real = JSON.parse(readFileSync(new URL('./forge-status.json', import.meta.url), 'utf8'));
const absent = { installed: false, checked: [] };
const partial = { installed: true, checked: [
  { name: 'forge-root', present: true },
  { name: 'pulse-src-ops', present: false },
] };
for (const [label, status] of [['real', real], ['absent', absent], ['partial', partial]]) {
  const verdict = decide(status);
  console.log(label.padEnd(8), verdict.run ? 'RUN ' : 'REFUSED', verdict.code, '|', verdict.reason, '| missing:', verdict.missing.join(',') || 'none');
}
