// Caller-sized stopped Skeleton previews. No shimmer, motion, or visual comparison is checked.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.05;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const group = page?.children.find(n => n.name === 'Skeleton examples' && n.type === 'FRAME');
  const cut = val('shape/chamfer'), bits = String(val('shape/chamfered-corners')), radius = val('shape/radius');
  const paint = variable('color/surface-raised');
  let valid = !!group && group.layoutMode === 'VERTICAL' && near(group.itemSpacing, 8) && group.children?.length === 3;
  for (const [i, [w, h, y]] of [[200,14,0], [140,14,22], [200,64,44]].entries()) {
    const n = group?.children?.[i];
    if (!n || n.name !== `Skeleton example ${i + 1}` || n.type !== 'FRAME' || !near(n.width,w) || !near(n.height,h) || !near(n.x,0) || !near(n.y,y)) { valid = false; continue; }
    const cuts = [0,1,2,3].map(j => bits[j] === '1' ? Math.min(cut,Math.min(w,h)/3) : 0);
    let target = n;
    if (cuts.some(x => x > 0)) {
      target = n.children?.find(x => x.type === 'VECTOR');
      const [tl,tr,br,bl] = cuts;
      const expected = [tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const coords = (target?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi)?.map(Number) || [];
      if (!target || !near(target.x,0) || !near(target.y,0) || !near(target.width,w) || !near(target.height,h) || n.fills?.length !== 0 || coords.length !== expected.length || !expected.every((x,j) => near(x,coords[j]))) valid = false;
    } else if (!near(n.cornerRadius, Math.min(radius,h/4)) || n.children?.length !== 0) valid = false;
    if (!paint || target?.fills?.length !== 1 || target.fills[0]?.boundVariables?.color?.id !== paint.id || !near(target.fills[0].opacity ?? 1, val('color/surface-raised')?.a ?? 1) || target.strokes?.length !== 0) valid = false;
  }
  if (!valid) errors.push(`${system}: Skeleton examples geometry or paints differ`);
}
return errors;
