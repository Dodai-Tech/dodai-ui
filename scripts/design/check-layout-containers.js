// Source-backed static subsets; Panel paints and SplitPane handle shape are not checked.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.06;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (n, token) => Boolean(variable(token)) && n?.fills?.length === 1 && n.fills[0]?.boundVariables?.color?.id === variable(token).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = n => page?.children.find(x => x.name === n && x.type === 'FRAME');
  const lg = val('space/lg'), sm = val('space/sm'), mdFont = val('font/size/md'), smFont = val('font/size/sm'), bar = val('size/bar-thickness');
  const panel = get('Panel'), title = panel?.children?.[0], body = panel?.children?.[1];
  if (!(panel?.layoutMode === 'VERTICAL' && near(panel.width,240) && near(panel.height,160)
    && ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k => near(panel[k],lg)) && near(panel.itemSpacing,sm)
    && panel.children?.length === 2 && title?.type === 'TEXT' && title.characters === 'Panel' && near(title.fontSize,smFont)
    && title.textCase === (val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL')
    && body?.type === 'TEXT' && body.characters === 'Container surface' && near(body.fontSize,mdFont) && bound(body,'color/text'))) {
    errors.push(`${system}: Panel padding, gap or text differs`);
  }
  const split = get('SplitPane'), [first,handle,second] = split?.children || [];
  const pane = (n,name,w,x) => n?.name === name && near(n.width,w) && near(n.height,200) && near(n.x,x) && near(n.y,0) && n.clipsContent === true && ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k => near(n[k],sm)) && n.fills?.length === 0;
  const paint = handle?.children?.find(c => c.type === 'VECTOR') || handle;
  if (!(split?.layoutMode === 'NONE' && near(split.width,320) && near(split.height,200) && split.fills?.length === 0 && split.children?.length === 3
    && pane(first,'First pane',160,0) && pane(second,'Second pane',160-bar,160+bar)
    && handle?.name === 'Split handle' && near(handle.x,160) && near(handle.y,0) && near(handle.width,bar) && near(handle.height,200) && bound(paint,'color/border-strong'))) {
    errors.push(`${system}: SplitPane geometry, inset or handle paint differs`);
  }
  const area = get('ScrollArea'), view = area?.children?.[0], labels = ['Row one','Row two','Row three'];
  if (!(area?.layoutMode === 'NONE' && near(area.width,200) && near(area.height,240) && area.clipsContent === true && area.fills?.length === 0 && area.children?.length === 1
    && view?.name === 'Scroll viewport' && view.layoutMode === 'VERTICAL' && near(view.width,200) && near(view.height,240) && near(view.x,0) && near(view.y,0) && view.clipsContent === true && view.fills?.length === 0
    && ['paddingLeft','paddingRight','paddingTop','paddingBottom','itemSpacing'].every(k => near(view[k],0)) && view.children?.length === 3
    && labels.every((s,i) => view.children[i]?.type === 'TEXT' && view.children[i].characters === s && near(view.children[i].fontSize,mdFont) && bound(view.children[i],'color/text')))) {
    errors.push(`${system}: ScrollArea non-overflowing viewport differs`);
  }
}
return errors;
