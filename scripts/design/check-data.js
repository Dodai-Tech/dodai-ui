// Open settled Accordion and default Info Timeline; see docs for unverified glyphs/effects.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
  const bound = (n,k,name) => !!variable(name) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const named = (n,name) => n?.children?.find(c => c.name === name);
  const md = value('space/md'), lg = value('space/lg'), sm = value('space/sm'), bw = value('shape/border-width');
  const ch = value('shape/chamfer'), bits = String(value('shape/chamfered-corners'));
  const cut = ch > 0 && bits.includes('1'), inset = cut ? 0 : bw;
  const textOK = (n,characters,size,ink,formatted) => n?.type === 'TEXT' && n.characters === characters && near(n.fontSize,size) && bound(n,'fills',ink) &&
    n.lineHeight?.unit === 'PERCENT' && near(n.lineHeight.value,(1+Math.sqrt(5))*50) && n.textCase === (formatted && value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL');
  const polygonOK = (n,w,h) => {
    const c = Math.min(ch,Math.min(w,h)/3), [tl,tr,br,bl]=[0,1,2,3].map(i=>bits[i]==='1'?c:0);
    const v=n?.children?.find(c=>c.type==='VECTOR'), path=(v?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
    const expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
    return v && near(v.width,w) && near(v.height,h) && path.length===expected.length && expected.every((n,i)=>near(n,path[i])) && near(v.x,0) && near(v.y,0) ? v : null;
  };
  const accordion = find('Accordion'), head=named(accordion,'Accordion header'), body=named(accordion,'Accordion body');
  const title=named(head,'Accordion title'), glyph=named(head,'Accordion glyph'), bodyText=named(body,'Accordion body text');
  const outline = cut ? polygonOK(accordion,280,accordion?.height) : accordion;
  const shapeOK = cut ? accordion?.fills?.length === 0 && accordion?.strokes?.length === 0 && outline?.fills?.length === 0 :
    accordion?.fills?.length === 0 && near(accordion?.cornerRadius,Math.min(value('shape/radius'),accordion.height/2));
  const accordionOK = accordion?.layoutMode==='VERTICAL' && near(accordion.width,280) && near(accordion.itemSpacing,0) &&
    ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(accordion[k],inset)) && shapeOK && bound(outline,'strokes','color/border') && near(outline?.strokeWeight,bw) &&
    head && near(head.x,inset) && near(head.y,inset) && near(head.width,280-2*inset) && near(head.height,Math.max(value('shape/control-height'),title?.height,value('size/icon-sm'))) &&
    near(head.paddingLeft,md) && near(head.paddingRight,md) && near(head.itemSpacing,sm) &&
    near(glyph?.x,md) && near(glyph?.width,value('size/icon-sm')) && near(glyph?.height,value('size/icon-sm')) &&
    textOK(title,'Section',value('font/size/md'),'color/primary',true) && near(title.x,md+value('size/icon-sm')+sm) &&
    body && near(body.x,inset) && near(body.y,inset+head.height) && near(body.width,280-2*inset) && near(body.paddingLeft,lg+4) && near(body.paddingRight,lg+4) && near(body.paddingTop,0) && near(body.paddingBottom,md) &&
    textOK(bodyText,'Expanded content',value('font/size/sm'),'color/text-muted',false) && near(bodyText.x,lg+4) && near(body.height,bodyText.height+md) && near(accordion.height,head.height+body.height+2*inset);
  const timeline=find('Timeline'), rows=timeline?.children?.filter(n=>n.name==='Timeline row') || [];
  const titles=['Created','Shipped','Delivered'];
  const rowOK=(r,i) => {
    const b=named(r,'Event body'), t=named(b,'Event title'), marker=named(r,'Event marker'), rail=named(r,'Event rail');
    const markShape=cut ? polygonOK(marker,12,12) : marker;
    const markOK=cut ? marker?.fills?.length===0 : near(marker?.cornerRadius,value('shape/radius')>0?6:0);
    return near(r.x,0) && near(r.y,i===0?0:rows[i-1].y+rows[i-1].height) && near(r.itemSpacing,0) &&
      b && near(b.x,0) && near(b.y,0) && near(b.paddingLeft,12+md) && near(b.paddingBottom,md) && near(b.height,t?.height+md) && near(r.height,b.height) &&
      textOK(t,titles[i],value('font/size/md'),'color/text',true) && near(t.x,12+md) &&
      marker && near(marker.x,0) && near(marker.y,0) && near(marker.width,12) && near(marker.height,12) && markOK && bound(markShape,'fills','color/info') && markShape?.strokes?.length===0 &&
      rail && near(rail.x,5) && near(rail.y,12) && near(rail.width,2) && near(rail.height,r.height-12) && bound(rail,'fills',i<2?'color/border-strong':'color/background');
  };
  const timelineOK=timeline?.layoutMode==='VERTICAL' && near(timeline.itemSpacing,0) && rows.length===3 && rows.every(rowOK);
  if (!accordionOK) errors.push(`${system}: Accordion open preview differs`);
  if (!timelineOK) errors.push(`${system}: Timeline default preview differs`);
}
return errors;
