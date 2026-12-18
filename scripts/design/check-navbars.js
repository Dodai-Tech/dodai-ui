// Navigation geometry from nav/*; paints, type roles, outlines and container fills are schematic.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const value = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name)?.valuesByMode[collection?.defaultModeId];
  const n = name => value(`nav/${name}`);
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.02;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(x => x.type === 'FRAME' && x.name === name);
  const named = (node,name) => node?.children?.find(x => x.name === name);
  const pad=n('container-padding'), h=n('item-height'), ip=n('item-padding'), gap=n('item-gap'), content=n('item-content-gap'), iconSize=n('icon-size'), labelGap=n('rail-label-gap');
  const shapeOK = node => {
    if (!node) return false;
    const bits=String(value('shape/chamfered-corners')), amount=value('shape/chamfer');
    const cuts=[0,1,2,3].map(i=>bits[i]==='1' ? Math.min(amount,Math.min(node.width,node.height)/3) : 0);
    if (cuts.some(x=>x>0)) {
      const shape=node.children?.find(x=>x.type==='VECTOR'), [tl,tr,br,bl]=cuts;
      const actual=(shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      const expected=[tl,0,node.width-tr,0,node.width,tr,node.width,node.height-br,node.width-br,node.height,bl,node.height,0,node.height-bl,0,tl];
      return actual.length===expected.length && expected.every((x,i)=>near(x,actual[i]));
    }
    const radius=value('shape/radius');
    return near(node.cornerRadius, n('pill') && radius>0 ? node.height/2 : Math.min(radius,node.height/2));
  };
  const destinationOK=(dest,width,indicatorWidth) => {
    const indicator=named(dest,'Indicator'), icon=named(indicator,'Navigation icon'), label=named(dest,'Destination label');
    return dest && near(dest.width,width) && near(dest.itemSpacing,labelGap) && indicator && label &&
      near(indicator.width,indicatorWidth) && near(indicator.height,n('indicator-h')) && near(indicator.x,(width-indicatorWidth)/2) && near(indicator.y,0) &&
      icon && near(icon.width,iconSize) && near(icon.height,iconSize) && near(icon.x,(indicatorWidth-iconSize)/2) && near(icon.y,(n('indicator-h')-iconSize)/2) &&
      near(label.y,n('indicator-h')+labelGap) && near(label.x,(width-label.width)/2);
  };
  const bar=find('NavigationBar'), rail=find('NavigationRail'), drawer=find('NavigationDrawer'), item=find('NavigationItem');
  const barDest=bar?.children?.filter(x=>x.name==='Destination') || [], railDest=rail?.children?.filter(x=>x.name==='Destination') || [];
  const cell=(360-2*pad)/3, railWidth=n('rail-width');
  const barOK=bar && near(bar.width,360) && near(bar.height,n('bar-height')) && near(bar.paddingLeft,pad) && near(bar.paddingRight,pad) && near(bar.paddingTop,pad) && near(bar.paddingBottom,pad+labelGap) &&
    barDest.length===3 && barDest.every((d,i)=>destinationOK(d,cell,n('bar-indicator-width')) && near(d.x,pad+i*cell) && near(d.y,pad)) && shapeOK(named(barDest[0],'Indicator'));
  const railOK=rail && near(rail.width,railWidth) && near(rail.paddingTop,pad) && near(rail.paddingBottom,pad) && near(rail.itemSpacing,pad) && railDest.length===3 &&
    railDest.every((d,i)=>destinationOK(d,railWidth,n('indicator-w')) && near(d.x,0) && near(d.y,i===0?pad:railDest[i-1].y+railDest[i-1].height+pad)) && shapeOK(named(railDest[0],'Indicator'));
  const dw=Math.min(240,n('drawer-max-width')), rows=drawer?.children?.filter(x=>x.type==='FRAME') || [];
  const rowOK=(r,w) => r && near(r.width,w) && near(r.height,h) && near(r.paddingLeft,ip) && near(r.paddingRight,ip) && near(r.itemSpacing,content);
  const drawerOK=drawer && near(drawer.width,dw) && ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(drawer[k],pad)) && near(drawer.itemSpacing,gap) && rows.length===3 && rows.every((r,i)=>rowOK(r,dw-2*pad) && near(r.x,pad) && near(r.y,pad+i*(h+gap))) && shapeOK(rows[0]);
  const itemIcon=named(item,'Navigation icon'), itemLabel=named(item,'Row label');
  const itemOK=rowOK(item,200) && shapeOK(item) && itemIcon && near(itemIcon.width,iconSize) && near(itemIcon.height,iconSize) && near(itemIcon.x,ip) && itemLabel && near(itemLabel.x,ip+iconSize+content);
  if (!barOK) errors.push(`${system}: NavigationBar checked geometry differs`);
  if (!railOK) errors.push(`${system}: NavigationRail checked geometry differs`);
  if (!drawerOK) errors.push(`${system}: NavigationDrawer checked geometry differs`);
  if (!itemOK) errors.push(`${system}: NavigationItem checked geometry differs`);
}
return errors;
