const TALLEST = 8000;
const QUIET = '*,*::before,*::after{transition:none!important}[contenteditable]{outline:none!important;cursor:text!important}';
const screenOf = width => width < 600 ? 844 : width < 1000 ? 1100 : 800;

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

function quieten(frame) {
  const page = frame.contentDocument, style = page.createElement('style');
  style.textContent = QUIET;
  page.documentElement.append(style);
  calm(frame);
}

function measure(page) {
  const { frame } = page, { documentElement, body } = frame.contentDocument;
  frame.style.height = `${page.screen}px`;
  const tall = Math.max(page.screen, documentElement.scrollHeight, body ? body.scrollHeight : 0);
  page.tall = Math.min(TALLEST, tall);
  frame.style.height = `${page.tall}px`;
}

function settle(page) {
  aim = null;
  calm(page.frame);
  measure(page);
  lay(page);
  draw();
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

function show(page, { html, width, part, edition }) {
  page.wide = width;
  page.screen = screenOf(width);
  if (page.next) page.next.remove();
  const frame = page.next = newFrame(page, 'still', 'allow-same-origin', page.screen);
  frame.setAttribute('scrolling', 'no');
  frame.tabIndex = -1;
  frame.addEventListener('load', () => {
    if (page.next !== frame) return;
    forget(page);
    if (page.frame) page.frame.remove();
    [page.frame, page.next, page.edition] = [frame, null, edition];
    quieten(frame);
    measure(page);
    frame.style.visibility = '';
    if (part !== null) take(page, find(page, part));
    arrange();
    if (page === focus) showScreens();
    if (page.isWanted && chosen && canWrite(chosen.part)) write(page, chosen.part);
    page.isWanted = false;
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
