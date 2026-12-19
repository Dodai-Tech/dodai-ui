// Closed selected ThemeSelector and DesignSystemSelector triggers, not popup or interaction checks.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const value = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (n,k,v) => !!variable(v) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(v).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const expectedTheme = {Cyberpunk:'Cyberpunk · Yellow',Dodai:'Dodai · Light',Material:'Material 3 · Light',Neobrutalism:'Neo-Brutalism · Blue',Swiss:'Swiss Technical · Mono'}[system];
  const expectedFamily = {Cyberpunk:'Cyberpunk',Dodai:'Dodai',Material:'Material',Neobrutalism:'Neobrutalism',Swiss:'Swiss Technical'}[system];
  for (const [name,caption] of [['ThemeSelector',expectedTheme],['DesignSystemSelector',expectedFamily]]) {
    const n = page?.children.find(x => x.name === name && x.type === 'FRAME');
    const ok = () => {
      if (!n || !near(n.width,300) || !near(n.height,value('shape/control-height'))) return false;
      const h=n.height, gap=value('space/sm'), icon=value('size/icon-sm'), sw=value('size/legend-swatch')*1.2, rgap=value('space/xs')/2;
      const parts=['tl','tr','br','bl'].map(q => String(value(`shape/input-corner-${q}`)).split(':'));
      if (parts.some(([kind])=>!['cut','round','square'].includes(kind))) return false;
      const cuts=parts.map(([kind,size])=>kind==='cut'?Math.min(Number(size),Math.min(300,h)/3):0), cut=cuts.some(x=>x>0);
      let surface=n;
      if (cut) {
        surface=n.children.find(x=>x.type==='VECTOR');
        const [tl,tr,br,bl]=cuts, expected=[tl,0,300-tr,0,300,tr,300,h-br,300-br,h,bl,h,0,h-bl,0,tl];
        const actual=(surface?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
        if (!surface || n.fills?.length || !near(surface.width,300) || !near(surface.height,h) || actual.length!==expected.length || !expected.every((x,i)=>near(x,actual[i]))) return false;
      } else {
        const radius=Math.min(h/2,Math.max(0,...parts.filter(([k])=>k==='round').map(([,s])=>Number(s))));
        if (!near(n.cornerRadius,radius)) return false;
      }
      if (!bound(surface,'fills','kit/select-bg') || !bound(surface,'strokes','kit/select-border') || !near(surface.strokeWeight,value('shape/border-width')) || surface.strokeAlign!=='INSIDE') return false;
      const inset=cut?0:value('shape/border-width');
      const label=n.children.find(x=>x.name==='Selected label'), arrow=n.children.find(x=>x.name==='Chevron'), row=n.children.find(x=>x.name==='Swatches');
      if (!label || label.characters!==caption || !bound(label,'fills','color/text') || !near(label.fontSize,value('font/size/md')) || label.lineHeight?.unit!=='PERCENT' || !near(label.lineHeight.value,(1+Math.sqrt(5))*50) || !near(label.x,gap+inset) || !near(label.y,(h-label.height)/2)) return false;
      if (!arrow || !near(arrow.width,icon) || !near(arrow.height,icon) || !near(arrow.x,300-gap-inset-icon) || !near(arrow.y,(h-icon)/2)) return false;
      const inks=[]; const visit=x=>{for(const k of ['fills','strokes']) for(const p of (Array.isArray(x?.[k])?x[k]:[])) inks.push(p);for(const child of x?.children||[])visit(child)};visit(arrow);
      if (!inks.length || !inks.every(p=>p?.boundVariables?.color?.id===variable('color/text-muted')?.id)) return false;
      if (!row || row.children?.length!==4 || !near(row.width,4*sw+3*rgap) || !near(row.height,sw) || !near(row.itemSpacing,rgap) || !near(row.x,arrow.x-gap-row.width) || !near(row.y,(h-sw)/2)) return false;
      const colors=['background','primary','secondary','accent'];
      return row.children.every((s,i)=>{
        if (s.name!=='Swatch' || !near(s.width,sw) || !near(s.height,sw) || !near(s.x,i*(sw+rgap))) return false;
        const shape=s.children?.find(x=>x.type==='VECTOR') || s;
        // Family's first registered theme may not be the active mode: its paints are placeholders.
        return name==='DesignSystemSelector' || bound(shape,'fills',`color/${colors[i]}`);
      });
    };
    if (!ok()) errors.push(`${system}: ${name} selected closed trigger differs`);
  }
}
return errors;
