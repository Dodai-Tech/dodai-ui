// DialogCard::new without icon: width, role shape, spacing and text that gpui exposes.
// Dialog surface/scrim and the optional action widgets are not exported; placeholders are not checked.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const bound = (node, field, name) => Boolean(variable(name)) && node?.[field]?.length === 1 && node[field][0]?.boundVariables?.color?.id === variable(name).id;
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const dlg = figma.root.children.find(p => p.name === `${system} / Components`)?.children.find(n => n.name === 'DialogCard' && n.type === 'COMPONENT');
  const ok = () => {
    if (!dlg || !near(dlg.width, 420) || dlg.layoutMode !== 'VERTICAL' || dlg.layoutSizingHorizontal !== 'FIXED' || dlg.layoutSizingVertical !== 'HUG' || !near(dlg.itemSpacing, value('space/md')) || !['paddingLeft', 'paddingRight', 'paddingTop', 'paddingBottom'].every(k => near(dlg[k], value('space/lg')))) return false;
    const w = dlg.width, h = dlg.height;
    const parts = ['tl', 'tr', 'br', 'bl'].map(q => String(value(`shape/dialog-corner-${q}`)).split(':'));
    if (parts.some(([kind]) => !['cut', 'round', 'square'].includes(kind))) return false;
    const cuts = parts.map(([kind, n]) => kind === 'cut' ? Math.min(Number(n), Math.min(w, h) / 3) : 0);
    if (cuts.some(n => n > 0)) {
      const shape = dlg.children.find(n => n.type === 'VECTOR');
      const [tl, tr, br, bl] = cuts;
      const expected = [tl, 0, w-tr, 0, w, tr, w, h-br, w-br, h, bl, h, 0, h-bl, 0, tl];
      const actual = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || !near(shape.width, w) || !near(shape.height, h) || actual.length !== expected.length || !expected.every((x, i) => near(actual[i], x))) return false;
    } else {
      const radius = Math.min(h / 2, Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, n]) => Number(n))));
      if (dlg.children.some(n => n.type === 'VECTOR') || !near(dlg.cornerRadius, radius)) return false;
    }
    const title = dlg.children.find(n => n.type === 'TEXT');
    const body = dlg.children.find(n => n.name === 'Body' && n.type === 'FRAME');
    const actions = dlg.children.find(n => n.name === 'Actions' && n.type === 'FRAME');
    const bodyText = body?.children?.find(n => n.type === 'TEXT');
    const tonal = value('look/tonal');
    const line = (n, size) => n?.lineHeight?.unit === 'PIXELS' && near(n.lineHeight.value, size);
    return title?.characters === 'Dialog title' && title.textCase === (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') && bound(title, 'fills', 'color/text') && near(title.fontSize, tonal ? 24 : value('font/size/lg')) && (!tonal || line(title, 32)) &&
      body?.layoutMode === 'VERTICAL' && body.layoutSizingHorizontal === 'FILL' && body.layoutSizingVertical === 'HUG' && near(body.itemSpacing, value('space/sm')) && body.fills.length === 0 && bodyText?.characters === 'Dialog body text explaining the choice.' && near(bodyText.fontSize, tonal ? 14 : value('font/size/md')) && (!tonal || line(bodyText, 20)) && bound(bodyText, 'fills', tonal ? 'color/on-surface-variant' : 'color/text-muted') &&
      actions?.layoutMode === 'HORIZONTAL' && actions.layoutSizingHorizontal === 'FILL' && actions.layoutSizingVertical === 'HUG' && actions.primaryAxisAlignItems === 'MAX' && near(actions.itemSpacing, value('space/sm')) && actions.fills.length === 0 && actions.children?.length === 2 && actions.children[0].characters === 'Cancel' && actions.children[1].characters === 'Confirm' &&
      near(title.x, value('space/lg')) && near(title.y, value('space/lg')) && near(body.x, value('space/lg')) && near(body.y, title.y + title.height + value('space/md')) && near(actions.x, value('space/lg')) && near(actions.y, body.y + body.height + value('space/md')) && near(body.width, w - 2 * value('space/lg')) && near(actions.width, body.width) && near(h, actions.y + actions.height + value('space/lg')) &&
      near(actions.children[1].x, actions.children[0].x + actions.children[0].width + value('space/sm')) && near(actions.children[1].x + actions.children[1].width, actions.width);
  };
  if (!ok()) errors.push(`${system}: DialogCard geometry, role shape or exported text style differs from gpui`);
  // Column is configuration; this is its unsorted non-last DataTable header-cell preview.
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const cell = page?.children.find(n => n.name === 'Column' && n.type === 'FRAME');
  const label = cell?.children.find(n => n.name === 'Column label');
  const grip = cell?.children.find(n => n.name === 'Column resize grip');
  const hit = cell?.children.find(n => n.name === 'Column grip hit area');
  const h = value('shape/control-height') * 0.85;
  if (!cell || !near(cell.width,140) || !near(cell.height,h) || cell.layoutMode !== 'NONE' || cell.children.length !== 3 || !bound(cell,'fills','color/surface-raised') ||
      label?.type !== 'TEXT' || label.characters !== 'Name' || label.textCase !== (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') || !near(label.fontSize,value('font/size/sm')) || !bound(label,'fills','color/text-muted') || !near(label.x,value('space/xs')) || !near(label.y,(h-label.height)/2) ||
      grip?.type !== 'RECTANGLE' || !near(grip.width,1) || !near(grip.height,h-10) || !near(grip.x,137) || !near(grip.y,5) || !bound(grip,'fills','color/border-strong') ||
      hit?.type !== 'FRAME' || !near(hit.width,value('size/bar-thickness')) || !near(hit.height,h) || !near(hit.x,140-value('size/bar-thickness')) || !near(hit.y,0) || hit.fills?.length !== 0) errors.push(`${system}: Column header preview geometry or ink differs`);
}
return errors;
