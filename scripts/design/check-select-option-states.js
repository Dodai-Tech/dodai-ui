// Highlighted, unselected Select row: select.rs:369-415 and kit.rs:318-330.
// Example width, shape, outline and interaction are not gpui contracts.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (node,n) => Boolean(variable(n)) && node?.fills?.length === 1 && node.fills[0]?.boundVariables?.color?.id === variable(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const row = page?.children.find(n => n.name === 'SelectOption highlighted preview' && n.type === 'FRAME');
  const label = row?.children?.find(n => n.name === 'Option label' && n.type === 'TEXT');
  const md = val('space/md'), half = val('space/xs') / 2, sm = val('space/sm');
  if (!row || !near(row.width,200) || !near(row.height,Math.max(val('size/menu-row-min-height'),label?.height + 2 * half)) || row.children.length !== 1 || !bound(row,'kit/row-on-bg') ||
      !near(row.paddingLeft,md) || !near(row.paddingRight,md) || !near(row.paddingTop,half) || !near(row.paddingBottom,half) || !near(row.itemSpacing,sm) ||
      !label || label.characters !== 'Alpha' || !near(label.fontSize,val('font/size/md')) || !near(label.x,md) || !bound(label,'color/text')) {
    errors.push(`${system}: highlighted SelectOption preview differs`);
  }
}
return errors;
