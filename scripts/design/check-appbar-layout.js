// Static app-bar layout only: app-bar recipe paints, heights and title typography are unexported.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const val = name => vars.find(v => v.variableCollectionId === col?.id && v.name === name)?.valuesByMode[col?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const sm=val('space/sm'), md=val('space/md'), xs=val('space/xs'), touch=val('size/touch-target');
  const top=get('TopAppBar'), lead=top?.children.find(n=>n.name==='App bar leading');
  const title=top?.children.find(n=>n.name==='App bar title'), acts=top?.children.find(n=>n.name==='App bar actions');
  if (![sm,md,xs,touch].every(Number.isFinite) || !top || top.children.length!==3 || !near(top.width,360) ||
      !lead || !near(lead.x,sm+4) || !near(lead.width,touch) ||
      title?.type!=='TEXT' || title.characters!=='Title' || title.textCase!==(val('font/label-case')==='uppercase'?'UPPER':'ORIGINAL') || !near(title.x,sm+4+touch+sm) ||
      !acts || acts.children.length!==2 || !near(acts.itemSpacing,xs) || !near(acts.x+acts.width,360-sm-4) ||
      !near(acts.children[1]?.x,acts.children[0]?.x+acts.children[0]?.width+xs)) errors.push(`${system}: TopAppBar static layout differs`);
  const bot=get('BottomAppBar'), items=bot?.children.find(n=>n.name==='App bar items'), trail=bot?.children.find(n=>n.name==='App bar trailing');
  if (!bot || bot.children.length!==2 || !near(bot.width,360) || !items || items.children.length!==3 || !near(items.x,md) || !near(items.itemSpacing,xs) ||
      !items.children.slice(1).every((n,i)=>near(n.x,items.children[i].x+items.children[i].width+xs)) ||
      !trail || !near(trail.x+trail.width,360-md) || trail.x < items.x+items.width+xs) errors.push(`${system}: BottomAppBar static layout differs`);
}
return errors;
