// Explicit analog Clock at midnight and a settled half-value Knob; static geometry only.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.1;
const angle = (a, b) => typeof a === 'number' && Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b))) < 0.005;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paint, name) => Boolean(variable(name)) && paint?.length === 1 && paint[0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const clock = get('Clock'), face = clock?.children.find(n => n.name === 'Clock face'), text = clock?.children.find(n => n.name === 'Clock readout');
  const hands = [ ['Hour hand',4,45,88,45,'color/text'], ['Minute hand',3,66.6,88.5,23.4,'color/text'], ['Second hand',1.5,90,89.25,12.6,'color/primary'] ];
  const validHand = ([name,w,h,x,y,ink]) => {
    const n = face?.children.find(c => c.name === name);
    return n && near(n.width,w) && near(n.height,h) && near(n.x,x) && near(n.y,y) && bound(n.fills,ink);
  };
  if (!clock || clock.layoutMode !== 'VERTICAL' || !near(clock.itemSpacing,val('space/sm')) || !face ||
      !near(face.width,180) || !near(face.height,180) || face.children.length !== 3 || !hands.every(validHand) ||
      text?.type !== 'TEXT' || text.characters !== '00:00:00' || !near(text.fontSize,val('font/size/xl')) || !bound(text.fills,'color/text')) errors.push(`${system}: Clock analog midnight example differs`);
  const knob = get('Knob'), track = knob?.children.find(n => n.name === 'Knob track'), fill = knob?.children.find(n => n.name === 'Knob value');
  const validArc = (n, ink, end) => n?.type === 'ELLIPSE' && near(n.x,1) && near(n.y,1) && near(n.width,70) && near(n.height,70) &&
    n.fills?.length === 0 && bound(n.strokes,ink) && near(n.strokeWeight,6.48) && n.strokeAlign === 'INSIDE' &&
    angle(n.arcData?.startingAngle,3*Math.PI/4) && angle(n.arcData?.endingAngle,end);
  if (!knob || !near(knob.width,72) || !near(knob.height,72) || knob.children.length !== 2 ||
      !validArc(track,'kit/progress-track',9*Math.PI/4) || !validArc(fill,'kit/progress-fill',3*Math.PI/2)) errors.push(`${system}: Knob settled half-value arcs differ`);
}
return errors;
