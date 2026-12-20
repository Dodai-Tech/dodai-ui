// Source-derived sheet layout in one example viewport; paints and controls are not full recipes.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.1;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paints,n) => paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n)?.id && !!variable(n);
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const lg = val('space/lg'), md = val('space/md'), ctrl = val('shape/control-height');
  for (const [name,kind] of [['SideSheet','side'],['BottomSheet','bottom'],['FullScreenDialog','full']]) {
    const root = page?.children.find(n => n.name === name && n.type === 'FRAME');
    const panel = root?.children.find(n => n.name === 'Sheet panel');
    const title = panel?.children.find(n => n.name === 'Sheet title');
    const body = panel?.children.find(n => n.name === 'Sheet body placeholder');
    const bottom = kind === 'bottom', full = kind === 'full';
    const w = bottom || full ? 640 : 320, h = bottom ? 280 : 480;
    const handle = panel?.children.find(n => n.name === 'Sheet handle');
    const close = panel?.children.find(n => n.name === 'Close placeholder');
    const hw = val('size/sheet-handle-w'), hh = val('size/sheet-handle-h');
    let ok = root && root.layoutMode === 'NONE' && near(root.width,640) && near(root.height,480) &&
      panel && panel.layoutMode === 'NONE' && near(panel.width,w) && near(panel.height,h) &&
      near(panel.x,kind === 'side' ? 320 : 0) && near(panel.y,bottom ? 200 : 0) &&
      root.fills?.length === 0 && panel.fills?.length === 0 && panel.strokes?.length === 0 &&
      title?.type === 'TEXT' && near(title.fontSize,val('font/size/lg')) && bound(title.fills,'color/text') &&
      body && near(body.x,lg) && near(body.width,w-2*lg);
    if (bottom) ok = ok && handle && near(handle.width,hw) && near(handle.height,hh) && near(handle.x,(w-hw)/2) && near(handle.y,lg) && bound(handle.fills,val('look/tonal') ? 'color/on-surface-variant' : 'color/border-strong') && near(title.x,(w-title.width)/2) && near(title.y,lg+hh+md) && near(body.y,title.y+title.height+md);
    else ok = ok && close && near(close.width,ctrl) && near(close.height,ctrl) && near(close.x,full ? lg : w-lg-ctrl) && near(close.y,lg) && near(title.x,full ? lg+ctrl+md : lg) && near(title.y,lg+(ctrl-title.height)/2) && near(body.y,lg+ctrl+(full ? lg : md));
    if (!ok) errors.push(`${system}: ${name} static layout differs`);
  }
}
return errors;
