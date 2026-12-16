// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// These are the comparison fixtures, not a claim that every possible state is specified.
const errors = [];
const close = (a, b) => Math.abs(a - b) < 0.05;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const page = figma.root.children.find((p) => p.name === `${system} / Components`);
  const get = (name) => page?.children.find((n) => n.name === name && n.type === 'FRAME');
  const skeleton = get('Skeleton');
  if (!skeleton || !close(skeleton.width, 200) || !close(skeleton.height, 14)) errors.push(`${system}: Skeleton must be one 200x14 block`);
  const indeterminate = get('IndeterminateBar');
  const segment = indeterminate?.children.find((n) => n.type === 'FRAME' && close(n.width, 66));
  if (!indeterminate || !close(indeterminate.width, 220) || !segment || !close(segment.x, 34.1) || !close(segment.height, indeterminate.height)) errors.push(`${system}: IndeterminateBar stopped segment is missing or misplaced`);
  const progress = get('ProgressBar');
  if (!progress || !close(progress.width, 220)) errors.push(`${system}: ProgressBar must be 220 wide`);
  if (system === 'Material' && progress && !close(progress.height, 4)) errors.push(`${system}: ProgressBar default thickness must be 4`);
  if (system === 'Cyberpunk' && progress) {
    const fill = progress.children.find((n) => n.type === 'FRAME' && close(n.width, 140));
    const gaps = progress.children.filter((n) => n.type === 'RECTANGLE' && close(n.width, 3) && close(n.height, progress.height));
    if (!fill || !close(fill.height, progress.height) || gaps.length !== 9 || gaps.some((gap, i) => !close(gap.x, 22 * (i + 1)))) errors.push(`${system}: ProgressBar fill or separators differ from gpui`);
  }
}
return errors;
