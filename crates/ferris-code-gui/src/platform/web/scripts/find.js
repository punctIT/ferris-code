((on, writes) => {
  const known = window[Symbol.for("ferris-code")];
  const target = known?.items[on - 1]?.deref();
  if (!target?.isConnected) return { trouble: "Gone" };
  if (target.disabled || target.getAttribute("aria-disabled") === "true") return { trouble: "Off" };

  const boxOf = (el) => [...el.getClientRects()].find((box) => box.width > 1 && box.height > 1);
  const spot = boxOf(target) && getComputedStyle(target).opacity !== "0" ? target : target.labels?.[0] ?? target;
  let box = boxOf(spot);
  if (!box) return { trouble: "Hidden" };
  const isOnScreen = () => {
    const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
    return x > 0 && y > 0 && x < innerWidth && y < innerHeight;
  };
  if (!isOnScreen()) {
    spot.scrollIntoView({ block: "center", inline: "nearest", behavior: "instant" });
    box = boxOf(spot);
  }
  if (!box || !isOnScreen()) return { trouble: "Hidden" };

  const x = box.left + box.width / 2;
  const y = box.top + box.height / 2;
  let hit = document.elementFromPoint(x, y);
  while (hit?.shadowRoot) {
    const deeper = hit.shadowRoot.elementFromPoint(x, y);
    if (!deeper || deeper === hit) break;
    hit = deeper;
  }
  const leadsTo = (from, to) => {
    for (let el = from; el; el = el.parentNode ?? el.host) if (el === to) return true;
    return false;
  };
  const isMedia = ["video", "audio"].includes(target.localName);
  const isCovered = !hit || !(leadsTo(hit, spot) || leadsTo(spot, hit) || isMedia);
  if (isCovered) return { trouble: "Covered" };
  const isSelect = target.localName === "select";
  if (isSelect && !writes) {
    return { trouble: "Choice", choices: [...target.options].slice(0, 40).map((option) => option.label.trim()) };
  }
  if (writes && !("value" in target) && !target.isContentEditable) return { trouble: "NoField" };
  const isWhole = ["date", "time", "datetime-local", "month", "week", "range", "color"].includes(target.type);
  return { x, y, by_script: writes && (isSelect || isWhole) };
})
