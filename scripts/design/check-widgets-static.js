// PropertyGrid: four short rows with default 40% label share and no container paint.
const errors = [];
const cols = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === col?.id && v.name === name);
  const val = name => variable(name)?.valuesByMode[col?.defaultModeId];
  const bound = (node, field, name) => !!variable(name) && node?.[field]?.length === 1 && node[field][0]?.boundVariables?.color?.id === variable(name).id;
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.06;
  const grid = figma.root.children.find(p => p.name === `${system} / Components`)?.children.find(n => n.name === 'PropertyGrid' && n.type === 'FRAME');
  const px = val('kit/property-grid-pad-x'), py = val('kit/property-grid-pad-y');
  const md = val('space/md'), font = val('font/size/sm'), bw = val('shape/border-width');
  const rows = [['Name', 'Wall-01'], ['Layer', 'Structure'], ['Length', '4.20 m'], ['Height', '2.60 m']];
  const rowOK = rows.every(([label, value], i) => {
    const row = grid?.children?.[i], content = row?.children?.[0], rule = row?.children?.[1];
    const column = content?.children?.[0], l = column?.children?.[0], v = content?.children?.[1];
    const lineOK = n => n?.type === 'TEXT' && near(n.fontSize, font) && n.lineHeight?.unit === 'PERCENT' && near(n.lineHeight.value, (1+Math.sqrt(5))*50);
    return row?.name === 'Property row' && row.layoutMode === 'VERTICAL' && near(row.width, 320) && near(row.x, 0) && row.children?.length === (i < 3 ? 2 : 1)
      && content?.name === 'Row content' && content.layoutMode === 'HORIZONTAL' && near(content.width, 320) && near(content.paddingLeft, px) && near(content.paddingRight, px) && near(content.paddingTop, py) && near(content.paddingBottom, py) && near(content.itemSpacing, md)
      && column?.name === 'Label column' && near(column.x, px) && near(column.width, (320-2*px)*0.4)
      && lineOK(l) && l.characters === label && bound(l, 'fills', 'color/text-muted')
      && lineOK(v) && v.characters === value && near(v.x, px + (320-2*px)*0.4 + md) && bound(v, 'fills', 'kit/property-grid-fg')
      && (i === 3 || (rule?.name === 'Row rule' && near(rule.width, 320) && near(rule.height, bw) && near(rule.y, content.height) && bound(rule, 'fills', 'kit/property-grid-border')));
  });
  if (!(grid?.layoutMode === 'VERTICAL' && near(grid.width, 320) && grid.fills?.length === 0 && near(grid.itemSpacing, 0) && grid.children?.length === 4 && rowOK)) errors.push(`${system}: PropertyGrid static row geometry or exported paints differ`);
}
return errors;
