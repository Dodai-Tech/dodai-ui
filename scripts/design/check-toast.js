// Toast::build: one success example. Effects and text metrics are not represented.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const bound = (node, field, name) => Boolean(variable(name)) && node?.[field]?.length === 1 && node[field][0]?.boundVariables?.color?.id === variable(name).id;
  const toast = figma.root.children.find(p => p.name === `${system} / Components`)?.children.find(n => n.name === 'Toast' && n.type === 'FRAME');
  const ok = () => {
    if (!toast || toast.layoutMode !== 'HORIZONTAL' || toast.layoutSizingHorizontal !== 'HUG' || toast.layoutSizingVertical !== 'FIXED' || toast.primaryAxisAlignItems !== 'MIN' || toast.counterAxisAlignItems !== 'CENTER') return false;
    const w = toast.width, h = value('shape/control-height'), md = value('space/md'), sm = value('space/sm'), bw = value('shape/border-width');
    const chamfer = value('shape/chamfer'), bits = String(value('shape/chamfered-corners'));
    const cut = Math.min(chamfer, Math.min(w, h) / 3);
    const cuts = [0, 1, 2, 3].map(i => bits[i] === '1' ? cut : 0);
    const isCut = cuts.some(x => x > 0), inset = isCut ? 0 : bw;
    let shape = toast;
    if (isCut) {
      shape = toast.children.find(n => n.type === 'VECTOR' && n.name !== 'Tone bar');
      const [tl, tr, br, bl] = cuts;
      const expected = [tl, 0, w-tr, 0, w, tr, w, h-br, w-br, h, bl, h, 0, h-bl, 0, tl];
      const actual = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || toast.fills.length || !near(shape.width, w) || !near(shape.height, h) || actual.length !== expected.length || !expected.every((x, i) => near(actual[i], x))) return false;
    } else if (toast.children.some(n => n.type === 'VECTOR') || !near(toast.cornerRadius, value('shape/radius'))) return false;
    if (!bound(shape, 'fills', 'color/surface-raised') || !bound(shape, 'strokes', 'color/border-strong') || !near(shape.strokeWeight, bw) || shape.strokeAlign !== 'INSIDE') return false;
    const icon = toast.children.find(n => n.name === 'Tone icon');
    const bar = toast.children.find(n => n.name === 'Tone bar' && n.type === 'RECTANGLE');
    const label = toast.children.find(n => n.type === 'TEXT');
    // Check each visible icon paint, not the SVG pack's internal node names.
    const paints = [];
    const visit = n => { for (const field of ['fills', 'strokes']) for (const p of (Array.isArray(n?.[field]) ? n[field] : [])) paints.push(p); for (const child of (n?.children || [])) visit(child); };
    visit(icon);
    return near(toast.height, h) && near(toast.paddingLeft, md + 4 + inset) && near(toast.paddingRight, md + inset) && near(toast.paddingTop, 0) && near(toast.paddingBottom, 0) && near(toast.itemSpacing, sm) &&
      icon && near(icon.width, value('size/icon-sm')) && near(icon.height, value('size/icon-sm')) && paints.length > 0 && paints.every(p => p?.boundVariables?.color?.id === variable('color/success')?.id) &&
      label?.characters === 'Saved' && near(label.fontSize, value('font/size/md')) && label.lineHeight?.unit === 'PERCENT' && near(label.lineHeight.value, (1 + Math.sqrt(5)) * 50) && bound(label, 'fills', 'color/text') &&
      near(icon.x, md + 4 + inset) && near(icon.y, (h - icon.height) / 2) && near(label.x, icon.x + icon.width + sm) && near(label.y, (h - label.height) / 2) && near(w, md + 4 + inset + icon.width + sm + label.width + md + inset) &&
      bar?.layoutPositioning === 'ABSOLUTE' && near(bar.width, 4) && near(bar.height, h - 2 * inset) && near(bar.x, inset) && near(bar.y, inset) && bound(bar, 'fills', 'color/success');
  };
  if (!ok()) errors.push(`${system}: Toast shape, spacing, tone or paint differs from gpui`);
}
return errors;
