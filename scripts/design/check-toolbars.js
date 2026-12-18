// Idle Breadcrumb and StatusBar preview; see docs/DESIGN.md for unchecked bars and states.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
  const bound = (n, field, name) => !!variable(name) && n?.[field]?.length === 1 && n[field][0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const sm = value('space/sm'), md = value('space/md'), font = value('font/size/sm'), bw = value('shape/border-width');
  const crumb = find('Breadcrumb'), labels = crumb?.children || [];
  const names = ['Home','/','Library','/','Data'], inks = ['color/link','color/text-disabled','color/link','color/text-disabled','color/text'];
  const crumbOK = crumb?.layoutMode === 'HORIZONTAL' && near(crumb.itemSpacing,sm) && labels.length === 5 && labels.every((n,i) =>
    n.type === 'TEXT' && n.characters === names[i] && near(n.fontSize,font) && bound(n,'fills',inks[i]) &&
    n.textCase === (i % 2 === 0 && value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') &&
    n.lineHeight?.unit === 'PERCENT' && near(n.lineHeight.value,(1+Math.sqrt(5))*50) &&
    (i === 0 ? near(n.x,0) : near(n.x,labels[i-1].x + labels[i-1].width + sm)));
  const status = find('StatusBar'), groups = status?.children?.filter(n=>n.type === 'FRAME') || [];
  const rule = status?.children?.find(n=>n.name === 'Top rule' && n.type === 'RECTANGLE');
  const expected = [['Ready','Ln 12, Col 4'],['UTF-8','Rust']];
  const groupOK = (g,i) => {
    const c=g?.children || [];
    return g?.layoutMode==='HORIZONTAL' && near(g.itemSpacing,md) && c.length===3 &&
      c[0].type==='TEXT' && c[2].type==='TEXT' && [c[0],c[2]].every((t,j)=>t.characters===expected[i][j] && near(t.fontSize,font) && bound(t,'fills','kit/status-bar-fg') && t.lineHeight?.unit==='PERCENT' && near(t.lineHeight.value,(1+Math.sqrt(5))*50)) &&
      c[1].type==='RECTANGLE' && near(c[1].width,bw) && near(c[1].height,font) && bound(c[1],'fills','kit/status-bar-border') &&
      near(c[0].x,0) && near(c[1].x,c[0].x+c[0].width+md) && near(c[2].x,c[1].x+c[1].width+md);
  };
  const px=value('kit/status-bar-pad-x'), py=value('kit/status-bar-pad-y');
  const statusOK=status?.layoutMode==='HORIZONTAL' && near(status.width,420) && bound(status,'fills','kit/status-bar-bg') && status.strokes?.length===0 &&
    near(status.paddingLeft,px) && near(status.paddingRight,px) && near(status.paddingTop,py+bw) && near(status.paddingBottom,py) &&
    groups.length===2 && groups.every(groupOK) && near(groups[0].x,px) && near(groups[1].x+groups[1].width,420-px) &&
    near(rule?.x,0) && near(rule?.y,0) && near(rule?.width,420) && near(rule?.height,bw) && bound(rule,'fills','kit/status-bar-border');
  if (!crumbOK) errors.push(`${system}: Breadcrumb idle geometry or paint differs`);
  if (!statusOK) errors.push(`${system}: StatusBar checked geometry or paint differs`);
}
return errors;
