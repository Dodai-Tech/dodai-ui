// Default TagField with two idle non-removable chips and no caller-supplied trailing input.
// Source: extras.rs:859-921 and data.rs:387-550. Border-layout insets and chip paths are not checked.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.1;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (node, field, name) => !!variable(name) && node?.[field]?.[0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const root = page?.children.find(n => n.name === 'TagField' && n.type === 'FRAME');
  const tonal = val('look/tonal') === true, sm = val('space/sm'), md = val('space/md'), xs = val('space/xs');
  const ch = tonal ? 32 : val('shape/control-height') * 0.7;
  // Cut-shaped nodes carry their paint on a vector behind their contents.
  const surface = n => n?.children?.find(c => c.type === 'VECTOR') || n;
  const paint = (n, bg, border) => {
    const s = surface(n), edge = variable(border);
    if (!bound(s, 'fills', bg) || !edge) return false;
    return Object.values(edge.valuesByMode || {}).some(v => v.a > 0)
      ? bound(s, 'strokes', border) && near(s.strokeWeight, val('shape/border-width')) && s.strokeAlign === 'INSIDE'
      : s.strokes?.length === 0;
  };
  const chips = root?.children?.filter(n => n.name === 'Tag chip') || [];
  const labels = ['alpha', 'beta'];
  const rootOk = root && near(root.width, 260) && near(root.height, Math.max(val('shape/control-height'), ch + 2 * sm)) &&
    root.layoutMode === 'HORIZONTAL' && near(root.itemSpacing, xs) &&
    [root.paddingLeft, root.paddingRight, root.paddingTop, root.paddingBottom].every(x => near(x, sm)) &&
    paint(root, 'kit/select-bg', 'kit/select-border');
  const chipsOk = chips.length === 2 && chips.every((chip, i) => {
    const label = chip.children?.find(n => n.name === 'Tag label');
    return near(chip.height, ch) && near(chip.paddingLeft, md) && near(chip.paddingRight, md) && near(chip.itemSpacing, sm) &&
      label?.characters === labels[i] && near(label.fontSize, tonal ? 14 : val('font/size/sm')) &&
      label.textCase === (val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') &&
      bound(label, 'fills', 'kit/chip-off-fg') && paint(chip, 'kit/chip-off-bg', 'kit/chip-off-border');
  }) && near(chips[1].x - chips[0].x - chips[0].width, xs);
  if (!rootOk || !chipsOk) errors.push(`${system}: TagField idle chips or container differ`);
}
return errors;
