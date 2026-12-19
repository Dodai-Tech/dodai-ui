// Fresh, no-tempo TapTempo static subset. Controls and mixed light colours are schematic.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const v = n => vars.find(x => x.variableCollectionId === col?.id && x.name === n);
  const val = n => v(n)?.valuesByMode[col?.defaultModeId];
  const bound = (p,n) => Boolean(v(n)) && p?.length === 1 && p[0]?.boundVariables?.color?.id === v(n).id;
  const root = figma.root.children.find(p => p.name === `${system} / Components`)?.children.find(n => n.name === 'TapTempo' && n.type === 'FRAME');
  const [readout,note,lights,main,second] = root?.children || [];
  const value = readout?.children?.[0], unit = readout?.children?.[1], bpm = unit?.children?.[0];
  const txt = (n,chars,size,ink) => n?.type === 'TEXT' && n.characters === chars && near(n.fontSize,size) && bound(n.fills,ink);
  const controls = (n,name,labels) => n?.name === name && n.layoutMode === 'HORIZONTAL' && near(n.itemSpacing,val('space/sm')) && n.children.length === labels.length && n.children.every((b,i) => b.name === 'Tempo control' && near(b.height,labels[i] === 'Tap' ? 56 : val('shape/control-height')) && (labels[i] !== 'Tap' || near(b.width,120)) && b.children.length === 1 && b.children[0].characters === labels[i]);
  if (!root || root.layoutMode !== 'VERTICAL' || !near(root.itemSpacing,val('space/md')) || root.fills?.length !== 0 || root.children.length !== 5 ||
      readout?.name !== 'Tempo readout' || readout.layoutMode !== 'HORIZONTAL' || !near(readout.itemSpacing,val('space/sm')) || readout.children.length !== 2 || value?.name !== 'Tempo value' || !txt(value,'—',val('font/size/xxl')*1.8,'color/text') || unit?.name !== 'Tempo unit' || !near(unit.paddingBottom,8) || unit.children.length !== 1 || !txt(bpm,'BPM',val('font/size/md'),'color/text-muted') ||
      note?.name !== 'Tempo note' || !txt(note,'Tap along with the beat',val('font/size/sm'),'color/text-muted') ||
      lights?.name !== 'Tempo lights' || lights.layoutMode !== 'HORIZONTAL' || !near(lights.itemSpacing,val('space/sm')) || lights.children.length !== 4 || !lights.children.every(n => n.type === 'ELLIPSE' && near(n.width,22) && near(n.height,22)) ||
      !controls(main,'Tempo main controls',['−1','Tap','+1']) || !controls(second,'Tempo secondary controls',['Play','Reset'])) errors.push(`${system}: TapTempo initial static subset differs`);
}
return errors;
