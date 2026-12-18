// OpenPencil eval and Node mock checker: at-rest Radio Standard, off/on. gpui choice.rs
// uses a 20px ring in a 40px target for tonal designs, selection-box otherwise; both
// ring and dot use round_shape. Only Material Standard paints are exported and checked.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Controls`);
  const states = page?.children.find(n => n.name === 'Radio' && n.type === 'COMPONENT_SET')?.children || [];
  const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.02;
  const bound = (node, field, name) => Boolean(variable(name)) && node?.[field]?.[0]?.boundVariables?.color?.id === variable(name).id;
  const tonal = value('look/tonal') === true;
  const n = tonal ? 20 : value('size/selection-box');
  const targetSize = tonal ? 40 : n;
  const d = tonal ? n / 2 : Math.round(n * 0.4);
  const painted = (frame, side, outline, fillName, strokeName) => {
    if (!frame || !near(frame.width, side) || !near(frame.height, side)) return false;
    const chamfer = value('shape/chamfer');
    const bits = String(value('shape/chamfered-corners'));
    const cut = chamfer > 0 && bits.includes('1') ? Math.min(chamfer, side / 3) : 0;
    const cuts = [0, 1, 2, 3].map(i => bits[i] === '1' ? cut : 0);
    let shape = frame;
    if (cut > 0) {
      shape = frame.children.find(c => c.type === 'VECTOR');
      const [tl, tr, br, bl] = cuts;
      const coords = [tl, 0, side-tr, 0, side, tr, side, side-br, side-br, side, bl, side, 0, side-bl, 0, tl];
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || !near(frame.cornerRadius, 0) || frame.fills.length || !near(shape.width, side) ||
          !near(shape.height, side) || got.length !== coords.length || !coords.every((x, i) => near(got[i], x))) return false;
    } else if (frame.children.some(c => c.type === 'VECTOR') || !near(frame.cornerRadius, value('shape/radius') > 0 ? side / 2 : 0)) return false;
    if (outline ? !(shape.strokes.length === 1 && near(shape.strokeWeight, outline) && shape.strokeAlign === 'INSIDE') : shape.strokes.length !== 0) return false;
    if (tonal && (!bound(shape, 'fills', fillName) || (strokeName && !bound(shape, 'strokes', strokeName)))) return false;
    if (tonal && !near(shape.fills?.[0]?.opacity ?? 1, outline ? 0 : 1)) return false;
    return true;
  };
  const ok = (state, on) => {
    const target = state?.children.find(c => c.type === 'FRAME' && c.name === 'Radio target');
    const ring = target?.children.find(c => c.type === 'FRAME' && c.name === 'Ring');
    const dots = target?.children.filter(c => c.type === 'FRAME' && c.name === 'Dot') || [];
    if (!target || !near(target.width, targetSize) || !near(target.height, targetSize) || !ring ||
        !near(ring.x, (targetSize - n) / 2) || !near(ring.y, (targetSize - n) / 2) ||
        !painted(ring, n, tonal ? 2 : value('shape/border-width'), 'color/on-surface', on ? 'color/primary' : 'color/on-surface-variant')) return false;
    if (!on) return dots.length === 0;
    const dot = dots[0];
    return dots.length === 1 && near(dot.x, (targetSize - d) / 2) && near(dot.y, (targetSize - d) / 2) &&
      painted(dot, d, 0, 'color/primary', null);
  };
  if (states.length !== 2 || !['off', 'on'].every(name => {
    const found = states.filter(s => s.name === `State=${name}`);
    return found.length === 1 && ok(found[0], name === 'on');
  })) errors.push(`${system}: Radio default geometry, states or Material paint differ from gpui`);
}
return errors;
