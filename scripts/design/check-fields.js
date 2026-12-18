// Closed entered Combobox, unfocused partial OTP, empty Date/Time and default SearchBar.
// Placeholder ink and glyph fidelity are not exported contracts; see docs/DESIGN.md.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const bound = (n, key, name) => !!variable(name) && n?.[key]?.length === 1 && n[key][0]?.boundVariables?.color?.id === variable(name).id;
  const ctrl = value('shape/control-height'), bw = value('shape/border-width');
  const sm = value('space/sm'), md = value('space/md'), size = value('font/size/md');
  const parts = ['tl', 'tr', 'br', 'bl'].map(q => String(value(`shape/input-corner-${q}`)).split(':'));
  const validParts = parts.every(([kind, n]) => ['square', 'round', 'cut'].includes(kind) && (kind === 'square' || Number.isFinite(Number(n))));
  const role = (w, h) => {
    const cuts = parts.map(([kind, n]) => kind === 'cut' ? Math.min(Number(n), Math.min(w, h) / 3) : 0);
    return {cuts, radius: Math.min(h / 2, Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, n]) => Number(n))))};
  };
  const flat = (w, h) => {
    const bits = String(value('shape/chamfered-corners')), amount = value('shape/chamfer');
    const cuts = [0, 1, 2, 3].map(i => bits[i] === '1' ? Math.min(amount, Math.min(w, h) / 3) : 0);
    return {cuts, radius: value('shape/radius')};
  };
  const shapeOk = (node, w, h, spec, bg, edge) => {
    if (!node || !near(node.width, w) || !near(node.height, h)) return false;
    const cut = spec.cuts.some(x => x > 0);
    let target = node;
    if (cut) {
      target = node.children?.find(n => n.type === 'VECTOR');
      const [tl, tr, br, bl] = spec.cuts;
      const expected = [tl, 0, w-tr, 0, w, tr, w, h-br, w-br, h, bl, h, 0, h-bl, 0, tl];
      const actual = (target?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!target || node.fills?.length || !near(target.width, w) || !near(target.height, h) || actual.length !== expected.length || !expected.every((x, i) => near(x, actual[i]))) return false;
    } else if (node.children?.some(n => n.type === 'VECTOR') || !near(node.cornerRadius, spec.radius)) return false;
    return bound(target, 'fills', bg) && (edge ? bound(target, 'strokes', edge) && near(target.strokeWeight, bw) && target.strokeAlign === 'INSIDE' : target.strokes?.length === 0);
  };
  const textFieldOk = (node, w, h, content, floating) => {
    const spec = role(w, h), cut = spec.cuts.some(x => x > 0), inset = cut ? 0 : bw;
    const text = node?.children?.find(n => n.name === 'Field text' && n.type === 'TEXT');
    const lh = Math.round(size * 1.45);
    return shapeOk(node, w, h, spec, 'kit/select-bg', 'kit/select-border') &&
      node.children.filter(n => n.type !== 'VECTOR').length === 1 && text?.characters === content && text.layoutPositioning === 'ABSOLUTE' &&
      near(text.fontSize, size) && text.lineHeight?.unit === 'PIXELS' && near(text.lineHeight.value, floating ? Math.round(size * 1.4) : lh) &&
      near(text.x, sm + inset) && near(text.y, floating ? (h - lh) / 2 + inset : (h - text.height) / 2) &&
      (floating || bound(text, 'fills', 'kit/select-fg'));
  };
  const otp = find('OtpInput'), cells = otp?.children?.filter(n => n.name === 'Cell') || [];
  const cw = ctrl * 1.05, ch = ctrl * 1.3, cs = role(cw, ch);
  const otpOk = cells.length === 4 && otp?.layoutMode === 'HORIZONTAL' && near(otp.itemSpacing, sm) && cells.every((cell, i) => {
    const labels = cell.children?.filter(n => n.type === 'TEXT') || [], label = labels[0];
    return shapeOk(cell, cw, ch, cs, 'kit/select-bg', 'kit/select-border') && near(cell.x, i * (cw + sm)) &&
      labels.length === (i < 2 ? 1 : 0) && (i >= 2 || (label.characters === String(i + 4) && near(label.fontSize, value('font/size/xl')) &&
      label.lineHeight?.unit === 'PERCENT' && near(label.lineHeight.value, (1 + Math.sqrt(5)) * 50) && bound(label, 'fills', 'color/text') &&
      near(label.x, (cw - label.width) / 2) && near(label.y, (ch - label.height) / 2)));
  });
  const search = find('SearchBar'), tonal = !!value('look/tonal');
  const spec = tonal ? {cuts: [0, 0, 0, 0], radius: ctrl / 2} : flat(280, ctrl);
  const inset = tonal || spec.cuts.some(x => x > 0) ? 0 : bw;
  const icon = search?.children?.find(n => n.name === 'Search glyph');
  const label = search?.children?.find(n => n.name === 'Search text' && n.type === 'TEXT');
  const searchOk = shapeOk(search, 280, ctrl, spec, tonal ? 'color/surface-container-high' : 'kit/select-bg', tonal ? null : 'kit/select-border') &&
    icon?.layoutPositioning === 'ABSOLUTE' && near(icon.width, size * 1.1) && near(icon.height, size * 1.1) && near(icon.x, md + inset) && near(icon.y, (ctrl - icon.height) / 2) &&
    label?.characters === 'Search' && label.layoutPositioning === 'ABSOLUTE' && near(label.fontSize, size) && label.lineHeight?.unit === 'PERCENT' &&
    near(label.lineHeight.value, (1 + Math.sqrt(5)) * 50) && near(label.x, icon.x + icon.width + sm) && near(label.y, (ctrl - label.height) / 2);
  const labelledH = value('look/floating-label') ? 56 : ctrl;
  if (!validParts || !textFieldOk(find('Combobox'), 200, ctrl, 'Typ', false) || !otpOk || !searchOk ||
      !textFieldOk(find('DateInput'), ctrl * 5.5, labelledH, 'Date', true) || !textFieldOk(find('TimeInput'), ctrl * 5.5, labelledH, 'Time', true)) {
    errors.push(`${system}: field rest geometry or exported paint differs from gpui`);
  }
}
return errors;
