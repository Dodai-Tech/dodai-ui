// Open non-bare Popover and HoverCard panels only; sheets and interactive placement are schematic.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
  const bound = (n,k,name) => !!variable(name) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(name).id;
  const opaque = name => Object.values(variable(name)?.valuesByMode || {}).some(v => v.a > 0);
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const parts = ['tl','tr','br','bl'].map(q => String(value(`shape/menu-corner-${q}`)).split(':'));
  const bw = value('shape/border-width'), outline = opaque('kit/popup-border');
  const inset = outline && !parts.some(([kind,n]) => kind === 'cut' && Number(n) > 0) ? bw : 0;
  const pad = value('space/md') + inset;
  const panelOK = (frame, text, fixed) => {
    if (!frame || parts.some(([kind]) => !['cut','round','square'].includes(kind))) return false;
    const w=frame.width, h=frame.height;
    const cuts=parts.map(([kind,size])=>kind==='cut'?Math.min(Number(size),Math.min(w,h)/3):0);
    const radius=Math.min(h/2,Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,size])=>Number(size))));
    let shape=frame;
    if (cuts.some(n=>n>0)) {
      shape=frame.children.find(n=>n.type==='VECTOR');
      const [tl,tr,br,bl]=cuts, expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const actual=(shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || frame.fills.length || frame.strokes.length || !near(shape.x,0) || !near(shape.y,0) || !near(shape.width,w) || !near(shape.height,h) || actual.length!==expected.length || !expected.every((v,i)=>near(v,actual[i]))) return false;
    } else if (frame.children.some(n=>n.type==='VECTOR') || !near(frame.cornerRadius,radius)) return false;
    if (!bound(shape,'fills','kit/popup-bg') || (outline ? !bound(shape,'strokes','kit/popup-border') || !near(shape.strokeWeight,bw) || shape.strokeAlign!=='INSIDE' : shape.strokes?.length!==0)) return false;
    const children=frame.children.filter(n=>n.type!=='VECTOR'), label=children[0];
    return frame.layoutMode==='VERTICAL' && frame.layoutSizingHorizontal===(fixed?'FIXED':'HUG') && frame.layoutSizingVertical==='HUG' &&
      ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(frame[k],pad)) && near(frame.itemSpacing,0) &&
      children.length===1 && label?.name==='Popup content' && label.type==='TEXT' && label.characters===text &&
      near(label.fontSize,value('font/size/md')) && label.textCase==='ORIGINAL' && label.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50) && bound(label,'fills','color/text') &&
      near(label.x,pad) && near(label.y,pad) && near(h,label.height+2*pad) && (fixed ? near(w,260) : near(w,label.width+2*pad));
  };
  if (!panelOK(find('Popover'),'Anchored content',false)) errors.push(`${system}: Popover panel geometry, shape or paint differs`);
  if (!panelOK(find('HoverCard'),'Hover content',true)) errors.push(`${system}: HoverCard panel geometry, shape or paint differs`);
}
return errors;
