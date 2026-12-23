((on, text) => {
  const target = window[Symbol.for("ferris-code")]?.items[on - 1]?.deref();
  if (!target?.isConnected) return { trouble: "Gone" };
  const isSecret =
    ["password", "file"].includes(target.type) ||
    /(^|\s)(cc-|one-time-code|current-password|new-password)/.test(target.autocomplete ?? "");
  if (isSecret) return { trouble: "Secret" };
  const tell = () => {
    target.dispatchEvent(new Event("input", { bubbles: true }));
    target.dispatchEvent(new Event("change", { bubbles: true }));
  };
  if (target.localName === "select") {
    const wanted = text.trim().toLowerCase();
    const options = [...target.options];
    const labelled = (test) => options.find((option) => test(option.label.trim().toLowerCase()));
    const option = labelled((label) => label === wanted) ?? labelled((label) => label.includes(wanted));
    if (!option) return { trouble: "Choice", choices: options.slice(0, 40).map((option) => option.label.trim()) };
    target.value = option.value;
    tell();
    return { is_done: true };
  }
  target.focus();
  const isWhole = ["date", "time", "datetime-local", "month", "week", "range", "color"].includes(target.type);
  if (isWhole) {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(target, text);
    tell();
    return target.value === text ? { is_done: true } : { trouble: "Choice", choices: [] };
  }
  if (typeof target.select === "function") {
    target.select();
  } else {
    getSelection().selectAllChildren(target);
  }
  return { is_done: false };
})
