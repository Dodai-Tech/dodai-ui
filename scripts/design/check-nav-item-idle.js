// Enabled, unselected, unhovered root drawer item; paints and text roles are not exported.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const value = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name)?.valuesByMode[collection?.defaultModeId];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const row = page?.children.find(n => n.type === 'FRAME' && n.name === 'NavigationItem / idle preview');
  const icon = row?.children?.find(n => n.name === 'Navigation icon');
  const label = row?.children?.find(n => n.name === 'Row label');
  const h = value('nav/item-height'), pad = value('nav/item-padding');
  const gap = value('nav/item-content-gap'), size = value('nav/icon-size');
  if (!row || row.children.length !== 2 || row.layoutMode !== 'HORIZONTAL' ||
      !near(row.width, 200) || !near(row.height, h) || !near(row.paddingLeft, pad) ||
      !near(row.paddingRight, pad) || !near(row.itemSpacing, gap) ||
      !icon || !near(icon.width, size) || !near(icon.height, size) ||
      !near(icon.x, pad) || !near(icon.y, (h - size) / 2) ||
      !label || label.type !== 'TEXT' || label.characters !== 'Home' ||
      !near(label.x, pad + size + gap) || !near(label.y, (h - label.height) / 2)) {
    errors.push(`${system}: NavigationItem idle preview geometry differs`);
  }
}
return errors;
