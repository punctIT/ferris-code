((most) => {
  const key = Symbol.for("ferris-code");
  const known = (window[key] ??= { ids: new WeakMap(), items: [], names: [], next: null });
  const encoder = new TextEncoder();
  const PRESSED = ["button", "menuitem", "tab", "option", "combobox", "treeitem", "slider"];
  const CHECKED = ["checkbox", "radio", "switch", "menuitemcheckbox", "menuitemradio"];
  const WRITTEN = ["textbox", "searchbox"];
  const LONGEST_NAME = 120;
  const MOST_NODES = 20000;

  const plain = (text) => text.replace(/\[/g, "(").replace(/\]/g, ")");
  const tidy = (text) => plain(text).replace(/\s+/g, " ").trim();
  const cut = (text) => {
    const letters = [...text];
    return letters.length > LONGEST_NAME ? letters.slice(0, LONGEST_NAME).join("") + "…" : text;
  };

  const isSecret = (el) =>
    ["password", "file"].includes(el.type) ||
    /(^|\s)(cc-|one-time-code|current-password|new-password)/.test(el.autocomplete ?? "") ||
    /passw|cvv|cvc|card.?num|iban|one.?time|\botp\b/i.test(`${el.name ?? ""} ${el.id ?? ""}`);

  const kindOf = (el, style, parent) => {
    const tag = el.localName;
    const role = el.getAttribute("role");
    if (tag === "input") {
      if (el.type === "hidden") return null;
      if (el.type === "checkbox" || el.type === "radio") return "check";
      return ["button", "submit", "reset", "image"].includes(el.type) ? "press" : "field";
    }
    if (tag === "textarea" || WRITTEN.includes(role)) return "field";
    if (el.isContentEditable && !el.parentElement?.isContentEditable) return "field";
    if (tag === "select") return "choice";
    if (tag === "video" || tag === "audio") return tag;
    if (CHECKED.includes(role)) return "check";
    if (tag === "button" || tag === "summary" || PRESSED.includes(role)) return "press";
    if ((tag === "a" && el.href) || role === "link") return "press";
    const looksPressed = el.hasAttribute("onclick") || (style.cursor === "pointer" && parent !== "pointer");
    const holdsOthers = () => el.querySelector("a[href],button,input,select,textarea,[role=button],[role=link]");
    return looksPressed && !holdsOthers() ? "press" : null;
  };

  const labelOf = (label) => {
    const words = [];
    const texts = document.createTreeWalker(label, NodeFilter.SHOW_TEXT);
    while (texts.nextNode()) {
      const text = texts.currentNode;
      if (!text.parentElement.closest("select,textarea,button,script,style")) words.push(text.data);
    }
    return words.join(" ");
  };

  const nameOf = (el, kind) => {
    const root = el.getRootNode();
    const labelled = (el.getAttribute("aria-labelledby") ?? "").split(/\s+/).filter(Boolean);
    const named = labelled.map((id) => root.getElementById?.(id)?.textContent ?? "").join(" ");
    const label = el.labels?.[0] ? labelOf(el.labels[0]) : "";
    const said = el.getAttribute("aria-label");
    const own = kind === "press" ? (el.localName === "input" ? el.value || el.alt : el.innerText) : "";
    const picture = kind === "press" ? el.querySelector("img[alt]:not([alt=''])")?.alt : "";
    const inside = kind === "press" ? el.querySelector("[aria-label]")?.getAttribute("aria-label") : "";
    const words = [own, said, named, label, el.placeholder, el.title, picture, inside];
    return cut(tidy(words.find((word) => word && word.trim()) ?? ""));
  };

  const clock = (seconds) => {
    if (!Number.isFinite(seconds)) return "live";
    const whole = Math.floor(seconds);
    const minutes = Math.floor(whole / 60);
    const pad = (number) => String(number).padStart(2, "0");
    const hours = Math.floor(minutes / 60);
    return hours ? `${hours}:${pad(minutes % 60)}:${pad(whole % 60)}` : `${minutes}:${pad(whole % 60)}`;
  };

  const stateOf = (el, kind) => {
    const off = el.disabled || el.getAttribute("aria-disabled") === "true" ? ", off" : "";
    if (kind === "check") {
      const on = el.checked ?? el.getAttribute("aria-checked") === "true";
      return ` ${on ? "checked" : "unchecked"}${off}`;
    }
    if (kind === "field") return `${isSecret(el) ? " secret" : ""} field${off}`;
    if (kind === "choice") return ` choice${off}`;
    if (kind === "video" || kind === "audio") return ` ${kind}`;
    const chosen = ["aria-selected", "aria-pressed", "aria-current"].some((name) => {
      const value = el.getAttribute(name);
      return value && value !== "false";
    });
    return chosen ? ` chosen${off}` : off;
  };

  const valueOf = (el, kind) => {
    if (kind === "field" && !isSecret(el)) {
      const value = cut(tidy(el.value ?? el.innerText ?? ""));
      return value ? `: “${value}”` : "";
    }
    if (kind === "choice") return `: “${cut(tidy(el.selectedOptions[0]?.label ?? ""))}”`;
    if (kind === "video" || kind === "audio") {
      const state = el.ended ? "ended" : el.paused ? "paused" : "playing";
      return `${state}, ${clock(el.currentTime)} of ${clock(el.duration)}`;
    }
    return "";
  };

  const numberOf = (el, name) => {
    let id = known.ids.get(el);
    if (!id) {
      id = known.items.push(new WeakRef(el));
      known.ids.set(el, id);
    }
    known.names[id - 1] = name;
    return id;
  };

  const lines = [];
  const items = [];
  let line = null;
  let above = 0;
  let bytes = 0;
  let nodes = 0;
  let next = null;

  const flush = () => {
    const text = line?.text.replace(/\s+/g, " ").trim();
    const el = line?.el;
    line = null;
    if (!text || next || lines.at(-1) === text) return;
    if (el.getBoundingClientRect().bottom <= 0) {
      above += 1;
      return;
    }
    bytes += encoder.encode(text).length + 1;
    if (bytes > most && lines.length) {
      next = el;
      return;
    }
    lines.push(text);
  };

  const add = (text, el) => {
    if (!text.trim() && !line) return;
    line ??= { text: "", el };
    line.text += text;
  };

  const given = new Set();
  const show = (el, kind) => {
    const name = nameOf(el, kind);
    const link = el.localName === "a" ? el.href : null;
    if (link && (!name || given.has(`${link} ${name}`))) return;
    if (link) given.add(`${link} ${name}`);
    const value = valueOf(el, kind);
    const words = kind === "video" || kind === "audio" ? value : name + value;
    const number = numberOf(el, name);
    items.push({ number, name, is_secret: kind === "field" && isSecret(el) });
    add(` [${number}${stateOf(el, kind)}] ${words} `, el);
  };

  const isUnseen = (el, style, kind) => {
    if (style.display === "none" || el.getAttribute("aria-hidden") === "true") return true;
    if (style.opacity === "0" && kind !== "check") return true;
    const box = el.getBoundingClientRect();
    const isTiny = box.width <= 1 && box.height <= 1 && style.overflow !== "visible";
    return (isTiny && kind !== "check") || (box.width > 0 && box.right + scrollX <= 0);
  };

  const childrenOf = (el) => {
    if (el.shadowRoot) return el.shadowRoot.childNodes;
    if (el.localName === "slot") {
      const given = el.assignedNodes({ flatten: true });
      if (given.length) return given;
    }
    return el.childNodes;
  };

  const LEFT_OUT = ["script", "style", "noscript", "template", "svg", "canvas", "head", "object", "embed"];

  const walk = (node, isShown, isTold, cursor) => {
    if (next || (nodes += 1) > MOST_NODES) return;
    if (node.nodeType === Node.TEXT_NODE) {
      if (isShown && !isTold) add(plain(node.data).replace(/\s+/g, " "), node.parentElement ?? node.getRootNode().host);
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE || LEFT_OUT.includes(node.localName)) return;
    const tag = node.localName;
    if (tag === "br") return flush();
    const style = getComputedStyle(node);
    const kind = kindOf(node, style, cursor);
    if (isUnseen(node, style, kind)) return;
    const visible = style.visibility === "visible";
    const isBlock = !/^(inline|contents|ruby)/.test(style.display);
    if (isBlock) flush();
    if (kind && visible) {
      show(node, kind);
    } else if (tag === "iframe") {
      const box = node.getBoundingClientRect();
      if (visible && box.width > 60 && box.height > 40) {
        add(` (frame: ${tidy(node.title || node.name || "another page")}) `, node);
      }
    } else if (tag === "img") {
      if (visible && node.alt && node.width > 80) add(` (picture: ${cut(tidy(node.alt))}) `, node);
    } else {
      if (/^h[1-4]$/.test(tag)) add(`${"#".repeat(Number(tag[1]))} `, node);
      const tells = tag === "label" && node.control && node.control.type !== "hidden";
      for (const child of childrenOf(node)) walk(child, visible, isTold || tells, style.cursor);
    }
    if (isBlock) flush();
  };

  if (document.body) walk(document.body, true, false, "auto");
  flush();
  known.next = next;
  return { text: lines.join("\n"), items, above, goes_on: next !== null || nodes > MOST_NODES };
})
