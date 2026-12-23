const orders = {
  Pages: setPages,
  Hold: hold,
  Zoom: zoom,
  Focus: (_, page) => setFocus(page),
};

const ofAPage = {
  Show: (order, page) => show(page, order),
  GoTo: (_, page) => goTo(page.path),
  Try: (html, page) => run(page, html),
  Choose: (part, page) => page.frame && choose(page, part === null ? null : find(page, part)),
  Restyle: (order, page) => restyle(page, order),
  Reword: (text, page) => reword(page, text),
};

chrome.webview.addEventListener('message', ({ data: { page, order } }) => {
  const [name, what] = typeof order === 'string' ? [order] : Object.entries(order)[0];
  const at = pages.get(page);
  if (orders[name]) orders[name](what, at);
  else if (at) ofAPage[name](what, at);
});

addEventListener('message', ({ source, data }) => {
  if (!live || source !== live.frame.contentWindow || !data) return;
  if (Array.isArray(data.scroll)) live.page.scroll = data.scroll.slice(0, 2).map(at => Number(at) || 0);
  if (typeof data.go === 'string') tell({ Went: data.go.slice(0, 300) }, live.page.path);
});

place();
tell('Ready');
