const byId = id => document.getElementById(id);
const root = document.documentElement, board = byId('board');
const calmly = matchMedia('(prefers-reduced-motion: reduce)');
const LEAST = 0.04, MOST = 4, EDGE = 24, NAME = 32, BAR = 66, FLIGHT = 280, GLIDE = 45;
const view = { x: 0, y: 0, z: 0.25 };
let aim = 'all', flight = 0, moved = 0, glide = null;

const tell = (said, page = null) =>
  chrome.webview.postMessage({ page: page && page.path, edition: page && page.edition, said });
const within = zoom => Math.min(MOST, Math.max(LEAST, zoom));
const isStill = () => calmly.matches || document.hidden;
const onBoard = (x, y) => [(x - view.x) / view.z, (y - view.y) / view.z];

function place() {
  const { x, y, z } = view;
  board.style.transform = `translate(${x}px, ${y}px) scale(${z})`;
  board.style.setProperty('--thin', 1 / z);
  let step = 32 * z;
  while (step < 18) step *= 2;
  while (step > 40) step /= 2;
  root.style.backgroundSize = `${step}px ${step}px`;
  root.style.backgroundPosition = `${x}px ${y}px`;
  draw();
  showZoom();
}

function moving() {
  board.classList.add('moving');
  clearTimeout(moved);
  moved = setTimeout(() => board.classList.remove('moving'), 160);
}

function land() {
  cancelAnimationFrame(flight);
  flight = 0;
  glide = null;
}

function stand(to) {
  land();
  Object.assign(view, to);
  place();
}

function scaled(zoom, x, y) {
  const z = within(zoom), by = z / view.z;
  return { x: x - (x - view.x) * by, y: y - (y - view.y) * by, z };
}

function zoomTo(zoom, x, y) {
  aim = null;
  moving();
  if (isStill()) return stand(scaled(zoom, x, y));
  const goal = { z: within(zoom), x, y };
  if (glide) return Object.assign(glide, goal);
  land();
  glide = goal;
  let last = performance.now();
  const step = now => {
    const left = glide.z / view.z, part = 1 - Math.exp((last - now) / GLIDE);
    last = now;
    moving();
    const isThere = Math.abs(left - 1) < 0.002;
    Object.assign(view, scaled(isThere ? glide.z : view.z * left ** part, glide.x, glide.y));
    if (isThere) glide = null;
    else flight = requestAnimationFrame(step);
    place();
  };
  flight = requestAnimationFrame(step);
}

function fly(to) {
  if (!to) return;
  if (isStill()) return stand(to);
  land();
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
  const [west, east, north, south] = ['left', 'right', 'top', 'bottom'].map(side => roomOf(side) || EDGE);
  const wide = innerWidth - west - east, tall = innerHeight - north / 2 - roomOf('top') / 2 - NAME - south;
  const across = Math.min(1, wide / box.wide), down = tall / box.tall;
  const reads = page && !isLive(page) && down < across * 0.6;
  const z = within(reads ? across : Math.min(across, down));
  const free = Math.max(0, tall - box.tall * z);
  return {
    x: west + (wide - box.wide * z) / 2 - box.left * z,
    y: north / 2 + roomOf('top') / 2 + NAME + free / 2 - box.top * z,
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

function push(x, y) {
  aim = null;
  fly({ x: view.x + x, y: view.y + y, z: view.z });
}

function zoomBy(by) {
  aim = null;
  fly(scaled(view.z * by, innerWidth / 2, innerHeight / 2));
}
