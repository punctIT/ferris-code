const SLACK = 0.6;
let adjusts = false;

const isFloating = part => ['absolute', 'fixed'].includes(lookOf(part).position);
const isAPage = part => ['html', 'body'].includes(part.localName);

function standing(part) {
  const around = part.parentElement;
  if (adjusts || !around || isFloating(part)) return null;
  const others = [...around.children].filter(other =>
    other !== part && other.hasAttribute('data-ferris') && !isInline(other) && other.getClientRects().length);
  return {
    part,
    was: rectOf(part),
    around: isAPage(around) ? null : { part: around, was: rectOf(around) },
    others: others.slice(0, MOST_AROUND).map(other => ({ part: other, was: rectOf(other) })),
  };
}

function steady(were) {
  if (!were) return;
  const { part, around, others } = were;
  if (part.isConnected) makeUpFor(were);
  if (around) holdSize(around);
  for (const other of others) {
    holdSize(other);
    const now = rectOf(other.part), [x, y] = [other.was.left - now.left, other.was.top - now.top];
    if (Math.abs(x) < SLACK && Math.abs(y) < SLACK) continue;
    const [left, top] = shiftOf(other.part);
    shiftTo(other.part, left + x, top + y);
  }
}

function makeUpFor({ part, was, around, others }) {
  const below = others.find(other => other.was.top >= was.top + was.tall - 1 && follows(part, other.part));
  const fault = () => below
    ? rectOf(below.part).top - below.was.top
    : around ? rectOf(around.part).tall - around.was.tall : 0;
  for (let times = 0; times < 2; times += 1) {
    const by = fault();
    if (Math.abs(by) < SLACK) return;
    wear(part, { 'margin-bottom': pixels((parseFloat(lookOf(part).marginBottom) || 0) - by) });
  }
}

const follows = (part, other) => Boolean(part.compareDocumentPosition(other) & 4);

function holdSize({ part, was }) {
  const now = rectOf(part), rules = {};
  if (Math.abs(now.wide - was.wide) > SLACK) roomFor(part, rules, 'width', was.wide);
  if (Math.abs(now.tall - was.tall) > SLACK) roomFor(part, rules, 'height', was.tall);
  if (!Object.keys(rules).length) return;
  rules['box-sizing'] = 'border-box';
  if (isInAFlex(part)) rules.flex = 'none';
  wear(part, rules);
}

const isInAFlex = part => lookOf(part.parentElement).display.includes('flex');

function roomFor(part, rules, name, size) {
  const look = lookOf(part);
  if (parseFloat(look[`min-${name}`]) > size) rules[`min-${name}`] = '0';
  if (parseFloat(look[`max-${name}`]) < size) rules[`max-${name}`] = 'none';
  rules[name] = pixels(size);
}
