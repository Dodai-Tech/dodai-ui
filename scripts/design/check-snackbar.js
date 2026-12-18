// Snackbar::build: content-sized message and optional action, role shape and exported surface recipe.
// The unexported action ink and text metrics are intentionally not asserted.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const opaqueInAnyMode = name => Object.values(variable(name)?.valuesByMode || {}).some(v => v.a > 0);
  const bound = (node, field, name) => Boolean(variable(name)) && node?.[field]?.[0]?.boundVariables?.color?.id === variable(name).id;
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const snack = figma.root.children.find(p => p.name === `${system} / Feedback`)?.children.find(n => n.name === 'Snackbar' && n.type === 'COMPONENT');
  const ok = () => {
    if (!snack || snack.layoutMode !== 'HORIZONTAL' || snack.layoutSizingHorizontal !== 'HUG' || snack.layoutSizingVertical !== 'HUG' || snack.counterAxisAlignItems !== 'CENTER' || snack.primaryAxisAlignItems !== 'MIN') return false;
    const w = snack.width, h = snack.height, lg = value('space/lg'), sm = value('space/sm'), size = value('font/size/md');
    const parts = ['tl', 'tr', 'br', 'bl'].map(q => String(value(`shape/snackbar-corner-${q}`)).split(':'));
    if (parts.some(([kind]) => !['cut', 'round', 'square'].includes(kind))) return false;
    const cuts = parts.map(([kind, n]) => kind === 'cut' ? Math.min(Number(n), Math.min(w, h) / 3) : 0);
    const cut = cuts.some(x => x > 0);
    const stroke = opaqueInAnyMode('kit/snackbar-border') && opaqueInAnyMode('button/secondary-idle-border');
    const inset = stroke && !cut ? value('shape/border-width') : 0;
    let shape = snack;
    if (cut) {
      shape = snack.children.find(n => n.type === 'VECTOR');
      const [tl, tr, br, bl] = cuts;
      const expected = [tl, 0, w-tr, 0, w, tr, w, h-br, w-br, h, bl, h, 0, h-bl, 0, tl];
      const actual = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || snack.fills.length || !near(shape.width, w) || !near(shape.height, h) || actual.length !== expected.length || !expected.every((x, i) => near(actual[i], x))) return false;
    } else {
      const radius = Math.min(h / 2, Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, n]) => Number(n))));
      if (snack.children.some(n => n.type === 'VECTOR') || !near(snack.cornerRadius, radius)) return false;
    }
    if (!bound(shape, 'fills', 'kit/snackbar-bg') || (stroke ? !(shape.strokes?.length === 1 && bound(shape, 'strokes', 'kit/snackbar-border') && near(shape.strokeWeight, value('shape/border-width')) && shape.strokeAlign === 'INSIDE') : shape.strokes?.length !== 0)) return false;
    const label = snack.children.find(n => n.type === 'TEXT');
    const action = snack.children.find(n => n.name === 'Action' && n.type === 'FRAME');
    const actionText = action?.children?.find(n => n.type === 'TEXT');
    const textOK = n => near(n?.fontSize, size) && n?.lineHeight?.unit === 'PERCENT' && near(n.lineHeight.value, (1 + Math.sqrt(5)) * 50);
    return near(snack.paddingLeft, lg + inset) && near(snack.paddingRight, lg + inset) && near(snack.paddingTop, sm + inset) && near(snack.paddingBottom, sm + inset) && near(snack.itemSpacing, lg) &&
      label?.characters === 'Message sent' && textOK(label) && bound(label, 'fills', 'kit/snackbar-fg') &&
      action?.layoutMode === 'HORIZONTAL' && action.layoutSizingHorizontal === 'HUG' && action.layoutSizingVertical === 'HUG' && action.fills.length === 0 && near(action.paddingLeft, sm) && near(action.paddingRight, sm) && actionText?.characters === 'UNDO' && textOK(actionText) &&
      near(label.x, lg + inset) && near(action.x, label.x + label.width + lg) && near(actionText.x, sm) &&
      near(w, 2 * (lg + inset) + label.width + lg + action.width) && near(h, 2 * (sm + inset) + Math.max(label.height, action.height)) && near(action.width, actionText.width + 2 * sm);
  };
  if (!ok()) errors.push(`${system}: Snackbar geometry or exported surface paint differs from gpui`);
}
return errors;
