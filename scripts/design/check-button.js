// Default-size text-only Button states, including exported default padding.
// Effects, motion and non-default sizes are not checked.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const opaque = name => Object.values(variable(name)?.valuesByMode || {}).some(v => v.a > 0);
  const bound = (node, field, name) => !!variable(name) && node?.[field]?.length === 1 && node[field][0]?.boundVariables?.color?.id === variable(name).id;
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.02;
  const variants = ['primary','secondary','outline','outlinesecondary','danger','scrim','ghost'];
  const states = ['idle','hovered','pressed','focused','disabled'];
  const page = figma.root.children.find(p => p.name === `${system} / Button`);
  const nodes = page?.children.find(n => n.name === 'Button' && n.type === 'COMPONENT_SET')?.children || [];
  const ok = (c, variant, state) => {
    if (!c || c.type !== 'COMPONENT' || c.layoutMode !== 'HORIZONTAL' || c.layoutSizingHorizontal !== 'HUG' ||
        c.layoutSizingVertical !== 'FIXED' || c.primaryAxisAlignItems !== 'CENTER' || c.counterAxisAlignItems !== 'CENTER' ||
        !near(c.height,value('shape/control-height')) || !near(c.paddingTop,0) || !near(c.paddingBottom,0)) return false;
    const w=c.width,h=c.height;
    const parts=['tl','tr','br','bl'].map(q=>String(value(`shape/button-corner-${q}`)).split(':'));
    if (parts.some(([kind])=>!['cut','round','square'].includes(kind))) return false;
    const cuts=parts.map(([kind,size])=>kind==='cut'?Math.min(Number(size),Math.min(w,h)/3):0);
    const isCut=cuts.some(x=>x>0), edge=`button/${variant}-${state}-border`, outlined=opaque(edge);
    let shape=c;
    if (isCut) {
      shape=c.children.find(n=>n.type==='VECTOR');
      const [tl,tr,br,bl]=cuts, expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const actual=(shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || c.fills.length || c.strokes.length || !near(shape.width,w) || !near(shape.height,h) || actual.length!==expected.length || !expected.every((x,i)=>near(x,actual[i]))) return false;
    } else {
      const radius=Math.min(h/2,Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,size])=>Number(size))));
      if (c.children.some(n=>n.type==='VECTOR') || !near(c.cornerRadius,radius)) return false;
    }
    const inset=outlined && !isCut ? value('shape/border-width') : 0;
    if (!bound(shape,'fills',`button/${variant}-${state}-bg`) || !bound(shape,'strokes',edge) ||
        !near(shape.strokeWeight,outlined?value('shape/border-width'):0) || shape.strokeAlign!=='INSIDE' ||
        !near(c.paddingLeft,value('size/button-default-padding')+inset) || !near(c.paddingRight,value('size/button-default-padding')+inset)) return false;
    const labels=c.children.filter(n=>n.type==='TEXT'), label=labels[0];
    return labels.length===1 && label.characters==='Button' && bound(label,'fills',`button/${variant}-${state}-fg`) &&
      near(label.fontSize,value('font/size/md')) && label.textCase===(value('font/label-case')==='uppercase'?'UPPER':'ORIGINAL') &&
      label.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50) &&
      near(label.x,c.paddingLeft) && near(label.y,(h-label.height)/2) && near(w,label.width+c.paddingLeft+c.paddingRight);
  };
  if (nodes.length!==variants.length*states.length || !variants.every(variant=>states.every(state=>{
    const found=nodes.filter(c=>c.name===`Variant=${variant}, State=${state}`);
    return found.length===1 && ok(found[0],variant,state);
  }))) errors.push(`${system}: Button variants, states, geometry or exported paints differ`);
}
return errors;
