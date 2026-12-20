// TreeItem/TreeRow and TimelineEvent are data; these are their parent-widget previews.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (n,k,v) => !!variable(v) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(v).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const named = (n,name) => n?.children?.find(c => c.name === name);
  const txt = (n,s,formatted) => n?.type === 'TEXT' && n.characters === s && near(n.fontSize,val('font/size/md')) && bound(n,'fills','color/text') && n.textCase === (formatted && val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') && n.lineHeight?.unit === 'PERCENT' && near(n.lineHeight.value,(1+Math.sqrt(5))*50);
  const treeOK = (name,labels,depths,expandable) => {
    const tree = get(name), rows = tree?.children?.filter(n=>n.name==='Preview tree row') || [];
    return tree?.layoutMode === 'VERTICAL' && near(tree.width,220) && near(tree.itemSpacing,0) && rows.length === labels.length && rows.every((r,i) => {
      const slot = named(r,'Preview chevron slot'), label = named(r,'Preview tree label');
      const x = val('space/sm') + depths[i] * 16, icon = val('size/icon-sm');
      return near(r.width,220) && near(r.height,val('shape/control-height')*0.8) && near(r.x,0) && near(r.y,i*r.height) && bound(r,'fills','kit/row-off-bg') &&
        slot && near(slot.x,x) && near(slot.y,(r.height-icon)/2) && near(slot.width,icon) && near(slot.height,icon) && (expandable[i] ? slot.children?.length === 1 : slot.children?.length === 0) &&
        txt(label,labels[i],false) && near(label.x,x+icon+val('space/xs')) && near(label.y,(r.height-label.height)/2);
    });
  };
  if (!treeOK('TreeItem / TreeRow',['Folder','file.txt'],[0,1],[true,false])) errors.push(`${system}: TreeItem / TreeRow preview differs`);
  if (!treeOK('TreeNavigation',['Designs','Dodai','Material','Settings'],[0,1,1,0],[true,false,false,true])) errors.push(`${system}: TreeNavigation preview differs`);
  const event=get('TimelineEvent'), body=named(event,'Preview event body'), title=named(body,'Preview event title'), mark=named(event,'Preview event marker'), rail=named(event,'Preview event rail');
  const cut = val('shape/chamfer') > 0 && String(val('shape/chamfered-corners')).includes('1');
  const shape = cut ? mark?.children?.find(n=>n.type==='VECTOR') : mark;
  const md=val('space/md');
  if (!(event && near(event.itemSpacing,0) && body && near(body.x,0) && near(body.y,0) && near(body.paddingLeft,12+md) && near(body.paddingBottom,md) && near(body.height,title?.height+md) && near(event.height,body.height) && txt(title,'Shipped',true) && near(title.x,12+md) &&
    mark && near(mark.x,0) && near(mark.y,0) && near(mark.width,12) && near(mark.height,12) && bound(shape,'fills','color/info') &&
    rail && near(rail.x,5) && near(rail.y,12) && near(rail.width,2) && near(rail.height,event.height-12) && bound(rail,'fills','color/background'))) errors.push(`${system}: TimelineEvent preview differs`);
}
return errors;
