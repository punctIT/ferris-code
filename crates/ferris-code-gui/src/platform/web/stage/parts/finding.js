const READS = 6, MOST_OF_A_PAGE = 0.6;
const PICTURES = ['img', 'svg', 'video', 'canvas', 'picture'];
const NO_WORDS = ['input', 'textarea', 'select', 'option', 'iframe'];
let near = null, chosen = null;

const find = (page, part) => page.frame.contentDocument.querySelector(`[data-ferris="${part}"]`);
const lookOf = part => part.ownerDocument.defaultView.getComputedStyle(part);
const isPicture = part => PICTURES.includes(part.localName);
const isInline = part => !isPicture(part) && lookOf(part).display === 'inline';
const hasWords = part => [...part.childNodes].some(node => node.nodeType === 3 && node.data.trim());
const canWrite = part => hasWords(part) && !isPicture(part) && !NO_WORDS.includes(part.localName);
const isClear = color => /^(transparent|rgba\(.*, 0\))$/.test(color);

function rectOf(part) {
  const { left, top, width: wide, height: tall } = part.getBoundingClientRect();
  return { left, top, wide, tall };
}

function isGround(page, part) {
  if (['html', 'body'].includes(part.localName)) return true;
  const { wide, tall } = rectOf(part);
  return wide * tall >= MOST_OF_A_PAGE * page.wide * page.tall;
}

function isPlain(part) {
  const { backgroundColor, backgroundImage, borderTopWidth } = lookOf(part);
  return isClear(backgroundColor) && backgroundImage === 'none' && !parseFloat(borderTopWidth);
}

const groundOf = (page, part) => part && !isPlain(part) ? part : page.frame.contentDocument.body;

function kindOf(page, part) {
  if (isGround(page, part)) return 'ground';
  if (isPicture(part)) return 'picture';
  return canWrite(part) && isPlain(part) ? 'words' : 'box';
}

function owner(at) {
  let part = at && at.closest('[data-ferris]');
  while (part && part.ownerSVGElement) part = part.ownerSVGElement;
  while (part && isInline(part)) {
    const around = part.parentElement;
    if (!around || !around.hasAttribute('data-ferris') || !hasWords(around)) break;
    part = around;
  }
  return part || null;
}

function deepest(page, x, y) {
  const [left, top] = onBoard(x, y);
  return page.frame.contentDocument.elementFromPoint(left - page.x, top - page.y);
}

function partAt(page, x, y) {
  return page && page.frame ? owner(deepest(page, x, y)) : null;
}

function grabbed(page, x, y) {
  const at = page.frame && deepest(page, x, y);
  if (!at) return null;
  if (chosen && chosen.kind !== 'ground' && chosen.part.contains(at)) return chosen.part;
  const part = owner(at);
  return part && !isGround(page, part) ? part : null;
}

function take(page, part) {
  chosen = page && part ? { page, part, kind: kindOf(page, part) } : null;
  showPill();
}

function choose(page, part) {
  const had = chosen;
  if (part) lookAt(page);
  take(page, part);
  draw();
  if (chosen) tell({ Picked: numberOf(part) }, page);
  else if (had) tell('Left', had.page);
}

function forget(page) {
  if (writing && writing.page === page) stopWriting(false);
  if (hand && hand.page === page && hand.job) letGo();
  if (chosen && chosen.page === page) take(null);
  if (near && near.page === page) near = null;
}
