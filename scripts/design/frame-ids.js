// With no explicit targets preserve the original direct Components-page lookup.
// A target is an alias mapped to exact path segments, starting with the page name.
// Keep the raw JSON until here so duplicate object keys cannot be silently collapsed.
const rawTargets = /*TARGETS*/null;
let targets;
try { targets = rawTargets === null ? null : JSON.parse(rawTargets); }
catch { return { targets: {}, errors: ['targets must be valid JSON'] }; }
const supported = ['FRAME', 'COMPONENT', 'RECTANGLE'];
const info = (c) => ({ id: c.id, w: Math.round(c.width), h: Math.round(c.height) });
if (rawTargets === null) {
  const p = figma.root.children.find((p) => p.name === 'PAGE');
  const o = {};
  // Some single-shape components (e.g. Divider) are rectangles; exclude caption text.
  for (const c of p.children) if (supported.includes(c.type)) o[c.name] = info(c);
  return o;
}
const result = Object.create(null), errors = [], outputNames = new Set(), outputIds = new Set();
const systemPagePrefix = 'PAGE'.split(' / ')[0] + ' / ';
if (targets === null || typeof targets !== 'object' || Array.isArray(targets) || Object.keys(targets).length === 0) {
  return { targets: result, errors: ['targets must be a non-empty object of alias to path segments'] };
}
// JSON.parse keeps only the last duplicate key. Inspect top-level key strings in the
// valid JSON before resolving paths; colons identify keys even with escaped characters.
const keys = new Set();
let depth = 0;
for (let i = 0; i < rawTargets.length; i++) {
  const ch = rawTargets[i];
  if (ch === '"') {
    const start = i++;
    for (; i < rawTargets.length; i++) {
      if (rawTargets[i] === '\\') { i++; continue; }
      if (rawTargets[i] === '"') break;
    }
    if (depth === 1 && /^\s*:/.test(rawTargets.slice(i + 1))) {
      const key = JSON.parse(rawTargets.slice(start, i + 1));
      if (keys.has(key)) errors.push(`duplicate target alias ${JSON.stringify(key)}`);
      keys.add(key);
    }
  } else if (ch === '{' || ch === '[') depth++;
  else if (ch === '}' || ch === ']') depth--;
}
for (const [alias, path] of Object.entries(targets)) {
  if (!/^[A-Za-z0-9][A-Za-z0-9 _/-]*$/.test(alias) || !Array.isArray(path) || path.length < 2 || path.some(s => typeof s !== 'string' || !s.trim()) || !path[0].startsWith(systemPagePrefix)) {
    errors.push(`invalid target ${JSON.stringify(alias)}: expected an alias and a path with page and node names`);
    continue;
  }
  const outputName = alias.replace(/[/ ]/g, '_');
  if (outputNames.has(outputName)) { errors.push(`${alias}: export filename collides with another alias`); continue; }
  outputNames.add(outputName);
  let parent = figma.root;
  for (let i = 0; i < path.length; i++) {
    const last = i === path.length - 1;
    const matches = (parent.children || []).filter(c => c.name === path[i] && (last ? supported.includes(c.type) : Array.isArray(c.children)));
    if (matches.length !== 1) {
      errors.push(`${alias}: ${JSON.stringify(path.slice(0, i + 1))} matched ${matches.length} nodes (expected one)`);
      parent = null;
      break;
    }
    parent = matches[0];
  }
  if (!parent) continue;
  if (typeof parent.id !== 'string' || !parent.id || !Number.isFinite(parent.width) || parent.width <= 0 || !Number.isFinite(parent.height) || Math.round(parent.width) < 1 || Math.round(parent.height) < 1) {
    errors.push(`${alias}: target has invalid id or dimensions`);
    continue;
  }
  if (outputIds.has(parent.id)) { errors.push(`${alias}: target duplicates another resolved node`); continue; }
  outputIds.add(parent.id);
  result[alias] = info(parent);
}
return { targets: result, errors };
