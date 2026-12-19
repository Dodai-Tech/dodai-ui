// Static loading examples, source-derived from feedback.rs and display.rs; not a motion or visual check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.05;
const angle = (a, b) => typeof a === 'number' && Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b))) < 0.005;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paints, n) => Boolean(variable(n)) && paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = n => page?.children.find(x => x.name === n && x.type === 'FRAME');
  const cut = val('shape/chamfer'), bits = String(val('shape/chamfered-corners')), radius = val('shape/radius');
  const shaped = (n, w, h, fill, edge, r, opacity = 1) => {
    if (!n || !near(n.width,w) || !near(n.height,h)) return false;
    const cuts = [0,1,2,3].map(i => bits[i] === '1' ? Math.min(cut,Math.min(w,h)/3) : 0);
    let target = n;
    if (cuts.some(x => x > 0)) {
      target = n.children?.find(x => x.type === 'VECTOR');
      const [tl,tr,br,bl] = cuts;
      const expected = [tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const coords = (target?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi)?.map(Number) || [];
      if (!target || !near(target.x,0) || !near(target.y,0) || !near(target.width,w) || !near(target.height,h) || n.fills?.length || coords.length !== expected.length || !expected.every((x,i) => near(x,coords[i]))) return false;
    } else if (!near(n.cornerRadius, r) || n.children?.some(x => x.type === 'VECTOR')) return false;
    if (!bound(target.fills,fill) || !near(target.fills[0].opacity ?? 1,opacity * (val(fill)?.a ?? 1))) return false;
    const outline = edge && Object.values(variable(edge)?.valuesByMode || {}).some(v => v.a > 0);
    return outline ? bound(target.strokes,edge) && near(target.strokeWeight,val('shape/border-width')) && target.strokeAlign === 'INSIDE' : target.strokes?.length === 0;
  };
  const spin = get('Spinner');
  if (!spin || !near(spin.width,53) || !near(spin.height,20) || spin.children.length !== 8 || !spin.children.every((bar,i) => {
    const a=1-((8-i)%8)/8*0.85,h=8+12*a;
    return bar.name === `Spinner bar ${i+1}` && near(bar.x,i*7) && near(bar.y,20-h) && shaped(bar,4,h,'color/primary',null,Math.min(radius,1),a);
  })) errors.push(`${system}: Spinner explicit Ring stopped bars differ`);
  const tonal = val('look/tonal') === true, size = tonal ? 48 : 56, weight = tonal ? 4 : 5;
  const circ = get('CircularProgress'), track = circ?.children.find(n => n.name === 'Circular track'), fill = circ?.children.find(n => n.name === 'Circular fill'), label = circ?.children.find(n => n.name === 'Circular label');
  const ring = (n, ink) => n?.type === 'ELLIPSE' && near(n.x,0) && near(n.y,0) && near(n.width,size) && near(n.height,size) && n.fills?.length === 0 && bound(n.strokes,ink) && near(n.strokeWeight,weight) && n.strokeAlign === 'INSIDE';
  const start = -Math.PI/2, gap = Math.min(weight * 1.5 / (size/2-weight/2),0.5);
  if (!circ || circ.children.length !== 3 || !near(circ.width,size) || !near(circ.height,size) || !ring(track,'kit/progress-track') || !ring(fill,'kit/progress-fill') ||
      !angle(fill.arcData?.startingAngle,start) || !angle(fill.arcData?.endingAngle,start+Math.PI*2*0.6) ||
      (tonal && (!angle(track.arcData?.startingAngle,start+Math.PI*2*0.6+gap) || !angle(track.arcData?.endingAngle,start+Math.PI*2-gap))) ||
      (!tonal && !near(track.arcData?.endingAngle-track.arcData?.startingAngle,Math.PI*2)) ||
      label?.type !== 'TEXT' || label.characters !== '60%' || !near(label.fontSize,size*0.26) || !bound(label.fills,'color/text') || !near(label.x,(size-label.width)/2) || !near(label.y,(size-label.height)/2)) errors.push(`${system}: CircularProgress geometry or paints differ`);
  const skel = get('Skeleton');
  if (!shaped(skel,200,14,'color/surface-raised',null,Math.min(radius,3.5))) errors.push(`${system}: Skeleton shape or paint differs`);
  const h = val('space/sm') + 2, ind = get('IndeterminateBar'), segment = ind?.children.find(n => n.type === 'FRAME');
  if (!shaped(ind,220,h,'kit/progress-track','kit/progress-border',radius > 0 ? h/2 : 0) || !segment || !near(segment.x,34.1) || !near(segment.y,0) || !shaped(segment,66,h,'kit/progress-fill',null,radius > 0 ? h/2 : 0)) errors.push(`${system}: IndeterminateBar stopped shape or paints differ`);
}
return errors;
