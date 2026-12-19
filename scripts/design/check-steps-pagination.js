// Idle page 2 of 10 and settled three-step preview. See docs for schematic details.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
  const bound = (n,k,name) => !!variable(name) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(name).id;
  const opaque = name => Object.values(variable(name)?.valuesByMode || {}).some(v => v?.a > 0);
  const named = (n,name) => n?.children?.find(c => c.name === name);
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const h=value('shape/control-height'), sm=value('space/sm'), xs=value('space/xs'), md=value('space/md'), bw=value('shape/border-width');
  const shapeOK = (n,w,h,bg,edge,pill) => {
    const ch=value('shape/chamfer'), bits=String(value('shape/chamfered-corners'));
    const cut=ch>0 && bits.includes('1');
    const c=Math.min(ch,Math.min(w,h)/3), [tl,tr,br,bl]=[0,1,2,3].map(i=>bits[i]==='1'?c:0);
    const painted=cut ? n?.children?.find(c=>c.type==='VECTOR') : n;
    if (cut) {
      const p=(painted?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number)||[];
      const e=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      if (p.length!==e.length || !e.every((x,i)=>near(x,p[i])) || !near(painted?.width,w) || !near(painted?.height,h)) return false;
    } else if (!near(n?.cornerRadius,value('shape/radius')>0 ? (pill?h/2:Math.min(value('shape/radius'),h/2)) : 0)) return false;
    return bound(painted,'fills',bg) && (opaque(edge) ? bound(painted,'strokes',edge) && near(painted.strokeWeight,bw) : painted?.strokes?.length===0);
  };
  const pagination=find('Pagination'), items=pagination?.children || [];
  const contents=['‹','1','2','3','4','5','…','10','›'];
  const pageOK=pagination?.layoutMode==='HORIZONTAL' && near(pagination.itemSpacing,xs) && items.length===9 && items.every((n,i)=>{
    const label=named(n,'Page label');
    if (!label || label.characters!==contents[i] || label.type!=='TEXT' || !near(label.fontSize,value('font/size/md'))) return false;
    if (i===6) return n.name==='Page ellipsis' && near(n.paddingLeft,xs) && near(n.paddingRight,xs) && bound(label,'fills','color/text-muted');
    const variant=i===0||i===8?'outline':i===2?'primary':'ghost', bg=`button/${variant}-idle-bg`, edge=`button/${variant}-idle-border`;
    const inset=opaque(edge) && !(value('shape/chamfer')>0 && String(value('shape/chamfered-corners')).includes('1')) ? bw : 0;
    return n.name==='Page button' && near(n.height,h) && near(n.width,Math.max(h,label.width+2*(sm+inset))) &&
      near(label.x,(n.width-label.width)/2) && near(label.y,(h-label.height)/2) && bound(label,'fills',`button/${variant}-idle-fg`) && shapeOK(n,n.width,h,bg,edge,false);
  });
  const hasInk = (n,ink) => bound(n,'fills',ink) || bound(n,'strokes',ink) || (n?.children || []).some(c=>hasInk(c,ink));
  const stepper=find('Stepper'), steps=stepper?.children?.filter(n=>n.name==='Step')||[], rails=stepper?.children?.filter(n=>n.name==='Step connector')||[];
  const labels=['Cart','Ship','Pay'], states=['done','current','todo'];
  const stepOK=stepper?.layoutMode==='HORIZONTAL' && near(stepper.width,420) && steps.length===3 && rails.length===2 && steps.every((s,i)=>{
    const dot=named(s,'Step node'), mark=named(dot,'Step mark'), label=named(s,'Step label'), state=states[i];
    return near(s.height,26) && near(dot?.width,26) && near(dot?.height,26) && near(dot?.x,0) &&
      shapeOK(dot,26,26,`kit/step-${state}-bg`,`kit/step-${state}-border`,true) &&
      (i===0 ? mark?.type==='FRAME' && near(mark.width,15.6) && near(mark.height,15.6) && hasInk(mark,'kit/step-done-fg') : mark?.type==='TEXT' && mark.characters===String(i+1) && near(mark.fontSize,value('font/size/sm')) && bound(mark,'fills',`kit/step-${state}-fg`)) &&
      label?.type==='TEXT' && label.characters===labels[i] && near(label.fontSize,value('font/size/sm')) && near(label.x,26+sm) && near(s.width,26+sm+label.width);
  }) && rails.every((r,i)=>{
    const fill=named(r,'Connector fill');
    return near(r.height,2) && r.width>=md-0.05 && bound(r,'fills','color/border') &&
      (i===0 ? fill && near(fill.width,r.width) && near(fill.height,2) && bound(fill,'fills','color/primary') : !fill);
  });
  if (!pageOK) errors.push(`${system}: Pagination idle example differs`);
  if (!stepOK) errors.push(`${system}: Stepper settled example differs`);
}
return errors;
