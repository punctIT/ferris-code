const LETTERS_BY = 2, ROUNDINGS = [0, 8, 16, 28, 999], FROM_THE_PART = 12;
const pill = byId('pill'), letters = document.createElement('input');

const ink = newButton(null, 'Text colour', () => pickColour('color', ink));
const fill = newButton(null, 'Fill', () => pickColour('background', fill));
const bold = newButton('Bold', 'Bold', turnBold);
const sides = newButton('Left', 'Left, middle or right', turnSide);
const corners = newButton('Corners', 'Round the corners', turnCorners);
const forWords = newGroup(
  newButton('Less', 'Smaller text', () => resizeLetters(lettersNow() - LETTERS_BY)),
  letters,
  newButton('More', 'Larger text', () => resizeLetters(lettersNow() + LETTERS_BY)),
  bold,
  sides,
);
const onPart = newGroup(
  newButton('Copy', 'Copy', copyChosen),
  newButton('Ask', 'Tell the agent about it', askAbout),
  newButton('Remove', 'Delete', removeChosen),
);
const away = onPart.lastChild, twice = onPart.firstChild;
ink.className = 'ink';
fill.className = 'fill';
letters.inputMode = 'numeric';
letters.setAttribute('aria-label', 'Text size');
pill.append(newGroup(ink, fill, corners), forWords, onPart);

const lettersNow = () => Math.round(parseFloat(lookOf(chosen.part).fontSize));
const isBold = () => parseFloat(lookOf(chosen.part).fontWeight) >= 600;
const sideNow = () => ({ start: 'left', end: 'right' })[lookOf(chosen.part).textAlign] || lookOf(chosen.part).textAlign;
const resizeLetters = size => change({ 'font-size': pixels(between(size || lettersNow(), LETTERS)) });

function turnBold() {
  change({ 'font-weight': isBold() ? '400' : '700' });
}

function turnSide() {
  const all = ['left', 'center', 'right'], now = all.indexOf(sideNow());
  change({ 'text-align': all[(now + 1) % 3] });
}

function turnCorners() {
  const now = parseFloat(lookOf(chosen.part).borderTopLeftRadius) || 0;
  change({ 'border-radius': pixels(ROUNDINGS.find(round => round > now) ?? 0) });
}

function askAbout() {
  keepNow();
  tell({ Asked: numberOf(chosen.part) }, chosen.page);
}

letters.addEventListener('change', () => resizeLetters(parseFloat(letters.value)));
letters.addEventListener('keydown', event => {
  event.stopPropagation();
  if (event.key === 'Enter' || event.key === 'Escape') letters.blur();
});

function showPill() {
  pill.hidden = !chosen;
  if (!chosen) return closeColours();
  const { part, kind } = chosen, look = lookOf(part), isText = canWrite(part);
  ink.hidden = forWords.hidden = !isText;
  fill.hidden = kind === 'picture';
  corners.hidden = kind === 'words' || kind === 'ground';
  twice.hidden = away.hidden = kind === 'ground';
  ink.style.setProperty('--shown', look.color);
  fill.style.setProperty('--shown', look.backgroundColor);
  fill.classList.toggle('clear', isClear(look.backgroundColor));
  if (document.activeElement !== letters) letters.value = lettersNow();
  bold.classList.toggle('on', isBold());
  const side = sideNow();
  draws(sides, side === 'center' ? 'Center' : side === 'right' ? 'Right' : 'Left');
}

function placePill(on) {
  const isBusy = opened !== null || (hand !== null && hand.job !== null);
  pill.classList.toggle('away', !on || isBusy);
  if (!on || isBusy) return;
  const wide = pill.offsetWidth, tall = pill.offsetHeight, lowest = innerHeight - Math.max(8, roomOf('bottom')) - tall;
  const above = on.top - tall - FROM_THE_PART, below = on.top + on.tall + FROM_THE_PART;
  const highest = Math.max(8, roomOf('top'));
  const top = above >= highest ? above : below <= lowest ? below : highest;
  const left = on.left + on.wide / 2 - wide / 2;
  pill.style.left = `${Math.round(between(left, [8, Math.max(8, innerWidth - wide - 8)]))}px`;
  pill.style.top = `${Math.round(between(top, [highest, Math.max(highest, lowest)]))}px`;
  placeColours();
}
