// Unselected ColorPicker and a horizontal non-floating Toolbar with caller-supplied actions.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.05;
  const bound = (n, field, name) => !!variable(name) && n?.[field]?.length === 1 && n[field][0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const shapeOK = (node, w, h, cuts, radius, bg, edge, hasEdge) => {
    if (!node || !near(node.width, w) || !near(node.height, h)) return false;
    const cut = cuts.some(x => x > 0);
    let target = node;
    if (cut) {
      target = node.children?.find(n => n.type === 'VECTOR');
      const [tl,tr,br,bl] = cuts;
      const expected = [tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const points = (target?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!target || node.fills?.length || !near(target.width,w) || !near(target.height,h) || points.length !== expected.length || !expected.every((v,i)=>near(v,points[i]))) return false;
    } else if (node.children?.some(n=>n.type==='VECTOR') || !near(node.cornerRadius,radius)) return false;
    return bound(target,'fills',bg) && (hasEdge ? bound(target,'strokes',edge) && near(target.strokeWeight,value('shape/border-width')) && target.strokeAlign === 'INSIDE' : target.strokes?.length === 0);
  };
  const ctrl=value('shape/control-height'), xs=value('space/xs'), sm=value('space/sm'), bw=value('shape/border-width');
  const side=ctrl*0.8, ch=value('shape/chamfer'), bits=String(value('shape/chamfered-corners'));
  const cuts=[0,1,2,3].map(i=>bits[i]==='1' ? Math.min(ch,side/3) : 0);
  const radius=cuts.some(x=>x>0) ? 0 : Math.min(value('shape/radius'),side/2);
  const picker=find('ColorPicker'), row=picker?.children?.find(n=>n.name==='Swatch row'), label=picker?.children?.find(n=>n.name==='Readout');
  const swatches=row?.children || [], colors=['primary','secondary','tertiary','info','success','warning','danger'];
  const colorOK=picker?.layoutMode==='VERTICAL' && near(picker.itemSpacing,sm) && picker.children?.length===2 && row?.layoutMode==='HORIZONTAL' && near(row.itemSpacing,xs) && swatches.length===7 && swatches.every((n,i)=>n.name==='Swatch' && near(n.x,i*(side+xs)) && shapeOK(n,side,side,cuts,radius,`color/${colors[i]}`,'color/border',true)) &&
    label?.type==='TEXT' && label.characters==='—' && near(label.fontSize,value('font/size/sm')) && label.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50) && bound(label,'fills','color/text-muted') && near(label.x,0) && near(label.y,row.height+sm);
  const parts=['tl','tr','br','bl'].map(q=>String(value(`shape/toolbar-corner-${q}`)).split(':'));
  const valid=parts.every(([k,n])=>['square','round','cut'].includes(k) && (k==='square'||Number.isFinite(Number(n))));
  const tonal=!!value('look/tonal'), inset=tonal || parts.some(([k,n])=>k==='cut' && Number(n)>0) ? 0 : bw;
  const w=4*32+3*xs+2*(sm+inset), h=tonal?ctrl*1.6:32+2*(xs+inset);
  const tc=parts.map(([k,n])=>k==='cut'?Math.min(Number(n),Math.min(w,h)/3):0);
  const tr=tc.some(x=>x>0)?0:Math.min(h/2,Math.max(0,...parts.filter(([k])=>k==='round').map(([,n])=>Number(n))));
  const edge=Object.values(variable('kit/toolbar-border')?.valuesByMode || {}).some(v=>v.a>0);
  const toolbar=find('Toolbar'), actions=toolbar?.children?.filter(n=>n.name==='Action') || [];
  const toolbarOK=valid && shapeOK(toolbar,w,h,tc,tr,'kit/toolbar-bg','kit/toolbar-border',edge) && actions.length===4 && actions.every((n,i)=>near(n.width,32)&&near(n.height,32)&&near(n.x,sm+inset+i*(32+xs))&&near(n.y,(h-32)/2));
  if (!colorOK) errors.push(`${system}: ColorPicker unselected geometry or paint differs`);
  if (!toolbarOK) errors.push(`${system}: Toolbar container geometry or paint differs`);
}
return errors;
