const p = figma.root.children.find((p) => p.name === 'PAGE');
const o = {};
// Some single-shape components (e.g. Divider) are rectangles; exclude caption text.
for (const c of p.children) if (['FRAME', 'COMPONENT', 'RECTANGLE'].includes(c.type)) o[c.name] = { id: c.id, w: Math.round(c.width), h: Math.round(c.height) };
return o;
