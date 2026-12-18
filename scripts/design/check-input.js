// Unlabelled, single-line TextInput: geometry and the exported rest input recipe.
// Focused border and placeholder ink are not exported, so their bindings are not checked.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Controls`);
  const states = page?.children.find(n => n.name === 'Input' && n.type === 'COMPONENT_SET')?.children || [];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const bound = (node, field, name) => Boolean(variable(name)) && node?.[field]?.[0]?.boundVariables?.color?.id === variable(name).id;
  const ok = (c, on) => {
    const w = 200, h = value('shape/control-height');
    const parts = ['tl', 'tr', 'br', 'bl'].map(q => String(value(`shape/input-corner-${q}`)).split(':'));
    if (parts.some(([kind]) => !['cut', 'round', 'square'].includes(kind))) return false;
    const cuts = parts.map(([kind, size]) => kind === 'cut' ? Math.min(Number(size), Math.min(w, h) / 3) : 0);
    const cut = cuts.some(x => x > 0);
    let shape = c;
    if (cut) {
      shape = c?.children.find(n => n.type === 'VECTOR');
      const [tl, tr, br, bl] = cuts;
      const coords = [tl, 0, w-tr, 0, w, tr, w, h-br, w-br, h, bl, h, 0, h-bl, 0, tl];
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || c.fills.length || !near(shape.width, w) || !near(shape.height, h) || got.length !== coords.length || !coords.every((x, i) => near(got[i], x))) return false;
    } else {
      const r = Math.min(h / 2, Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, size]) => Number(size))));
      if (c?.children.some(n => n.type === 'VECTOR') || !near(c?.cornerRadius, r)) return false;
    }
    const labels = c?.children.filter(n => n.type === 'TEXT') || [];
    const label = labels[0];
    const size = value('font/size/md');
    return near(c?.width, w) && near(c?.height, h) && bound(shape, 'fills', 'kit/select-bg') &&
      (on || bound(shape, 'strokes', 'kit/select-border')) && shape.strokes?.length === 1 &&
      near(shape.strokeWeight, value('shape/border-width')) && shape.strokeAlign === 'INSIDE' &&
      labels.length === 1 && label.characters === (on ? 'Typing' : 'Placeholder') &&
      near(label.fontSize, size) && label.lineHeight?.unit === 'PIXELS' &&
      near(label.lineHeight?.value, Math.round(size * 1.45)) &&
      near(label.x, value('space/sm') + (cut ? 0 : value('shape/border-width'))) &&
      near(label.y, (h - label.height) / 2) && (!on || bound(label, 'fills', 'kit/select-fg'));
  };
  if (states.length !== 2 || !['off', 'on'].every(name => {
    const found = states.filter(s => s.name === `State=${name}`);
    return found.length === 1 && ok(found[0], name === 'on');
  })) errors.push(`${system}: Input geometry, states or exported input paint differ from gpui`);
}
return errors;
