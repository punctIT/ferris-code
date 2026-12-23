const byId = id => document.getElementById(id);
const tell = (said, page = null) => chrome.webview.postMessage({ page, said });
const root = document.documentElement, board = byId('board');
const calmly = matchMedia('(prefers-reduced-motion: reduce)');
const LEAST = 0.04, MOST = 3, EDGE = 24, NAME = 26, FLIGHT = 280;
const view = { x: 0, y: 0, z: 0.25 };
let aim = 'all', flight = 0, moved = 0, telling = 0, told = 0;

const within = zoom => Math.min(MOST, Math.max(LEAST, zoom));

function place() {
  const { x, y, z } = view;
  board.style.transform = `translate(${x}px, ${y}px) scale(${z})`;
  board.style.setProperty('--thin', 1 / z);
  let step = 40 * z;
  while (step < 16) step *= 2;
  while (step > 44) step /= 2;
  root.style.backgroundSize = `${step}px ${step}px`;
  root.style.backgroundPosition = `${x}px ${y}px`;
  draw();
  if (!telling) telling = setTimeout(tellZoom, 80);
}

function tellZoom() {
  telling = 0;
  const zoom = Math.round(view.z * 100) / 100;
  if (zoom !== told) tell({ Zoomed: told = zoom });
}

function moving() {
  board.classList.add('moving');
  clearTimeout(moved);
  moved = setTimeout(() => board.classList.remove('moving'), 160);
}

function stand(to) {
  cancelAnimationFrame(flight);
  flight = 0;
  Object.assign(view, to);
  place();
}

function zoomAt(zoom, x, y) {
  const z = within(zoom), by = z / view.z;
  aim = null;
  moving();
  stand({ x: x - (x - view.x) * by, y: y - (y - view.y) * by, z });
}

function fly(to) {
  if (!to) return;
  if (calmly.matches || document.hidden) return stand(to);
  cancelAnimationFrame(flight);
  const from = { ...view }, start = performance.now();
  const middle = at => [(innerWidth / 2 - at.x) / at.z, (innerHeight / 2 - at.y) / at.z];
  const [a, b] = [middle(from), middle(to)];
  const step = now => {
    const part = Math.min(1, Math.max(0, now - start) / FLIGHT), eased = 1 - (1 - part) ** 3;
    if (part === 1) return stand(to);
    const z = from.z * (to.z / from.z) ** eased;
    const [x, y] = [0, 1].map(side => a[side] + (b[side] - a[side]) * eased);
    Object.assign(view, { x: innerWidth / 2 - x * z, y: innerHeight / 2 - y * z, z });
    moving();
    place();
    flight = requestAnimationFrame(step);
  };
  flight = requestAnimationFrame(step);
}

function goal() {
  const page = pages.get(aim), box = page ? boxOf(page) : aroundAll();
  if (!box) return null;
  const wide = innerWidth - 2 * EDGE, tall = innerHeight - 1.5 * EDGE - NAME;
  const across = Math.min(1, wide / box.wide), down = tall / box.tall;
  const reads = page && !isLive(page) && down < across * 0.6;
  const z = within(reads ? across : Math.min(across, down));
  const free = Math.max(0, tall - box.tall * z);
  return {
    x: (innerWidth - box.wide * z) / 2 - box.left * z,
    y: EDGE / 2 + NAME + free / 2 - box.top * z,
    z,
  };
}

function follow() {
  if (aim === null) return place();
  const to = goal();
  if (!to) return place();
  if (flight) fly(to);
  else stand(to);
}

function goTo(where) {
  aim = where;
  fly(goal());
}
