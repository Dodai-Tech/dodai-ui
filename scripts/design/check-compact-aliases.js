// InputBox (caller-provided text) and ProgressBar (140/220) rest-state structural checks.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paints,n) => Boolean(variable(n)) && paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = n => page?.children.find(x => x.name === n && x.type === 'FRAME');
  const outline = (edge) => Boolean(edge) && Object.values(variable(edge)?.valuesByMode || {}).some(v => v.a > 0);
  const shape = (node,w,h,parts,bg,edge) => {
    if (!node || !near(node.width,w) || !near(node.height,h)) return false;
    const cuts = parts.map(([kind,size]) => kind === 'cut' ? Math.min(+size,Math.min(w,h)/3) : 0);
    let target = node;
    if (cuts.some(x => x > 0)) {
      target = node.children?.find(n => n.type === 'VECTOR');
      const [tl,tr,br,bl] = cuts, expected = [tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const got = (target?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi)?.map(Number) || [];
      if (!target || node.fills?.length || got.length !== expected.length || !expected.every((v,i)=>near(v,got[i]))) return false;
    } else {
      const r = Math.min(h/2,Math.max(0,...parts.filter(([k])=>k==='round').map(([,s])=>+s)));
      if (!near(node.cornerRadius,r) || node.children?.some(n=>n.type==='VECTOR')) return false;
    }
    if (!bound(target.fills,bg)) return false;
    return outline(edge) ? bound(target.strokes,edge) && near(target.strokeWeight,val('shape/border-width')) && target.strokeAlign === 'INSIDE' : target.strokes?.length === 0;
  };
  const h = val('shape/control-height'), input = get('InputBox');
  const parts = ['tl','tr','br','bl'].map(q => String(val(`shape/input-corner-${q}`)).split(':'));
  const label = input?.children?.find(n=>n.name==='InputBox child');
  const cut = parts.some(([kind,size])=>kind==='cut' && +size>0);
  if (parts.some(([k])=>!['cut','round','square'].includes(k)) || !shape(input,260,h,parts,'kit/select-bg','kit/select-border') ||
      label?.type !== 'TEXT' || label.characters !== '120.00' || !near(label.fontSize,val('font/size/md')) || !bound(label.fills,'kit/select-fg') ||
      !near(label.x,val('space/sm')+(cut?0:val('shape/border-width'))) || !near(label.y,(h-label.height)/2)) errors.push(`${system}: InputBox geometry or bindings differ`);
  const tonal = val('look/tonal') === true, ph = tonal ? 4 : val('size/bar-thickness');
  const root = get('ProgressBar'), fill = root?.children?.find(n=>n.name==='Fill'), track = root?.children?.find(n=>n.name==='Track');
  let ok = root && near(root.width,220) && near(root.height,ph);
  if (tonal) {
    const stop = root?.children?.find(n=>n.name==='Stop');
    const rect = (n,x,w,ink,type) => n?.type===type && near(n.x,x) && near(n.y,0) && near(n.width,w) && near(n.height,4) && bound(n.fills,ink) && n.strokes?.length===0;
    ok = ok && root.fills?.length===0 && root.children.length===3 &&
      root.children[0]?.name==='Fill' && root.children[1]?.name==='Track' && root.children[2]?.name==='Stop' &&
      rect(fill,0,140,'kit/progress-fill','RECTANGLE') && near(fill.cornerRadius,2) &&
      rect(track,144,76,'kit/progress-track','RECTANGLE') && near(track.cornerRadius,2) &&
      rect(stop,216,4,'kit/progress-fill','ELLIPSE');
  } else {
    const bits=String(val('shape/chamfered-corners')), chamfer=val('shape/chamfer'), radius=val('shape/radius');
    const flat = bits.split('').map(b=>b==='1' && chamfer>0 ? ['cut',chamfer] : radius>0 ? ['round',ph/2] : ['square',0]);
    const segments=val('look/progress-segments'), gaps=root?.children?.filter(n=>n.name?.startsWith('Segment ')) || [];
    ok = ok && near(track?.x,0) && near(track?.y,0) && near(fill?.x,0) && near(fill?.y,0) && shape(track,220,ph,flat,'kit/progress-track','kit/progress-border') && shape(fill,140,ph,flat,'kit/progress-fill',null) &&
      Number.isInteger(segments) && segments>=0 && root.children.length===2+Math.max(0,segments-1) && gaps.length===Math.max(0,segments-1) && gaps.every((n,i)=>n.name===`Segment ${i+1}` && near(n.x,220*(i+1)/segments) && near(n.y,0) && near(n.width,3) && near(n.height,ph) && bound(n.fills,'kit/progress-track'));
  }
  if (!ok) errors.push(`${system}: ProgressBar geometry or bindings differ`);
}
return errors;
