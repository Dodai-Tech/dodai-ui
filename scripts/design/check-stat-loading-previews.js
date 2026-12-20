// CountUp settled value and the uncontained LoadingIndicator at phase zero; not animation checks.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.1;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paints, n) => Boolean(variable(n)) && paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = n => page?.children.find(x => x.name === n && x.type === 'FRAME');
  const count = get('Stat (CountUp)'), value = count?.children?.find(x => x.name === 'CountUp value');
  if (!count || count.children.length !== 1 || value?.type !== 'TEXT' || value.characters !== '12.5k' ||
      !near(value.fontSize, val('font/size/lg')) || !bound(value.fills, 'color/text')) errors.push(`${system}: CountUp settled value differs`);
  const root = get('LoadingIndicator'), side = val('size/touch-target');
  const shape = root?.children?.find(n => n.name === 'Loading phase 0' && n.type === 'VECTOR');
  const rad = 19 / 1.1, extent = rad * 1.08;
  const coords = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi)?.map(Number) || [];
  // OpenPencil can serialize the closing edge as an explicit return to the start before Z.
  const sampleCountOK = coords.length === 144 || (coords.length === 146 &&
    near(coords[144], coords[0]) && near(coords[145], coords[1]));
  const pointsOK = /[zZ]\s*$/.test(shape?.vectorPaths?.[0]?.data || '') && sampleCountOK && Array.from({ length: 72 }, (_, i) => {
    const a = i * Math.PI / 36, r = rad * (1 + 0.08 * Math.cos(12 * a));
    return near(coords[2 * i], extent + r * Math.cos(a)) && near(coords[2 * i + 1], extent + r * Math.sin(a));
  }).every(Boolean);
  if (!root || !near(root.width, side) || !near(root.height, side) || root.children.length !== 1 ||
      root.fills?.length !== 0 || !shape || !near(shape.width, 2 * extent) || !near(shape.height, 2 * extent) ||
      !near(shape.x, (side - shape.width) / 2) || !near(shape.y, (side - shape.height) / 2) ||
      !bound(shape.fills, 'color/primary') || shape.strokes?.length !== 0 || !pointsOK) errors.push(`${system}: LoadingIndicator stopped phase differs`);
}
return errors;
