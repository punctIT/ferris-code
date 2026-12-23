const brush = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
let near = null, chosen = null;

function put(box, at) {
  if (!at || !at.part.isConnected) {
    box.style.display = 'none';
    return;
  }
  const { page, part } = at, on = part.getBoundingClientRect(), { x, y, z } = view;
  box.style.display = 'block';
  box.style.left = `${x + (page.x + on.left) * z}px`;
  box.style.top = `${y + (page.y + on.top) * z}px`;
  box.style.width = `${on.width * z}px`;
  box.style.height = `${on.height * z}px`;
}

function draw() {
  const same = near && chosen && near.part === chosen.part;
  put(byId('near'), same ? null : near);
  put(byId('mark'), chosen);
}

function owner(at) {
  const part = at && at.closest('[data-ferris]');
  let drawing = part && part.ownerSVGElement;
  while (drawing && drawing.ownerSVGElement) drawing = drawing.ownerSVGElement;
  return drawing || part || null;
}

function partAt(page, x, y) {
  if (!page || !page.frame) return null;
  const left = (x - view.x) / view.z - page.x, top = (y - view.y) / view.z - page.y;
  return owner(page.frame.contentDocument.elementFromPoint(left, top));
}

const find = (page, part) => page.frame.contentDocument.querySelector(`[data-ferris="${part}"]`);

function wordsOf(part) {
  const own = [...part.childNodes].filter(node => node.nodeType === 3 && node.data.trim());
  return own.length === 1 ? own[0] : null;
}

function color(written) {
  brush.clearRect(0, 0, 1, 1);
  brush.fillStyle = written;
  brush.fillRect(0, 0, 1, 1);
  return [...brush.getImageData(0, 0, 1, 1).data];
}

function take(page, part) {
  chosen = page && part ? { page, part, words: wordsOf(part) } : null;
}

function choose(page, part) {
  take(page, part);
  draw();
  if (!chosen) return tell('Left');
  const look = page.frame.contentWindow.getComputedStyle(part), { words } = chosen;
  setFocus(page);
  tell({ Picked: {
    part: Number(part.getAttribute('data-ferris')),
    text: words ? words.data.trim() : null,
    color: color(look.color),
    back: color(look.backgroundColor),
    size: parseFloat(look.fontSize) || 0,
    weight: parseFloat(look.fontWeight) || 400,
    align: look.textAlign,
    padding: parseFloat(look.paddingTop) || 0,
    corners: parseFloat(look.borderTopLeftRadius) || 0,
  } }, page.path);
}

function restyle(page, { part, style }) {
  const at = page.frame && find(page, part);
  if (!at) return;
  at.setAttribute('style', inPixels(style, page.screen));
  settle(page);
}

function reword(page, text) {
  if (!chosen || chosen.page !== page || !chosen.words) return;
  const { words } = chosen, [, before, after] = words.data.match(/^(\s*)[^]*?(\s*)$/);
  words.data = words.data.trim() ? before + text + after : text;
  settle(page);
}

function settle(page) {
  calm(page.frame);
  measure(page);
  arrange();
}
