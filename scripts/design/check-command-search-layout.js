// Static no-matches palette and closed empty SearchView: structure, not visual parity.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.1;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const v = n => vars.find(x => x.variableCollectionId === col?.id && x.name === n);
  const val = n => v(n)?.valuesByMode[col?.defaultModeId];
  const bound = (p,n) => Boolean(v(n)) && p?.length === 1 && p[0]?.boundVariables?.color?.id === v(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = n => page?.children.find(x => x.name === n && x.type === 'FRAME');
  const md = val('space/md'), sm = val('space/sm'), ctrl = val('shape/control-height'), font = val('font/size/md');
  const palette = get('CommandPalette'), input = palette?.children?.[0], empty = palette?.children?.[1], msg = empty?.children?.[0];
  const w = val('size/dialog-width');
  if (!palette || !near(palette.width,w) || palette.layoutMode !== 'VERTICAL' || palette.children.length !== 2 || !near(palette.paddingLeft,md) || !near(palette.paddingRight,md) || !near(palette.paddingTop,md) || !near(palette.paddingBottom,md) || !near(palette.itemSpacing,sm) || input?.name !== 'Palette input slot' || !near(input.width,w-2*md) || !near(input.height,ctrl) || empty?.name !== 'Palette empty' || !near(empty.width,w-2*md) || !near(empty.paddingLeft,md) || !near(empty.paddingRight,md) || !near(empty.paddingTop,md) || !near(empty.paddingBottom,md) || msg?.characters !== 'No matching commands' || !near(msg.fontSize,font) || !bound(msg.fills,'color/text-muted')) errors.push(`${system}: CommandPalette static empty layout differs`);
  const tonal = val('look/tonal') === true, pad = tonal ? md : 0, gap = tonal ? md : sm;
  const iconSize = tonal ? val('size/icon') : font*1.1;
  const search = get('SearchView'), head = search?.children?.[0], icon = head?.children?.[0], slot = head?.children?.[1];
  if (!search || !near(search.width,320) || search.children.length !== 1 || head?.name !== 'Search head' || !near(head.width,320) || !near(head.height,tonal ? 56 : ctrl) || !near(head.paddingLeft,pad) || !near(head.paddingRight,pad) || !near(head.itemSpacing,gap) || head.children.length !== 2 || icon?.name !== 'Search icon' || !near(icon.width,iconSize) || !near(icon.height,iconSize) || slot?.name !== 'Search input slot' || !near(slot.width,320-2*pad-gap-iconSize) || !near(slot.height,ctrl)) errors.push(`${system}: SearchView closed header layout differs`);
}
return errors;
