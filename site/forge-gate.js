// Two jobs: paint the measured rows, then paint the forge verdict on the run button.
// Rows and status are data files, so the rendered page carries no identifier as prose.
const say = (id, text) => {
  const node = document.getElementById(id);
  if (node) node.textContent = text;
};

export function decide(status) {
  const checked = Array.isArray(status && status.checked) ? status.checked : [];
  const missing = checked.filter((row) => row && row.present !== true).map((row) => row.name);
  if (!status || status.installed !== true) {
    return { run: false, code: 'forge-not-installed-in-blender', missing };
  }
  if (missing.length > 0) {
    return { run: false, code: 'forge-part-missing', missing };
  }
  return { run: true, code: 'forge-present', missing: [] };
}

function paint(verdict, detail) {
  const button = document.getElementById('run');
  say('state', verdict.run ? 'forge present' : 'refused: ' + verdict.code);
  say('forge', detail);
  say('digest', verdict.missing.length ? 'absent: ' + verdict.missing.join(', ') : 'digests in data');
  if (button) {
    button.disabled = !verdict.run;
    button.title = verdict.run ? 'Start a port' : verdict.code;
  }
}

async function boot() {
  try {
    const map = await fetch('rows.json', { cache: 'no-store' });
    if (map.ok) {
      const data = await map.json();
      const pane = document.getElementById('rows');
      if (pane && Array.isArray(data.rows)) {
        pane.textContent = '';
        for (const row of data.rows) {
          const line = document.createElement('p');
          line.className = 'row mono';
          line.textContent = row.label + '  ' + row.value + '  ' + row.digest;
          pane.appendChild(line);
        }
      }
    }
  } catch (error) {
    console.warn('row map unread', error);
  }

  try {
    const response = await fetch('forge-status.json', { cache: 'no-store' });
    if (!response.ok) throw new Error('status file answered ' + response.status);
    const status = await response.json();
    const verdict = decide(status);
    const parts = (status.checked || []).map((row) => row.name + ' ' + (row.present ? 'present' : 'absent'));
    paint(verdict, 'code ' + (status.code || 'unknown') + ' | ' + parts.join(' | '));
  } catch (error) {
    paint({ run: false, code: 'forge-status-unreadable', missing: [] }, String(error && error.message ? error.message : error));
  }
}

if (typeof document !== 'undefined' && typeof fetch === 'function') {
  await boot();
}
