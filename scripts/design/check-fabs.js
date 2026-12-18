// Idle, regular primary FAB and extended FAB; default, untoggled Ghost IconButton.
// SplitButton and FabMenu remain schematic; their paints/geometry are not checked here.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const opaque = name => Object.values(variable(name)?.valuesByMode || {}).some(v => v.a > 0);
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.02;
  const bound = (node, field, name) => !!variable(name) && node?.[field]?.length === 1 && node[field][0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const hasInk = (n, name) => {
    const paints = [...(n?.fills || []), ...(n?.strokes || [])];
    const ids = paints.map(p => p.boundVariables?.color?.id);
    const children = (n?.children || []).map(c => hasInk(c, name));
    return { found: ids.length > 0 || children.some(c => c.found), ok: ids.every(id => id === variable(name)?.id) && children.every(c => c.ok) };
  };
  const shapeOK = (c, role, bg, edge) => {
    if (!c) return false;
    const w=c.width,h=c.height;
    const parts=['tl','tr','br','bl'].map(q => String(value(`shape/${role}-corner-${q}`)).split(':'));
    if (parts.some(([kind]) => !['cut','round','square'].includes(kind))) return false;
    const cuts=parts.map(([kind,size]) => kind==='cut' ? Math.min(Number(size),Math.min(w,h)/3) : 0);
    const cut=cuts.some(x=>x>0);
    let shape=c;
    if (cut) {
      shape=c.children.find(n=>n.type==='VECTOR');
      const [tl,tr,br,bl]=cuts, expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const actual=(shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || c.fills.length || c.strokes.length || !near(shape.width,w) || !near(shape.height,h) || actual.length!==expected.length || !expected.every((x,i)=>near(x,actual[i]))) return false;
    } else {
      const r=Math.min(h/2,Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,size])=>Number(size))));
      if (c.children.some(n=>n.type==='VECTOR') || !near(c.cornerRadius,r)) return false;
    }
    if (!bound(shape,'fills',bg)) return false;
    if (opaque(edge)) return bound(shape,'strokes',edge) && near(shape.strokeWeight,value('shape/border-width')) && shape.strokeAlign==='INSIDE';
    return shape.strokes?.length===0;
  };
  const iconOK = (c, size, ink) => {
    const icons = c?.children.filter(n=>n.name==='Icon') || [];
    const icon=icons[0], tint=hasInk(icon,ink);
    return icons.length===1 && near(icon.width,size) && near(icon.height,size) && tint.found && tint.ok && near(icon.y,(c.height-icon.height)/2);
  };
  const tonal=!!value('look/tonal'), ctrl=value('shape/control-height'), side=tonal?56:ctrl*1.2;
  const icon=get('IconButton'), f=get('Fab'), ext=get('ExtendedFab');
  const isCut = role => ['tl','tr','br','bl'].some(q=>String(value(`shape/${role}-corner-${q}`)).startsWith('cut:'));
  const inset = role => opaque(role==='fab'?'kit/fab-extended-border':'button/ghost-idle-border') && !isCut(role) ? value('shape/border-width') : 0;
  const label=ext?.children.find(n=>n.type==='TEXT'), eicon=ext?.children.find(n=>n.name==='Icon');
  const iconInk=tonal?'color/on-surface-variant':'button/ghost-idle-fg';
  const passIcon=near(icon?.width,ctrl) && near(icon?.height,ctrl) && shapeOK(icon,'iconbutton','button/ghost-idle-bg','button/ghost-idle-border') && iconOK(icon,ctrl/2,iconInk) && near(icon.children.find(n=>n.name==='Icon')?.x,(ctrl-ctrl/2)/2);
  const passFab=near(f?.width,side) && near(f?.height,side) && shapeOK(f,'fab','kit/fab-bg','kit/fab-border') && iconOK(f,tonal?24:side*0.42,'kit/fab-fg') && near(f.children.find(n=>n.name==='Icon')?.x,(side-(tonal?24:side*0.42))/2);
  const passExt=near(ext?.height,side) && ext.layoutSizingHorizontal==='HUG' && near(ext.itemSpacing,value('space/sm')) &&
    near(ext.paddingLeft,value('space/md')+inset('fab')) && near(ext.paddingRight,value('space/lg')+inset('fab')) &&
    shapeOK(ext,'fab','kit/fab-extended-bg','kit/fab-extended-border') && iconOK(ext,tonal?24:side*0.42,'kit/fab-extended-fg') &&
    label?.characters==='Create' && bound(label,'fills','kit/fab-extended-fg') && near(label.fontSize,value('font/size/md')) &&
    label.textCase===(value('font/label-case')==='uppercase'?'UPPER':'ORIGINAL') && label.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50) &&
    near(eicon.x,ext.paddingLeft) && near(label.x,eicon.x+eicon.width+value('space/sm')) && near(label.y,(side-label.height)/2) && near(ext.width,ext.paddingLeft+eicon.width+value('space/sm')+label.width+ext.paddingRight);
  if (!passIcon || !passFab || !passExt) errors.push(`${system}: ${[!passIcon && 'IconButton',!passFab && 'Fab',!passExt && 'ExtendedFab'].filter(Boolean).join(', ')} geometry or paint differs`);
}
return errors;
