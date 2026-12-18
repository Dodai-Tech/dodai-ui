// Closed, unselected Select trigger: exported rest input paint and palette text roles.
// Popup, interactions, custom surfaces and actual text metrics are outside this check.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const bound = (node, field, name) => Boolean(variable(name)) && node?.[field]?.length === 1 && node[field][0]?.boundVariables?.color?.id === variable(name).id;
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const field = figma.root.children.find(p => p.name === `${system} / Components`)?.children.find(n => n.name === 'Select' && n.type === 'FRAME');
  const ok = () => {
    if (!field) return false;
    const w = 200, h = value('shape/control-height'), pad = value('space/sm'), bw = value('shape/border-width');
    const parts = ['tl', 'tr', 'br', 'bl'].map(q => String(value(`shape/input-corner-${q}`)).split(':'));
    if (parts.some(([kind]) => !['cut', 'round', 'square'].includes(kind))) return false;
    const cuts = parts.map(([kind, size]) => kind === 'cut' ? Math.min(Number(size), Math.min(w, h) / 3) : 0);
    const cut = cuts.some(x => x > 0), inset = cut ? 0 : bw;
    let shape = field;
    if (cut) {
      shape = field.children.find(n => n.type === 'VECTOR');
      const [tl, tr, br, bl] = cuts;
      const expected = [tl, 0, w-tr, 0, w, tr, w, h-br, w-br, h, bl, h, 0, h-bl, 0, tl];
      const actual = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || field.fills.length || !near(shape.width, w) || !near(shape.height, h) || actual.length !== expected.length || !expected.every((x, i) => near(actual[i], x))) return false;
    } else {
      const radius = Math.min(h / 2, Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, size]) => Number(size))));
      if (field.children.some(n => n.type === 'VECTOR') || !near(field.cornerRadius, radius)) return false;
    }
    const label = field.children.find(n => n.name === 'Placeholder' && n.type === 'TEXT');
    const icon = field.children.find(n => n.name === 'Chevron');
    const paints = [];
    const visit = n => { for (const key of ['fills', 'strokes']) for (const p of (Array.isArray(n?.[key]) ? n[key] : [])) paints.push(p); for (const child of (n?.children || [])) visit(child); };
    visit(icon);
    return near(field.width, w) && near(field.height, h) && bound(shape, 'fills', 'kit/select-bg') && bound(shape, 'strokes', 'kit/select-border') &&
      near(shape.strokeWeight, bw) && shape.strokeAlign === 'INSIDE' &&
      label?.characters === 'Choose…' && label.layoutPositioning === 'ABSOLUTE' && bound(label, 'fills', 'color/text-disabled') &&
      near(label.fontSize, value('font/size/md')) && label.lineHeight?.unit === 'PERCENT' && near(label.lineHeight.value, (1 + Math.sqrt(5)) * 50) &&
      near(label.x, pad + inset) && near(label.y, (h - label.height) / 2) &&
      icon?.layoutPositioning === 'ABSOLUTE' && near(icon.width, value('size/icon-sm')) && near(icon.height, value('size/icon-sm')) &&
      near(icon.x, w - pad - inset - icon.width) && near(icon.y, (h - icon.height) / 2) && label.x + label.width + pad <= icon.x + 0.02 &&
      paints.length > 0 && Boolean(variable('color/text-muted')) && paints.every(p => p?.boundVariables?.color?.id === variable('color/text-muted').id);
  };
  if (!ok()) errors.push(`${system}: Select trigger geometry or exported paint differs from gpui`);
}
return errors;
