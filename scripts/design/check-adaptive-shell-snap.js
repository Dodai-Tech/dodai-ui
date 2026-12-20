// Settled wide shell and first-page SnapStack: structural checks, not interactive or visual parity.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (fills,n) => Boolean(variable(n)) && fills?.length === 1 && fills[0]?.boundVariables?.color?.id === variable(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = n => page?.children.find(x => x.name === n && x.type === 'FRAME');
  const shell = get('ResponsiveShell'), side = shell?.children.find(x => x.name === 'Shell sidebar'), content = shell?.children.find(x => x.name === 'Shell content');
  if (!shell || !near(shell.width,800) || !near(shell.height,240) || shell.children.length !== 2 || !side || !near(side.x,0) || !near(side.y,0) || !near(side.width,220) || !near(side.height,240) || !content || !near(content.x,220) || !near(content.y,0) || !near(content.width,580) || !near(content.height,240)) errors.push(`${system}: ResponsiveShell wide layout differs`);
  const stack = get('SnapStack'), pg = stack?.children.find(x => x.name === 'Snap page'), dots = stack?.children.find(x => x.name === 'Snap indicators');
  const dot = Math.max(2, val('size/bar-thickness') * 0.75), gap = val('space/xs');
  const marks = dots?.children || [];
  if (!stack || !near(stack.width,240) || !near(stack.height,200) || stack.clipsContent !== false || stack.children.length !== 2 || !pg || !near(pg.x,0) || !near(pg.y,0) || !near(pg.width,240) || !near(pg.height,200) || !dots || !near(dots.x,240+gap) || !near(dots.y,(200-(dot*4+gap))/2) || !near(dots.width,dot) || !near(dots.height,dot*4+gap) || marks.length !== 2 || !marks.every((m,i) => m.name === 'Snap indicator' && near(m.x,0) && near(m.y,i ? dot*3+gap : 0) && near(m.width,dot) && near(m.height,i ? dot : dot*3) && near(m.cornerRadius,dot) && near(m.opacity,i ? 0.25 : 0.7) && bound(m.fills,'color/text'))) errors.push(`${system}: SnapStack first page or indicators differ`);
}
return errors;
