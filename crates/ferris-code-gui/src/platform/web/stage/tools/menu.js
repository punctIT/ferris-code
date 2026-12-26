const menu = byId('menu');
let opened = null;

function newRow(row) {
  if (!row) return document.createElement('hr');
  const { icon, label, keys = '', press, stays = false, isOn, swatch } = row;
  const button = newButton(icon, label, () => {
    if (!stays) closeMenu();
    press(button);
    if (stays && opened) fillMenu();
  });
  delete button.dataset.tip;
  if (swatch) {
    button.className = isClear(swatch) ? 'fill clear' : 'fill';
    button.style.setProperty('--shown', swatch);
  }
  const words = document.createElement('span'), side = document.createElement('kbd');
  words.textContent = label;
  side.textContent = isOn ? '✓' : keys;
  button.append(words, side);
  return button;
}

function fillMenu() {
  menu.replaceChildren(...opened.rows().map(newRow));
}

function openMenu(rows, x, y) {
  closeColours();
  opened = { rows };
  fillMenu();
  menu.hidden = false;
  menu.style.visibility = '';
  const { offsetWidth: wide, offsetHeight: tall } = menu;
  menu.style.left = `${between(x, [8, Math.max(8, innerWidth - wide - 8)])}px`;
  menu.style.top = `${between(y, [8, Math.max(8, innerHeight - tall - 8)])}px`;
  draw();
}

function closeMenu() {
  if (!opened) return;
  opened = null;
  menu.hidden = true;
  closeColours();
  draw();
}

const rowsOfAPart = () => {
  const { page, part, kind } = chosen, look = lookOf(part), isText = canWrite(part);
  const around = part.parentElement, hasAround = around.hasAttribute('data-ferris') && !isGround(page, around);
  const words = [
    { icon: 'Words', label: 'Write', keys: 'Enter', press: () => write(page, part) },
    { swatch: look.color, label: 'Text colour', stays: true, press: () => pickColour('color', menu) },
  ];
  const letters = [
    { icon: 'More', label: 'Larger text', stays: true, press: () => resizeLetters(lettersNow() + LETTERS_BY) },
    { icon: 'Less', label: 'Smaller text', stays: true, press: () => resizeLetters(lettersNow() - LETTERS_BY) },
    { icon: 'Bold', label: 'Bold', stays: true, isOn: isBold(), press: turnBold },
    { icon: 'Center', label: 'Left, middle or right', stays: true, press: turnSide },
  ];
  return [
    ...isText ? words : [],
    ...kind === 'picture' ? [] : [
      { swatch: look.backgroundColor, label: 'Fill', stays: true, press: () => pickColour('background', menu) },
    ],
    ...isText ? letters : [],
    ...kind === 'words' ? [] : [{ icon: 'Corners', label: 'Round the corners', stays: true, press: turnCorners }],
    null,
    { icon: 'Front', label: 'To the front', keys: ']', press: () => stack(true) },
    { icon: 'Back', label: 'To the back', keys: '[', press: () => stack(false) },
    ...hasAround ? [{ icon: 'Around', label: 'Choose what is around it', press: () => choose(page, around) }] : [],
    null,
    { icon: 'Copy', label: 'Copy', keys: 'Ctrl D', press: copyChosen },
    { icon: 'Ask', label: 'Tell the agent about it', press: askAbout },
    { icon: 'Remove', label: 'Delete', keys: 'Del', press: removeChosen },
  ];
};

const rowsOfAPage = (page, at) => () => [
  { icon: 'Words', label: 'Add text here', press: () => add(newWords, page, at) },
  { icon: 'Box', label: 'Add a box here', press: () => add(newBox, page, at) },
  ...chosen ? [{
    swatch: lookOf(chosen.part).backgroundColor, label: 'Colour of the page', stays: true,
    press: () => pickColour('background', menu),
  }] : [],
  null,
  { icon: 'Fit', label: 'Show this page', press: () => goTo(page.path) },
  { icon: 'Try', label: 'Try it', press: () => tell('Tried', page) },
  null,
  adjustsRow(),
];

const rowsOfTheBoard = () => [
  { icon: 'All', label: 'Show all pages', keys: '0', press: () => goTo('all') },
  adjustsRow(),
  null,
  ...rowsOfTheBar(),
];

function menuAt(page, { clientX: x, clientY: y }) {
  if (tool === 'Try' || !page) return openMenu(rowsOfTheBoard, x, y);
  const part = isNear(page) ? partAt(page, x, y) : null;
  lookAt(page);
  choose(page, isNear(page) && (!part || isGround(page, part)) ? groundOf(page, part) : part);
  const at = onBoard(x, y).map((where, side) => Math.round(where - [page.x, page.y][side]));
  openMenu(part && !isGround(page, part) ? rowsOfAPart : rowsOfAPage(page, at), x, y);
}
