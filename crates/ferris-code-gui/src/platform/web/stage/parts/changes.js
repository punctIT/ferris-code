const SOON = 140, BESIDE = 20;
const worn = { page: null, looks: new Map(), pause: 0 };

const numberOf = part => Number(part.getAttribute('data-ferris'));
const points = (written, whole) => (parseFloat(written) || 0) * (written.endsWith('%') ? whole / 100 : 1);
const pixels = value => `${Math.round(value)}px`;
const between = (value, [least, most]) => Math.min(most, Math.max(least, value));

function shiftOf(part) {
  const { translate } = lookOf(part), { wide, tall } = rectOf(part);
  const [x = '0', y = '0'] = translate && translate !== 'none' ? translate.split(' ') : [];
  return [points(x, wide), points(y, tall)];
}

function wear(part, rules) {
  for (const [name, value] of Object.entries(rules)) part.style.setProperty(name, value);
  worn.looks.set(part, { ...worn.looks.get(part), ...rules });
}

function shiftTo(part, x, y) {
  const [left, top] = [Math.round(x), Math.round(y)];
  wear(part, { translate: left || top ? `${left}px ${top}px` : '' });
}

function loosen(part) {
  if (isInline(part)) wear(part, { display: 'inline-block' });
}

function takeLooks() {
  clearTimeout(worn.pause);
  const looks = [...worn.looks].filter(([part]) => part.isConnected);
  worn.looks.clear();
  return looks.map(([part, rules]) => ({ part: numberOf(part), rules: Object.entries(rules) }));
}

function keep(page) {
  const looks = takeLooks();
  if (looks.length) tell({ Styled: looks }, page);
}

function keepSoon(page) {
  worn.page = page;
  clearTimeout(worn.pause);
  worn.pause = setTimeout(keepNow, SOON);
}

function keepNow() {
  if (worn.page) keep(worn.page);
  worn.page = null;
}

function change(rules) {
  const { page, part } = chosen, were = standing(part);
  wear(part, rules);
  steady(were);
  settle(page);
  showPill();
  keepSoon(page);
}

function removeChosen() {
  if (writing) stopWriting(false);
  if (!chosen || chosen.kind === 'ground') return;
  keepNow();
  const { page, part } = chosen, number = numberOf(part), were = standing(part);
  part.remove();
  steady(were);
  take(null);
  settle(page);
  tell({ Removed: { part: number, looks: takeLooks() } }, page);
}

function copyChosen() {
  if (writing) stopWriting();
  if (!chosen || chosen.kind === 'ground') return;
  keepNow();
  const { page, part } = chosen, copy = part.cloneNode(true);
  if (!adjusts || isFloating(part)) {
    const was = rectOf(part), [x, y] = shiftOf(part);
    part.after(copy);
    wear(copy, { position: 'absolute', width: pixels(was.wide), 'box-sizing': 'border-box', margin: '0' });
    const now = rectOf(copy);
    shiftTo(copy, x + was.left + BESIDE - now.left, y + was.top + BESIDE - now.top);
  }
  const [look] = takeLooks();
  tell({ Copied: { part: numberOf(part), rules: look ? look.rules : [] } }, page);
}

function stack(isUp) {
  const { part } = chosen, others = [...part.parentElement.children].filter(other => other !== part);
  const levels = others.map(other => parseInt(lookOf(other).zIndex, 10) || 0);
  const level = isUp ? Math.max(0, ...levels) + 1 : Math.min(0, ...levels) - 1;
  const rules = { 'z-index': `${level}` };
  if (lookOf(part).position === 'static') rules.position = 'relative';
  change(rules);
}
