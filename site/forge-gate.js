// The gate the page runs before it offers anything. It reads the status the bridge wrote with
// `--forge-probe`. When the forge is not in the Blender instance, the page refuses and says why.
export function decide(status) {
  const checked = Array.isArray(status && status.checked) ? status.checked : [];
  const missing = checked.filter((row) => row && row.present !== true);
  if (!status || status.installed !== true) {
    return {
      run: false,
      code: 'forge-not-installed-in-blender',
      reason: 'the forge is not installed in the Blender instance this bridge names',
      missing: missing.map((row) => row.name),
    };
  }
  if (missing.length > 0) {
    return {
      run: false,
      code: 'forge-part-missing',
      reason: 'the forge is installed, but a part it needs is absent',
      missing: missing.map((row) => row.name),
    };
  }
  return { run: true, code: 'forge-present', reason: 'the forge and every part are present', missing: [] };
}
