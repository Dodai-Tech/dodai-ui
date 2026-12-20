// FileDropZone hovered state: source-backed outline/glyph bindings and content, not a render check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.05;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (n, field, token) => Boolean(variable(token)) && n?.[field]?.length === 1 && n[field][0]?.boundVariables?.color?.id === variable(token).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const drop = page?.children.find(n => n.name === 'FileDropZone / Hover' && n.type === 'FRAME');
  const child = name => drop?.children.find(n => n.name === name && n.type === 'TEXT');
  const glyph = child('Drop glyph'), title = child('Drop title'), hint = child('Drop hint');
  if (!drop || drop.children.length !== 3 || drop.layoutMode !== 'VERTICAL' || !near(drop.itemSpacing, val('space/xs')) ||
      !['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k => near(drop[k], val('space/xl'))) ||
      drop.fills?.length !== 0 || !bound(drop, 'strokes', 'color/primary') || !near(drop.strokeWeight, val('shape/border-width')) ||
      glyph?.characters !== '⇪' || !near(glyph?.fontSize, val('font/size/xl') * 1.6) || !bound(glyph, 'fills', 'color/primary') ||
      title?.characters !== 'Drop files here' || !near(title?.fontSize, val('font/size/md')) || !bound(title, 'fills', 'color/text') ||
      title?.textCase !== (val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') ||
      hint?.characters !== 'or click to browse' || !near(hint?.fontSize, val('font/size/sm')) || !bound(hint, 'fills', 'color/text-muted')) {
    errors.push(`${system}: FileDropZone hovered content, spacing or ink differs`);
  }
}
return errors;
