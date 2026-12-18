// OpenPencil eval script and Node mock regression checker. Standard Checkbox at rest:
// gpui choice.rs uses a 40px target / 18px role-shaped box for tonal designs, and
// selection-box / scaled_shape for other designs. Mixed uses the on paint and a minus.
// This checks default-mode geometry and the exported Material Standard colours only.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Controls`);
  const states = page?.children.find(n => n.name === 'Checkbox' && n.type === 'COMPONENT_SET')?.children || [];
  const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.02;
  const bound = (node, field, name) => {
    const ref = variable(name);
    return Boolean(ref) && node?.[field]?.[0]?.boundVariables?.color?.id === ref.id;
  };
  const hasInk = node => {
    const ref = variable('color/on-primary');
    if (!node || !ref) return false;
    return ['fills', 'strokes'].some(field => node[field]?.some(p => p.boundVariables?.color?.id === ref.id)) ||
      (node.children || []).some(hasInk);
  };
  const tonal = value('look/tonal') === true;
  const n = tonal ? 18 : value('size/selection-box');
  const targetSize = tonal ? 40 : n;
  const shapeOf = () => {
    if (tonal) {
      const parts = ['tl', 'tr', 'br', 'bl'].map(q => String(value(`shape/checkbox-corner-${q}`)).split(':'));
      const cuts = parts.map(([kind, size]) => kind === 'cut' ? Math.min(Number(size), n / 3) : 0);
      if (cuts.some(cut => cut > 0)) return { cuts, radius: 0 };
      const round = Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, size]) => Number(size)));
      return { cuts: [0, 0, 0, 0], radius: Math.min(round, n / 2) };
    }
    const chamfer = value('shape/chamfer');
    const bits = String(value('shape/chamfered-corners'));
    if (chamfer > 0 && bits.includes('1')) {
      const cut = Math.min(chamfer, n / 3);
      return { cuts: [0, 1, 2, 3].map(i => bits[i] === '1' ? cut : 0), radius: 0 };
    }
    return { cuts: [0, 0, 0, 0], radius: Math.min(value('shape/radius'), n / 4) };
  };
  const ok = (state, name) => {
    const selected = name !== 'off';
    const target = state?.children.find(c => c.type === 'FRAME' && c.name === 'Checkbox target');
    const box = target?.children.find(c => c.type === 'FRAME' && c.name === 'Checkbox box');
    if (!target || !box || !near(target.width, targetSize) || !near(target.height, targetSize) ||
        !near(box.width, n) || !near(box.height, n) || !near(box.x, (targetSize - n) / 2) ||
        !near(box.y, (targetSize - n) / 2)) return false;
    const want = shapeOf();
    let shape = box;
    if (want.cuts.some(cut => cut > 0)) {
      shape = box.children.find(c => c.type === 'VECTOR');
      const [tl, tr, br, bl] = want.cuts;
      const coords = [tl, 0, n-tr, 0, n, tr, n, n-br, n-br, n, bl, n, 0, n-bl, 0, tl];
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || !near(box.cornerRadius, 0) || box.fills.length || !near(shape.width, n) ||
          !near(shape.height, n) || got.length !== coords.length || !coords.every((x, i) => near(got[i], x))) return false;
    } else if (box.children.some(c => c.type === 'VECTOR') || !near(box.cornerRadius, want.radius)) return false;
    const outline = !(tonal && selected);
    if (outline ? !(near(shape.strokeWeight, tonal ? 2 : value('shape/border-width')) && shape.strokeAlign === 'INSIDE' && shape.strokes.length === 1) : shape.strokes.length !== 0) return false;
    if (tonal && (!bound(shape, 'fills', selected ? 'color/primary' : 'color/surface') ||
        !near(shape.fills?.[0]?.opacity ?? 1, selected ? 1 : 0) ||
        (!selected && !bound(shape, 'strokes', 'color/on-surface-variant')))) return false;
    const marks = target.children.filter(c => c.name === 'Check' || c.name === 'Minus');
    if (!selected) return marks.length === 0;
    const size = n * (tonal ? 0.78 : 0.72);
    const mark = marks[0];
    const expected = name === 'mixed' ? 'Minus' : 'Check';
    return marks.length === 1 && mark.name === expected && near(mark.width, size) && near(mark.height, size) &&
      near(mark.x, (targetSize - size) / 2) && near(mark.y, (targetSize - size) / 2) &&
      mark.children?.some(c => c.name === `${expected} glyph`) && (!tonal || hasInk(mark));
  };
  if (states.length !== 3 || !['off', 'on', 'mixed'].every(name => {
    const found = states.filter(s => s.name === `State=${name}`);
    return found.length === 1 && ok(found[0], name);
  })) errors.push(`${system}: Checkbox default geometry, states or Material paint differ from gpui`);
}
return errors;
