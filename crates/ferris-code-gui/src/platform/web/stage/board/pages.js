const GAP = 80, ROW_GAP = 180, TALLEST = 8000;
const screenOf = width => width < 600 ? 844 : width < 1000 ? 1100 : 800;
let pages = new Map(), focus = null, live = null;

const isLive = page => live !== null && live.page === page;
const tallOf = page => isLive(page) ? page.screen : page.tall;
const boxOf = page => ({ left: page.x, top: page.y, wide: page.wide, tall: tallOf(page) });

function aroundAll() {
  if (!pages.size) return null;
  const all = [...pages.values()].map(boxOf);
  const left = Math.min(...all.map(box => box.left)), top = Math.min(...all.map(box => box.top));
  const right = Math.max(...all.map(box => box.left + box.wide));
  const bottom = Math.max(...all.map(box => box.top + box.tall));
  return { left, top, wide: right - left, tall: bottom - top };
}

function create(path) {
  const body = document.createElement('div'), name = document.createElement('div'), cover = document.createElement('div');
  body.className = 'page';
  name.className = 'name';
  cover.className = 'cover';
  body.append(cover, name);
  board.append(body);
  const page = { path, body, name, at: null, x: 0, y: 0, wide: 1280, tall: 800, screen: 800, frame: null, next: null, scroll: [0, 0] };
  body.page = page;
  return page;
}

function setPages(spots) {
  const now = new Map();
  for (const { page: path, name, at } of spots) {
    const page = pages.get(path) || create(path);
    page.name.textContent = name;
    if (!hand || hand.page !== page) page.at = at || page.at;
    now.set(path, page);
  }
  for (const [path, page] of pages) if (!now.has(path)) drop(page);
  pages = now;
  arrange();
}

function drop(page) {
  if (isLive(page)) live = null;
  if (chosen && chosen.page === page) take(null);
  if (near && near.page === page) near = null;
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
    tell({ Moved: page.at }, page.path);
  }
}

function setFocus(page) {
  focus = page || null;
  for (const known of pages.values()) known.body.classList.toggle('focused', known === focus);
}

const inPixels = (css, screen) =>
  css.replace(/(\d*\.?\d+)[sld]?vh\b/g, (_, share) => `${share * screen / 100}px`);

const solid = (html, screen) => html.replace(
  /<style\b[^]*?<\/style|\sstyle\s*=\s*(?:"[^"]*"|'[^']*')/gi,
  css => inPixels(css, screen),
);

function calm(frame) {
  for (const motion of frame.contentDocument.getAnimations()) {
    try {
      motion.finish();
    } catch {
      motion.pause();
    }
  }
}

function measure(page) {
  const { frame } = page, { documentElement, body } = frame.contentDocument;
  frame.style.height = `${page.screen}px`;
  const tall = Math.max(page.screen, documentElement.scrollHeight, body ? body.scrollHeight : 0);
  page.tall = Math.min(TALLEST, tall);
  frame.style.height = `${page.tall}px`;
}

function newFrame(page, kind, rights, tall) {
  const frame = document.createElement('iframe');
  frame.className = kind;
  frame.setAttribute('sandbox', rights);
  frame.style.width = `${page.wide}px`;
  frame.style.height = `${tall}px`;
  frame.style.visibility = 'hidden';
  return frame;
}

function show(page, { html, width, part }) {
  page.wide = width;
  page.screen = screenOf(width);
  if (page.next) page.next.remove();
  const frame = page.next = newFrame(page, 'still', 'allow-same-origin', page.screen);
  frame.setAttribute('scrolling', 'no');
  frame.tabIndex = -1;
  if (chosen && chosen.page === page) take(null);
  if (near && near.page === page) near = null;
  frame.addEventListener('load', () => {
    if (page.next !== frame) return;
    if (page.frame) page.frame.remove();
    [page.frame, page.next] = [frame, null];
    calm(frame);
    measure(page);
    if (part !== null) take(page, find(page, part));
    frame.style.visibility = '';
    arrange();
  });
  frame.srcdoc = solid(html, page.screen);
  page.body.prepend(frame);
}

function run(page, html) {
  const old = isLive(page) ? live.frame : null;
  if (!old) stop();
  const frame = newFrame(page, 'used', 'allow-scripts allow-forms', page.screen);
  live = { page, frame };
  let since = 0, tries = 0, returning = false, isShown = false;
  frame.addEventListener('load', () => {
    if (!isLive(page) || live.frame !== frame) return;
    const quick = performance.now() - since < 1500;
    since = performance.now();
    if (isShown && !returning) {
      tries = quick ? tries + 1 : 1;
      returning = tries < 4;
      if (returning) frame.srcdoc = html;
      return;
    }
    returning = false;
    isShown = true;
    if (old) old.remove();
    frame.style.visibility = '';
    page.body.classList.add('live');
    frame.contentWindow.postMessage({ scroll: page.scroll }, '*');
    frame.focus();
  });
  frame.srcdoc = html;
  page.body.append(frame);
  arrange();
}

function stop() {
  if (!live) return;
  const { page } = live;
  live = null;
  for (const frame of page.body.querySelectorAll('.used')) frame.remove();
  page.body.classList.remove('live');
  arrange();
}
