const MOST_COLOURS = 14, MOST_PARTS = 600;
const colours = byId('colours'), brush = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
const [swatches, field, dot, hue, code] = ['div', 'div', 'i', 'input', 'input'].map(kind => document.createElement(kind));
let picking = null, shade = { hue: 0, much: 0, bright: 0 };

swatches.className = 'swatches';
field.className = 'field';
hue.className = 'hue';
Object.assign(hue, { type: 'range', min: 0, max: 360 });
code.className = 'code';
code.spellcheck = false;
code.setAttribute('aria-label', 'Colour');
hue.setAttribute('aria-label', 'Hue');
field.append(dot);
colours.append(swatches, field, hue, code);

function channels(written) {
  brush.clearRect(0, 0, 1, 1);
  brush.fillStyle = '#000';
  brush.fillStyle = written;
  brush.fillRect(0, 0, 1, 1);
  return [...brush.getImageData(0, 0, 1, 1).data];
}

const hexOf = parts => `#${parts.slice(0, 3).map(part => Math.round(part).toString(16).padStart(2, '0')).join('')}`;

function isVivid(hex) {
  const parts = channels(hex).slice(0, 3);
  return Math.max(...parts) - Math.min(...parts) > 60;
}

function coloursOf(page) {
  const seen = new Map(), parts = [...page.frame.contentDocument.querySelectorAll('[data-ferris]')];
  for (const part of parts.slice(0, MOST_PARTS)) {
    const look = lookOf(part);
    for (const written of [look.color, look.backgroundColor]) {
      if (!isClear(written)) seen.set(written, (seen.get(written) || 0) + 1);
    }
  }
  const often = [...seen].sort((one, other) => other[1] - one[1]).map(([written]) => hexOf(channels(written)));
  return [...new Set(often)];
}

function toShade([r, g, b]) {
  const most = Math.max(r, g, b), span = most - Math.min(r, g, b);
  const turn = !span ? 0 : most === r ? (g - b) / span : most === g ? 2 + (b - r) / span : 4 + (r - g) / span;
  return { hue: span ? (turn * 60 + 360) % 360 : shade.hue, much: most ? span / most : 0, bright: most / 255 };
}

function toHex({ hue: turn, much, bright }) {
  const part = from => {
    const at = (from + turn / 60) % 6;
    return 255 * bright * (1 - much * Math.max(0, Math.min(at, 4 - at, 1)));
  };
  return hexOf([part(5), part(3), part(1)]);
}

function pickColour(rule, from) {
  if (picking && picking.rule === rule) return closeColours();
  picking = { rule, from };
  const look = lookOf(chosen.part), written = rule === 'color' ? look.color : look.backgroundColor;
  const own = coloursOf(chosen.page), all = [...new Set([...own, '#ffffff', '#111111'])].slice(0, MOST_COLOURS);
  swatches.replaceChildren(...all.map(colour => newSwatch(colour)));
  if (rule === 'background') swatches.append(newSwatch('transparent'));
  shade = toShade(channels(isClear(written) ? '#ffffff' : written));
  colours.hidden = false;
  showShade();
  placeColours();
}

function newSwatch(colour) {
  const swatch = newButton(null, colour === 'transparent' ? 'None' : colour, () => {
    change({ [picking.rule]: colour });
    if (colour !== 'transparent') shade = toShade(channels(colour));
    showShade();
  });
  swatch.className = colour === 'transparent' ? 'fill clear' : 'fill';
  swatch.style.setProperty('--shown', colour);
  return swatch;
}

function showShade() {
  field.style.setProperty('--hue', `hsl(${shade.hue} 100% 50%)`);
  dot.style.left = `${shade.much * 100}%`;
  dot.style.top = `${(1 - shade.bright) * 100}%`;
  hue.value = shade.hue;
  if (document.activeElement !== code) code.value = toHex(shade);
}

function useShade(next) {
  Object.assign(shade, next);
  showShade();
  change({ [picking.rule]: toHex(shade) });
}

function closeColours() {
  picking = null;
  colours.hidden = true;
}

function placeColours() {
  if (!picking) return;
  const on = picking.from.getBoundingClientRect(), wide = colours.offsetWidth, tall = colours.offsetHeight;
  if (picking.from === menu) return placeByTheMenu(on, wide, tall);
  const below = on.bottom + 10, top = below + tall <= innerHeight - 8 ? below : on.top - tall - 10;
  colours.style.left = `${between(on.left - 12, [8, Math.max(8, innerWidth - wide - 8)])}px`;
  colours.style.top = `${Math.max(8, top)}px`;
}

function placeByTheMenu(on, wide, tall) {
  if (!opened) return;
  const right = on.right + 6, left = on.left - wide - 6;
  const hasRoom = right + wide <= innerWidth - 8 || left >= 8;
  menu.style.visibility = hasRoom ? '' : 'hidden';
  const at = !hasRoom ? on.left : right + wide <= innerWidth - 8 ? right : left;
  colours.style.left = `${between(at, [8, Math.max(8, innerWidth - wide - 8)])}px`;
  colours.style.top = `${between(on.top, [8, Math.max(8, innerHeight - tall - 8)])}px`;
}

function inField(event) {
  const { left, top, width, height } = field.getBoundingClientRect();
  const part = (at, from, size) => between((at - from) / size, [0, 1]);
  useShade({ much: part(event.clientX, left, width), bright: 1 - part(event.clientY, top, height) });
}

field.addEventListener('pointerdown', event => {
  field.setPointerCapture(event.pointerId);
  inField(event);
});
field.addEventListener('pointermove', event => field.hasPointerCapture(event.pointerId) && inField(event));
hue.addEventListener('input', () => useShade({ hue: Number(hue.value) }));
code.addEventListener('keydown', event => {
  event.stopPropagation();
  if (event.key === 'Enter' || event.key === 'Escape') code.blur();
});
code.addEventListener('change', () => {
  const written = code.value.trim().replace(/^#?/, '#');
  if (/^#([0-9a-f]{3}|[0-9a-f]{6})$/i.test(written)) useShade(toShade(channels(written)));
  showShade();
});
