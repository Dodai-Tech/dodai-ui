// Solid Tags, Divider and source-backed subsets of List/ListItem and ModalDrawer.
// Row heights, markers, drawer navigation paints and scrim remain schematic/unexported.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.02;
  const bound = (n, field, name) => !!variable(name) && n?.[field]?.length === 1 && n[field][0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = (name, type='FRAME') => page?.children.find(n => n.name === name && n.type === type);
  const xs = value('space/xs'), sm = value('space/sm'), md = value('space/md'), tonal = !!value('look/tonal');
  const role = name => ['tl','tr','br','bl'].map(q => String(value(`shape/${name}-corner-${q}`)).split(':'));
  const shapeOK = (frame, cuts, radius, fill) => {
    if (!frame) return false;
    const w=frame.width, h=frame.height;
    let shape=frame;
    if (cuts.some(x=>x>0)) {
      shape=frame.children.find(n=>n.type==='VECTOR');
      const [tl,tr,br,bl]=cuts, expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const actual=(shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || frame.fills.length || !near(shape.width,w) || !near(shape.height,h) || actual.length!==expected.length || !expected.every((v,i)=>near(v,actual[i]))) return false;
    } else if (frame.children.some(n=>n.type==='VECTOR') || !near(frame.cornerRadius,radius)) return false;
    return bound(shape,'fills',fill) && shape.strokes?.length===0;
  };
  const tags=find('Tag')?.children || [], tones=['info','success','warning','danger'], titles=['Info','Done','Wait','Error'];
  const tagsOK = tags.length===4 && tags.every((tag,i)=>{
    const parts=role('tag');
    if (parts.some(([kind])=>!['cut','round','square'].includes(kind))) return false;
    const cuts=parts.map(([kind,size])=>kind==='cut' ? Math.min(Number(size), Math.min(tag.width,tag.height)/3) : 0);
    const radius=Math.min(tag.height/2, Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,size])=>Number(size))));
    const label=tag.children.find(n=>n.type==='TEXT');
    return tag.type==='FRAME' && near(tag.paddingLeft,sm) && near(tag.paddingRight,sm) && near(tag.paddingTop,xs/2) && near(tag.paddingBottom,xs/2) &&
      shapeOK(tag,cuts,radius,`color/${tones[i]}`) && label?.characters===titles[i] && bound(label,'fills',`color/on-${tones[i]}-solid`) &&
      near(label.fontSize,value('font/size/xs')) && label.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50) &&
      label.textCase===(value('font/label-case')==='uppercase'?'UPPER':'ORIGINAL');
  });
  const rowOK = (row,title,on) => {
    if (!row || row.type!=='FRAME' || !near(row.width,280) || !near(row.height,56)) return false; // fixture dimensions, not gpui row-height claim
    const cut=Math.min(value('shape/chamfer'),Math.min(row.width,row.height)/3), bits=String(value('shape/chamfered-corners'));
    const cuts=[0,1,2,3].map(i=>bits[i]==='1'?cut:0), radius=Math.min(value('shape/radius'),row.height/2), state=on?'on':'off';
    const label=row.children.find(n=>n.type==='TEXT');
    const textLine=tonal ? label?.lineHeight?.unit==='PIXELS' && near(label.lineHeight.value,24) : label?.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50);
    return near(row.paddingLeft,md) && near(row.paddingRight,md) && near(row.paddingTop,xs/2) && near(row.paddingBottom,xs/2) && near(row.itemSpacing,sm) &&
      shapeOK(row,cuts,radius,`kit/row-${state}-bg`) && label?.characters===title && bound(label,'fills',`kit/row-${state}-fg`) &&
      near(label.fontSize,tonal?16:value('font/size/md')) && textLine && label.textCase===(value('font/label-case')==='uppercase'?'UPPER':'ORIGINAL') && near(label.x,md);
  };
  const list=find('List'), rows=list?.children?.filter(n=>n.type==='FRAME') || [], item=find('ListItem');
  const listOK=list?.layoutMode==='VERTICAL' && near(list.itemSpacing,xs/2) && rows.length===2 && rowOK(rows[0],'One',true) && rowOK(rows[1],'Two',false) &&
    near(rows[0].y,0) && near(rows[1].y,56+xs/2) && rowOK(item,'Selected row',true);
  const divider=find('Divider','RECTANGLE');
  // color/border is a placeholder for unexported Theme::divider, checked only as fixture consistency.
  const dividerOK=near(divider?.width,200) && near(divider?.height,1) && bound(divider,'fills','color/border');
  const drawer=find('ModalDrawer'), pad=value('nav/container-padding'), gap=value('nav/item-gap'), iw=value('nav/item-padding'), ih=value('nav/item-height');
  const panelW=Math.min(240,value('nav/drawer-max-width'));
  const sides=role('sidesheet'), sideRadius=Math.min(100,Math.max(0,...sides.filter(([kind])=>kind==='round').map(([,v])=>Number(v))));
  const dr=drawer?.children?.filter(n=>n.type==='FRAME') || [];
  const drawerOK=drawer?.layoutMode==='VERTICAL' && near(drawer.width,panelW) && near(drawer.height,200) &&
    ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(drawer[k],pad)) && near(drawer.itemSpacing,gap) &&
    bound(drawer,'fills',tonal?'color/surface-container-low':'color/surface') && drawer.strokes?.length===0 &&
    near(drawer.topLeftRadius,0) && near(drawer.bottomLeftRadius,0) && near(drawer.topRightRadius,tonal?sideRadius:0) && near(drawer.bottomRightRadius,tonal?sideRadius:0) &&
    dr.length===3 && dr.every((r,i)=>near(r.width,panelW-2*pad) && near(r.height,ih) && near(r.x,pad) && near(r.y,pad+i*(ih+gap)) && near(r.paddingLeft,iw) && near(r.paddingRight,iw) && near(r.itemSpacing,value('nav/item-content-gap')));
  if (!tagsOK) errors.push(`${system}: Tag geometry or solid paint differs from gpui`);
  if (!listOK) errors.push(`${system}: List or ListItem checked geometry/row paint differs from gpui`);
  if (!dividerOK) errors.push(`${system}: Divider geometry or placeholder paint differs`);
  if (!drawerOK) errors.push(`${system}: ModalDrawer panel or navigation geometry differs from gpui`);
}
return errors;
