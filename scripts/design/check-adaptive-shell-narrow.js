// Narrow settled ResponsiveShell placement, not drawer paint, animation or visual parity.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const textInk = variable('color/text');
  const boundIcon = n => Boolean(textInk) && ((n?.fills || []).concat(n?.strokes || []).some(p => p.boundVariables?.color?.id === textInk.id) || (n?.children || []).some(boundIcon));
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  for (const open of [false,true]) {
    const name = `ResponsiveShell / Narrow ${open ? 'open' : 'closed'}`;
    const root = page?.children.find(n => n.name === name && n.type === 'FRAME');
    const bar = root?.children.find(n => n.name === 'Shell menu');
    const content = root?.children.find(n => n.name === 'Shell content');
    const icon = bar?.children.find(n => n.name === 'Shell menu icon');
    const overlay = root?.children.find(n => n.name === 'Shell overlay');
    const drawer = overlay?.children.find(n => n.name === 'Shell drawer');
    const backdrop = overlay?.children.find(n => n.name === 'Shell backdrop');
    const iconSize = val('size/icon-sm'), pad = val('space/md');
    // Bar height is a 48px example: inherited menu label metrics are not exported.
    const fixed = root && near(root.width,360) && near(root.height,240) && root.children.length === (open ? 3 : 2) &&
      bar && near(bar.x,0) && near(bar.y,0) && near(bar.width,360) && near(bar.height,48) &&
      icon && near(icon.width,iconSize) && near(icon.height,iconSize) && near(icon.x,pad) && near(icon.y,(48-iconSize)/2) && boundIcon(icon) &&
      content && near(content.x,0) && near(content.y,48) && near(content.width,360) && near(content.height,192);
    const layer = open ? overlay && root.children.indexOf(overlay) > root.children.indexOf(content) &&
      near(overlay.x,0) && near(overlay.y,0) && near(overlay.width,360) && near(overlay.height,240) && overlay.children.length === 2 &&
      drawer && near(drawer.x,0) && near(drawer.y,0) && near(drawer.width,220) && near(drawer.height,240) &&
      backdrop && near(backdrop.x,220) && near(backdrop.y,0) && near(backdrop.width,140) && near(backdrop.height,240) : !overlay;
    if (!fixed || !layer) errors.push(`${system}: ${name} layout differs`);
  }
}
return errors;
