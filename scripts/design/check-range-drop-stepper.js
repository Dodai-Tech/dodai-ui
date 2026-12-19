// Default horizontal RangeSlider, idle FileDropZone content, and NumberStepper dimensions.
// Track border insets, thumb ink, NumberStepper paints and FileDropZone outline shape are not verified.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.type === 'FRAME' && n.name === name);
  const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && typeof b === 'number' && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const child = (n, name) => n?.children?.find(c => c.name === name);
  const bound = (n, key, name) => !!variable(name) && n?.[key]?.[0]?.boundVariables?.color?.id === variable(name).id;
  const fillBound = (n, name) => bound(n, 'fills', name) || bound(n?.children?.find(c => c.type === 'VECTOR'), 'fills', name);
  const xs = value('space/xs'), xl = value('space/xl'), ctrl = value('shape/control-height');
  const thumb = value('size/slider-thumb'), th = value('size/slider-track');
  const range = find('RangeSlider'), track = child(range, 'Range track'), fill = child(range, 'Range fill');
  const lo = child(range, 'Range low'), hi = child(range, 'Range high');
  const boxAt = (n, w, h, x, y) => !!n && near(n.width, w) && near(n.height, h) && near(n.x, x) && near(n.y, y);
  if (!range || range.layoutMode !== 'NONE' || !near(range.width, 200) || !near(range.height, thumb + 4) ||
      !boxAt(track, 200, th, 0, (thumb + 4 - th) / 2) || !fillBound(track, 'kit/progress-track') ||
      !boxAt(fill, 100, th, 40, (thumb + 4 - th) / 2) || !fillBound(fill, 'kit/progress-fill') ||
      !boxAt(lo, thumb, thumb, (200 - thumb) * 0.2, xs / 2) ||
      !boxAt(hi, thumb, thumb, (200 - thumb) * 0.7, xs / 2)) {
    errors.push(`${system}: RangeSlider default geometry or progress ink`);
  }
  const step = find('NumberStepper'), dec = child(step, 'Decrement'), display = child(step, 'Stepper display'), inc = child(step, 'Increment');
  if (!step || step.layoutMode !== 'HORIZONTAL' || !near(step.itemSpacing, xs) ||
      !dec || !display || !inc || !near(dec.width, ctrl) || !near(dec.height, ctrl) ||
      !near(display.width, ctrl * 1.6) || !near(display.height, ctrl) || !near(inc.width, ctrl) || !near(inc.height, ctrl) ||
      !near(dec.x, 0) || !near(display.x, ctrl + xs) || !near(inc.x, ctrl * 2.6 + xs * 2) ||
      child(dec, 'Stepper glyph')?.characters !== '−' || child(inc, 'Stepper glyph')?.characters !== '+' ||
      child(display, 'Stepper value')?.characters !== '3') {
    errors.push(`${system}: NumberStepper static geometry`);
  }
  const drop = find('FileDropZone'), glyph = child(drop, 'Drop glyph'), title = child(drop, 'Drop title'), hint = child(drop, 'Drop hint');
  if (!drop || drop.layoutMode !== 'VERTICAL' || !near(drop.itemSpacing, xs) ||
      !near(drop.paddingLeft, xl) || !near(drop.paddingRight, xl) || !near(drop.paddingTop, xl) || !near(drop.paddingBottom, xl) ||
      glyph?.characters !== '⇪' || !near(glyph?.fontSize, value('font/size/xl') * 1.6) || !bound(glyph, 'fills', 'color/text-muted') ||
      title?.characters !== 'Drop files here' || !near(title?.fontSize, value('font/size/md')) || !bound(title, 'fills', 'color/text') ||
      title?.textCase !== (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') ||
      hint?.characters !== 'or click to browse' || !near(hint?.fontSize, value('font/size/sm')) || !bound(hint, 'fills', 'color/text-muted')) {
    errors.push(`${system}: FileDropZone idle content, spacing or ink`);
  }
}
return errors;
