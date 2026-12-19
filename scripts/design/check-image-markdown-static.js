// Static failed Image load and plain Markdown example; no visual or interaction check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Math.abs(a-b) < 0.1;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const v = name => vars.find(x => x.variableCollectionId === col?.id && x.name === name);
  const val = name => v(name)?.valuesByMode[col?.defaultModeId];
  const bound = (paints,name) => !!v(name) && paints?.some(p => p.boundVariables?.color?.id === v(name).id);
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children?.find(n => n.name === name && n.type === 'FRAME');
  const named = (n,name) => n?.children?.find(c => c.name === name);
  const img = get('Image'), fallback = named(img,'Image fallback');
  const paint = img?.children?.find(n => n.type === 'VECTOR') || img;
  const outlined = Object.values(v('color/border')?.valuesByMode || {}).some(c => c.a > 0);
  if (!img || !near(img.width,240) || !near(img.height,150) || !img.clipsContent ||
      !bound(paint?.fills,'color/surface-raised') || (outlined && !bound(paint?.strokes,'color/border')) ||
      fallback?.characters !== 'image unavailable' || !bound(fallback?.fills,'color/text-muted') ||
      !near(fallback?.x,(240-fallback.width)/2) || !near(fallback?.y,(150-fallback.height)/2))
    errors.push(`${system}: Image failed-load subset differs`);
  const md = get('Markdown'), paragraph = named(md,'Markdown paragraph'), list = named(md,'Markdown list');
  const rows = list?.children || [], size = val('font/size/md');
  if (!md || !near(md.width,320) || !near(md.itemSpacing,val('space/md')) ||
      paragraph?.characters !== 'Body text.' || !near(paragraph?.fontSize,size) || !bound(paragraph?.fills,'color/text') ||
      !list || !near(list.itemSpacing,val('space/xs')) || rows.length !== 2 || !rows.every((row,i) => {
        const marker = named(row,'List marker'), m = marker?.children?.[0], body = named(row,'List body');
        return row.name === 'Markdown item' && near(row.paddingLeft,i*18) && near(row.itemSpacing,val('space/sm')) &&
          near(marker?.width,22) && m?.characters === ['•','◦'][i] && near(m?.fontSize,size) && bound(m?.fills,'color/primary') &&
          body?.characters === ['First item','Nested item'][i] && near(body?.fontSize,size) && bound(body?.fills,'color/text');
      })) errors.push(`${system}: Markdown paragraph/list subset differs`);
}
return errors;
