const GAP = 80, ROW_GAP = 180, NEAR = 260, MOST_OF_THE_BOARD = 0.6;
let pages = new Map(), focus = null, live = null;

const isLive = page => live !== null && live.page === page;
const isNear = page => page.frame !== null && page.wide * view.z >= NEAR;
const isEntered = page => isNear(page) && (page === focus || page.wide * view.z >= MOST_OF_THE_BOARD * innerWidth);
const tallOf = page => isLive(page) ? page.screen : page.tall;
const boxOf = page => ({ left: page.x, top: page.y, wide: page.wide, tall: tallOf(page) });

function isWhole(page) {
  const { left, top, wide, tall } = boxOf(page), { x, y, z } = view;
  const fits = (from, size, room) => from >= 0 && from + size <= room;
  return fits(x + left * z, wide * z, innerWidth) && fits(y + top * z, tall * z, innerHeight);
}

function aroundAll() {
  if (!pages.size) return null;
  const all = [...pages.values()].map(boxOf);
  const left = Math.min(...all.map(box => box.left)), top = Math.min(...all.map(box => box.top));
  const right = Math.max(...all.map(box => box.left + box.wide));
  const bottom = Math.max(...all.map(box => box.top + box.tall));
  return { left, top, wide: right - left, tall: bottom - top };
}

function create(path) {
  const [body, name, words, cover] = ['page', 'name', 'words', 'cover'].map(kind => {
    const box = document.createElement('div');
    box.className = kind;
    return box;
  });
  name.append(words);
  body.append(cover, name);
  board.append(body);
  const page = {
    path, body, name, words, cover, edition: 0, at: null, x: 0, y: 0, wide: 1280, tall: 800, screen: 800,
    frame: null, next: null, scroll: [0, 0], isWanted: false,
  };
  body.page = page;
  return page;
}

function setPages(spots) {
  const now = new Map();
  for (const { page: path, name, at } of spots) {
    const page = pages.get(path) || create(path);
    page.words.textContent = name;
    if (!hand || hand.page !== page) page.at = at || page.at;
    now.set(path, page);
  }
  for (const [path, page] of pages) if (!now.has(path)) drop(page);
  pages = now;
  arrange();
}

function drop(page) {
  if (isLive(page)) live = null;
  forget(page);
  page.body.remove();
}

function arrange() {
  const all = [...pages.values()], fixed = all.filter(page => page.at);
  const inARow = Math.max(2, Math.ceil(Math.sqrt(all.length)));
  const start = fixed.length ? Math.max(...fixed.map(page => page.at[0] + page.wide)) + GAP : 0;
  let x = start, y = fixed.length ? Math.min(...fixed.map(page => page.at[1])) : 0, deep = 0, count = 0;
  for (const page of all) {
    if (page.at) {
      [page.x, page.y] = page.at;
    } else {
      if (count === inARow) {
        [x, y, deep, count] = [start, y + deep + ROW_GAP, 0, 0];
      }
      [page.x, page.y] = [x, y];
      x += page.wide + GAP;
      deep = Math.max(deep, tallOf(page));
      count += 1;
    }
    lay(page);
  }
  follow();
}

function lay(page) {
  const { style } = page.body;
  style.left = `${page.x}px`;
  style.top = `${page.y}px`;
  style.width = `${page.wide}px`;
  style.height = `${tallOf(page)}px`;
}

function fixAll() {
  for (const page of pages.values()) {
    if (page.at) continue;
    page.at = [Math.round(page.x), Math.round(page.y)];
    tell({ Moved: page.at }, page);
  }
}

function setFocus(page) {
  focus = page || null;
  for (const known of pages.values()) known.body.classList.toggle('focused', known === focus);
  showScreens();
}

function lookAt(page) {
  if (page === focus) return;
  setFocus(page);
  tell('Focused', page);
}
