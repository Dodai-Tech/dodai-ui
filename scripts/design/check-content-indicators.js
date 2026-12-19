// Source-backed static CodeBlock and IconBadge subset; no visual or interaction check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Math.abs(a-b) < 0.1;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const v = name => vars.find(x => x.variableCollectionId === col?.id && x.name === name);
  const val = name => v(name)?.valuesByMode[col.defaultModeId];
  const bound = (node,name) => node?.fills?.some(p => p.boundVariables?.color?.id === v(name)?.id);
  const page = figma.root.children.find(x => x.name === `${system} / Components`);
  const get = name => page?.children.find(x => x.name === name && x.type === 'FRAME');
  const named = (n,name) => n?.children?.find(x => x.name === name);
  const paint = n => n?.children?.find(x => x.type === 'VECTOR') || n;
  const root = get('CodeBlock'), head = named(root,'Code header'), copy = named(head,'Copy label'), body = named(root,'Code body');
  const rows = body?.children || [], xs = val('space/xs'), sm = val('space/sm'), md = val('space/md'), size = val('font/size/sm');
  if (!root || !near(root.width,320) || !bound(paint(root),'color/surface-raised') || !head || !near(head.paddingLeft,md) || !near(head.paddingTop,xs) || copy?.characters !== 'Copy' || !near(copy.fontSize,val('font/size/xs')) || !bound(copy,'color/text-muted') || !near(copy.x,320-md-copy.width) || !near(copy.y,xs) || !body || !near(body.paddingTop,sm) || !near(body.paddingBottom,sm) || rows.length !== 3 || !rows.every((row,i) => {
    const gutter = named(row,'Line gutter'), content = named(row,'Code text'), n = gutter?.children?.[0], text = content?.children?.[0];
    return row.name === 'Code row' && near(row.minHeight,size*1.6) && near(gutter?.width,22) && n?.characters === String(i+1) && bound(n,'color/text-disabled') && near(n.x,22-sm-n.width) && near(content?.paddingLeft,xs) && text?.characters === ['fn main() {','    run();','}'][i] && near(text.fontSize,size) && bound(text,'color/text');
  })) errors.push(`${system}: CodeBlock static subset differs`);
  const badgeRoot = get('IconBadge'), child = named(badgeRoot,'Badge child'), badge = named(badgeRoot,'Count badge'), label = badge?.children?.find(n => n.type === 'TEXT');
  if (!badgeRoot || !near(badgeRoot.width,40) || !near(badgeRoot.height,40) || !near(child?.width,40) || !near(child?.height,40) || !badge || !near(badge.y,-6) || !near(badge.x + badge.width,46) || !near(badge.height,val('size/badge-min')) || !near(badge.paddingLeft,val('size/chip-pad')) || !near(badge.paddingRight,val('size/chip-pad')) || label?.characters !== '3' || !near(label.fontSize,val('font/size/xs')) || !bound(label,'kit/count-danger-fg') || !bound(paint(badge),'kit/count-danger-bg')) errors.push(`${system}: IconBadge static subset differs`);
}
return errors;
