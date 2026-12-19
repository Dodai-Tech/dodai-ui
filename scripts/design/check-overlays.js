// Default Info Banner and short RichTooltip. Text metrics, the close glyph, effects and
// non-default mode geometry are not visually verified; see docs/DESIGN.md.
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
  const named = (n,name) => n?.children?.find(c => c.name === name);
  const tonal = !!value('look/tonal'), md=value('space/md'), sm=value('space/sm'), xs=value('space/xs'), bw=value('shape/border-width');
  const chamfer=value('shape/chamfer'), bits=String(value('shape/chamfered-corners'));
  const cut=chamfer>0 && bits.includes('1');
  const shapeOK = (frame, role, fill, edge) => {
    if (!frame) return false;
    const w=frame.width,h=frame.height;
    let cuts,radius;
    if (role) {
      const parts=['tl','tr','br','bl'].map(q=>String(value(`shape/${role}-corner-${q}`)).split(':'));
      if (parts.some(([kind])=>!['cut','round','square'].includes(kind))) return false;
      cuts=parts.map(([kind,size])=>kind==='cut'?Math.min(Number(size),Math.min(w,h)/3):0);
      radius=Math.min(h/2,Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,size])=>Number(size))));
    } else {
      cuts=[0,1,2,3].map(i=>bits[i]==='1'?Math.min(chamfer,Math.min(w,h)/3):0);
      radius=value('shape/radius');
    }
    let shape=frame;
    if (cuts.some(n=>n>0)) {
      shape=frame.children.find(n=>n.type==='VECTOR');
      const [tl,tr,br,bl]=cuts, expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const actual=(shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number)||[];
      if (!shape || frame.fills.length || frame.strokes.length || !near(shape.x,0) || !near(shape.y,0) || !near(shape.width,w) || !near(shape.height,h) || actual.length!==expected.length || !expected.every((v,i)=>near(v,actual[i]))) return false;
    } else if (frame.children.some(n=>n.type==='VECTOR') || !near(frame.cornerRadius,radius)) return false;
    return bound(shape,'fills',fill) && (edge && opaque(edge) ? bound(shape,'strokes',edge) && near(shape.strokeWeight,bw) && shape.strokeAlign==='INSIDE' : shape.strokes?.length===0);
  };
  const textOK=(n,characters,size,ink) => n?.type==='TEXT' && n.characters===characters && near(n.fontSize,size) && n.textCase==='ORIGINAL' && n.lineHeight?.unit==='PERCENT' && near(n.lineHeight.value,(1+Math.sqrt(5))*50) && bound(n,'fills',ink);
  const banner=find('Banner'), label=named(banner,'Banner message'), icon=named(banner,'Dismiss icon');
  const inset=opaque('kit/alert-info-banner-border') && !cut ? bw : 0, px=md+inset, py=sm+inset, iw=value('size/icon-sm');
  const iconVector=icon?.children?.find(n=>n.type==='VECTOR');
  const bannerOK=banner?.layoutMode==='HORIZONTAL' && banner.layoutSizingHorizontal==='FIXED' && banner.layoutSizingVertical==='HUG' && near(banner.width,360) &&
    near(banner.paddingLeft,px) && near(banner.paddingRight,px) && near(banner.paddingTop,py) && near(banner.paddingBottom,py) && near(banner.itemSpacing,md) &&
    banner.primaryAxisAlignItems==='MIN' && shapeOK(banner,null,'kit/alert-info-banner-bg','kit/alert-info-banner-border') &&
    textOK(label,'Update available',value('font/size/md'),'kit/alert-info-banner-fg') && label.layoutSizingHorizontal==='FILL' && near(label.x,px) && near(label.y,py+(Math.max(label.height,iw)-label.height)/2) &&
    icon?.type==='FRAME' && near(icon.width,iw) && near(icon.height,iw) && near(icon.x,360-px-iw) && near(icon.x,label.x+label.width+md) && near(icon.y,py+(Math.max(label.height,iw)-iw)/2) &&
    banner.children.filter(n=>n.type!=='VECTOR').length===2 && banner.children.indexOf(label)<banner.children.indexOf(icon) && near(banner.height,2*py+Math.max(label.height,iw)) && (bound(iconVector,'fills','kit/alert-info-banner-fg') || bound(iconVector,'strokes','kit/alert-info-banner-fg'));
  const tip=find('RichTooltip'), title=named(tip,'Rich title'), body=named(tip,'Rich body'), actionRow=named(tip,'Action row'), action=named(actionRow,'Rich action');
  const ti=!tonal && !cut ? bw : 0, tx=(tonal?16:md)+ti, ty=(tonal?12:md)+ti, gap=tonal?4:xs, mt=tonal?8:0;
  const tipOK=tip?.layoutMode==='VERTICAL' && tip.layoutSizingHorizontal==='HUG' && tip.layoutSizingVertical==='HUG' &&
    near(tip.paddingLeft,tx) && near(tip.paddingRight,tx) && near(tip.paddingTop,ty) && near(tip.paddingBottom,ty) && near(tip.itemSpacing,gap) &&
    shapeOK(tip,tonal?'richtooltip':null,'kit/tooltip-rich-bg',tonal?null:'color/border-strong') &&
    textOK(title,'Title',value('font/size/md'),tonal?'color/on-surface-variant':'color/text') && textOK(body,'More details',value('font/size/sm'),tonal?'color/on-surface-variant':'color/text-muted') &&
    textOK(action,'Learn more',value('font/size/sm'),'color/primary') && near(title.x,tx) && near(title.y,ty) && near(body.x,tx) && near(body.y,title.y+title.height+gap) &&
    near(actionRow?.x,tx) && near(actionRow?.y,body.y+body.height+gap) && near(actionRow?.paddingTop,mt) && near(action?.y,mt) && near(actionRow?.height,action.height+mt) &&
    tip.children.filter(n=>n.type!=='VECTOR').length===3 && tip.children.indexOf(title)<tip.children.indexOf(body) && tip.children.indexOf(body)<tip.children.indexOf(actionRow) &&
    near(tip.height,2*ty+title.height+body.height+actionRow.height+2*gap) && near(tip.width,2*tx+Math.max(title.width,body.width,actionRow.width)) && tip.width<=(tonal?320:280);
  if (!bannerOK) errors.push(`${system}: Banner geometry, shape or paint differs`);
  if (!tipOK) errors.push(`${system}: RichTooltip geometry, shape or paint differs`);
}
return errors;
