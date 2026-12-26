const percent = document.createElement('output');
const screenKind = width => width < 600 ? 'Phone' : width < 1000 ? 'Tablet' : 'Computer';

const screens = [
  ['Computer', 'As on a computer'],
  ['Tablet', 'As on a tablet'],
  ['Phone', 'As on a phone'],
].map(([screen, tip]) => {
  const button = newButton(screen, tip, () => focus && tell({ Fitted: screen }, focus));
  button.dataset.screen = screen;
  return button;
});

const tryIt = newButton('Try', 'Try it', () => tell(tool === 'Try' ? 'Stopped' : 'Tried', focus));
const adjusting = newButton('Adjust', '', () => arrangeTools({ adjusts: !adjusts }));
const adding = newGroup(
  newButton('Words', 'Add text', () => add(newWords)),
  newButton('Box', 'Add a box', () => add(newBox)),
  adjusting,
);
const screensGroup = newGroup(...screens);

bar.append(
  grip,
  adding,
  screensGroup,
  newGroup(
    newButton('Less', 'Zoom out', () => zoomBy(1 / 1.3)),
    percent,
    newButton('More', 'Zoom in', () => zoomBy(1.3)),
    newButton('All', 'Show all pages', () => goTo('all')),
  ),
  newGroup(tryIt),
);

function showZoom() {
  percent.value = `${Math.round(view.z * 100)}%`;
}

function showScreens() {
  screensGroup.classList.toggle('off', !focus);
  const kind = focus && screenKind(focus.wide);
  for (const button of screens) button.classList.toggle('on', button.dataset.screen === kind);
}

function showTool() {
  const isTried = tool === 'Try';
  draws(tryIt, isTried ? 'Stop' : 'Try');
  tryIt.dataset.tip = isTried ? 'Back to the board' : 'Try it';
  tryIt.classList.toggle('on', isTried);
  adding.hidden = isTried;
}

const newWords = ([x, y]) =>
  `<p style="position: absolute; left: ${x}px; top: ${y}px; margin: 0; font-size: 28px">Text</p>`;

function newBox([x, y], page) {
  const [fill = '#8fa3bf'] = coloursOf(page).filter(isVivid);
  return `<div style="position: absolute; left: ${x}px; top: ${y}px; width: 200px; height: 120px; `
    + `background: ${fill}; border-radius: 12px"></div>`;
}

function middleOf(page) {
  if (!isNear(page)) return [page.wide / 2, page.screen / 3];
  const [left, top] = onBoard(0, 0), [right, bottom] = onBoard(innerWidth, innerHeight);
  const inside = (from, to, size) => (Math.min(size, Math.max(0, from)) + Math.min(size, Math.max(0, to))) / 2;
  return [inside(left - page.x, right - page.x, page.wide), inside(top - page.y, bottom - page.y, page.tall)];
}

function add(make, page = focus || [...pages.values()].find(isNear) || pages.values().next().value, at = null) {
  if (!page || !page.frame) return;
  if (writing) stopWriting();
  const place = at || middleOf(page).map(Math.round);
  lookAt(page);
  if (!isNear(page)) goTo(page.path);
  page.isWanted = make === newWords;
  tell({ Added: make(place, page) }, page);
}
