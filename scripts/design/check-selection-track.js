// Caller-specified square Fill example, settled on item 2: not the design default or a motion check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const primary = vars.find(v => v.variableCollectionId === col?.id && v.name === 'color/primary');
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const frame = (n,w,h,x,y) => n?.type === 'FRAME' && near(n.width,w) && near(n.height,h) && near(n.x,x) && near(n.y,y);
  const mark = (n,name,x) => frame(n,80,40,x,0) && n.name === name && near(n.cornerRadius,0) && n.strokes?.length === 0 && n.fills?.length === 1 && !!primary && n.fills[0]?.boundVariables?.color?.id === primary.id;
  const track = find('SelectionTrack/Marker');
  if (!track || !near(track.width,240) || !near(track.height,40) || track.layoutMode !== 'NONE' || track.fills?.length !== 0 || track.children?.length !== 4 ||
      !mark(track.children[0],'Track fill marker',80) ||
      ![0,1,2].every(i => frame(track.children[i+1],80,40,80*i,0) && track.children[i+1].name === `Track item ${i+1}` && track.children[i+1].fills?.length === 0))
    errors.push(`${system}: SelectionTrack/Marker example bounds or fill differ`);
  const preview = find('SelectionMarker');
  if (!preview || !near(preview.width,80) || !near(preview.height,40) || preview.layoutMode !== 'NONE' || preview.fills?.length !== 0 || preview.children?.length !== 1 || !mark(preview.children[0],'Fill marker preview',0))
    errors.push(`${system}: SelectionMarker Fill preview bounds or fill differ`);
}
return errors;
