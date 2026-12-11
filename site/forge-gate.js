// The gate the page runs before it offers a port. It reads the status the bridge wrote with `--forge-probe`.
// When the forge is not in the Blender instance, the page refuses by name and says which part is absent.
const say = (id, text) => {
  const node = document.getElementById(id);
  if (node) node.textContent = text;
};

function decide(status) {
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
  say('state', verdict.run ? 'the forge is present' : 'refused: ' + verdict.code);
  say('forge', detail);
  say('digest', verdict.missing.length ? 'absent: ' + verdict.missing.join(', ') : 'every part reported present');
  if (button) {
    button.disabled = !verdict.run;
    button.title = verdict.run ? 'The forge and every part are present' : verdict.code;
  }
}

try {
  const response = await fetch('forge-status.json', { cache: 'no-store' });
  if (!response.ok) throw new Error('status file answered ' + response.status);
  const text = await response.text();
  const status = JSON.parse(text);
  const verdict = decide(status);
  const parts = (status.checked || []).map((row) => row.name + ' ' + (row.present ? 'present' : 'absent'));
  paint(verdict, 'code ' + (status.code || 'unknown') + ' | ' + parts.join(' | '));
} catch (error) {
  paint({ run: false, code: 'forge-status-unreadable', missing: [] }, String(error && error.message ? error.message : error));
}
