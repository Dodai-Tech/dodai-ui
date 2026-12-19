// Default uncontained Carousel, four caller-supplied items at the first page; not an interaction check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.06;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (n,token) => Boolean(variable(token)) && n?.fills?.length === 1 && n.fills[0]?.boundVariables?.color?.id === variable(token).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const root = page?.children.find(n => n.name === 'Carousel' && n.type === 'FRAME');
  const row = root?.children?.find(n => n.name === 'Carousel row');
  const view = row?.children?.find(n => n.name === 'Carousel viewport');
  const dots = root?.children?.find(n => n.name === 'Carousel indicators');
  const gap = val('look/tonal') ? 8 : val('space/md'), sm = val('space/sm'), xs = val('space/xs');
  const d = val('size/bar-thickness'), side = val('shape/control-height');
  const vw = 480 + 2 * gap, rowH = Math.max(120, side), w = vw + 2 * (side + sm);
  const slot = (n,i) => n?.name === `Carousel slot ${i + 1}` && near(n.width,160) && near(n.height,120) && near(n.x,i*(160+gap)) && near(n.y,0);
  const [active,other] = dots?.children || [];
  if (!(root?.layoutMode === 'NONE' && near(root.width,w) && near(root.height,rowH+sm+d)
    && row?.layoutMode === 'NONE' && near(row.x,0) && near(row.y,0) && near(row.width,w) && near(row.height,rowH)
    && view?.layoutMode === 'HORIZONTAL' && view.clipsContent === true && near(view.x,side+sm) && near(view.y,(rowH-120)/2)
    && near(view.width,vw) && near(view.height,120) && near(view.itemSpacing,gap) && view.children?.length === 3 && view.children.every(slot)
    && dots?.layoutMode === 'HORIZONTAL' && near(dots.width,4*d+xs) && near(dots.height,d) && near(dots.x,(w-4*d-xs)/2) && near(dots.y,rowH+sm) && near(dots.itemSpacing,xs) && dots.children?.length === 2
    && active?.name === 'Active page' && near(active.width,3*d) && near(active.height,d) && near(active.x,0) && bound(active,'color/primary')
    && other?.name === 'Other page' && near(other.width,d) && near(other.height,d) && near(other.x,3*d+xs) && bound(other,'color/border-strong'))) {
    errors.push(`${system}: Carousel uncontained viewport, slots or paging indicators differ`);
  }
}
return errors;
