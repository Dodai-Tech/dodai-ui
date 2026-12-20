// Idle Ghost MenuBar headers and unselected SelectOption row previews; not popup/state checks.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (node,name) => !!variable(name) && node?.fills?.length === 1 && node.fills[0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const ctrl=val('shape/control-height'), xs=val('space/xs'), md=val('space/md'), sm=val('space/sm'), font=val('font/size/md');
  const bar=get('MenuBar'), titles=['File','Edit','View','Window','Help'];
  const barOK=bar?.layoutMode==='HORIZONTAL' && near(bar.itemSpacing,xs) && bar.children?.length===5 && bar.children.every((item,i)=>{
    const label=item.children?.[0], previous=bar.children[i-1];
    return item.name==='Menu trigger' && near(item.height,ctrl) && near(item.paddingLeft,20) && near(item.paddingRight,20) &&
      bound(item,'button/ghost-idle-bg') && item.children.length===1 && label?.name==='Menu title' && label.characters===titles[i] &&
      near(label.fontSize,font) && label.textCase===(val('font/label-case')==='uppercase'?'UPPER':'ORIGINAL') && bound(label,'button/ghost-idle-fg') &&
      near(label.x,20) && (i===0 ? near(item.x,0) : near(item.x,previous.x+previous.width+xs));
  });
  const list=get('SelectOption'), names=['Beta','Gamma'];
  const listOK=list?.layoutMode==='VERTICAL' && near(list.width,200) && near(list.itemSpacing,xs/2) && list.children?.length===2 && list.children.every((row,i)=>{
    const label=row.children?.[0];
    return row.name==='Idle option preview' && near(row.width,200) && near(row.height,Math.max(val('size/menu-row-min-height'),label.height+xs)) && near(row.paddingLeft,md) && near(row.paddingRight,md) &&
      near(row.paddingTop,xs/2) && near(row.paddingBottom,xs/2) && near(row.itemSpacing,sm) && bound(row,'kit/row-off-bg') &&
      row.children.length===1 && label?.name==='Option label' && label.characters===names[i] && near(label.fontSize,font) &&
      bound(label,'kit/row-off-fg') && near(label.x,md) && near(row.y,i*(Math.max(val('size/menu-row-min-height'),list.children[0].children[0].height+xs)+xs/2));
  });
  if (!barOK) errors.push(`${system}: MenuBar idle header preview differs`);
  if (!listOK) errors.push(`${system}: SelectOption idle row preview differs`);
}
return errors;
