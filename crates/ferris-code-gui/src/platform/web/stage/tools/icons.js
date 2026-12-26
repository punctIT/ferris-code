const DRAWINGS = {
  Words: 'M5 7V5h14v2M12 5v14M9.5 19h5',
  Box: 'M7 5h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z',
  Computer: 'M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM9 20h6M12 16v4',
  Tablet: 'M7 3h10a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11 18h2',
  Phone: 'M9 3h6a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H9a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1zM11.5 18h1',
  Less: 'M6 12h12',
  More: 'M6 12h12M12 6v12',
  All: 'M4 9V5a1 1 0 0 1 1-1h4M15 4h4a1 1 0 0 1 1 1v4M20 15v4a1 1 0 0 1-1 1h-4M9 20H5a1 1 0 0 1-1-1v-4',
  Try: 'M8 5.5v13l10.5-6.5z',
  Stop: 'M7 7h10v10H7z',
  Bold: 'M8 5h5a3.5 3.5 0 0 1 0 7H8zM8 12h6a3.5 3.5 0 0 1 0 7H8z',
  Left: 'M5 6h14M5 10h8M5 14h14M5 18h8',
  Center: 'M5 6h14M8 10h8M5 14h14M8 18h8',
  Right: 'M5 6h14M11 10h8M5 14h14M11 18h8',
  Corners: 'M5 19v-7a7 7 0 0 1 7-7h7',
  Copy: 'M10 9h8a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1h-8a1 1 0 0 1-1-1v-8a1 1 0 0 1 1-1zM6 15H5V6a1 1 0 0 1 1-1h9v1',
  Ask: 'M5 5h14a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1h-7l-4.5 4V16H5a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1z',
  Adjust: 'M5 5h14v4H5zM5 15h6v4H5zM15 13v6M12.5 16.5L15 19l2.5-2.5',
  Front: 'M9 9h10v10H9zM5 15V6a1 1 0 0 1 1-1h9M12 14h4M14 12v4',
  Back: 'M5 5h10v10H5zM19 9v9a1 1 0 0 1-1 1H9M8 10h4',
  Around: 'M5 5h14v14H5zM9.5 9.5h5v5h-5z',
  Fit: 'M5 5h14v14H5zM8.5 12h7M8.5 12l2-2M8.5 12l2 2M15.5 12l-2-2M15.5 12l-2 2',
  Grip: 'M9.5 7v.01M14.5 7v.01M9.5 12v.01M14.5 12v.01M9.5 17v.01M14.5 17v.01',
  bottom: 'M6 5h12a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM8.5 15.5h7',
  top: 'M6 5h12a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM8.5 8.5h7',
  left: 'M6 5h12a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM8.5 8.5v7',
  right: 'M6 5h12a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zM15.5 8.5v7',
  Hide: 'M4 12s3-5.5 8-5.5S20 12 20 12s-3 5.5-8 5.5S4 12 4 12zM5 19L19 5',
  Tools: 'M5 8h8M17 8h2M5 16h2M11 16h8M15 6v4M9 14v4',
  Remove: 'M5 7h14M10 7V5h4v2M7 7l1 12h8l1-12M10.5 10.5v5M13.5 10.5v5',
};

function draws(button, icon) {
  button.innerHTML = `<svg viewBox="0 0 24 24"><path d="${DRAWINGS[icon]}"/></svg>`;
}

function newButton(icon, tip, press) {
  const button = document.createElement('button');
  button.type = 'button';
  button.tabIndex = -1;
  button.dataset.tip = tip;
  button.setAttribute('aria-label', tip);
  if (icon) draws(button, icon);
  button.addEventListener('click', press);
  return button;
}

function newGroup(...parts) {
  const group = document.createElement('span');
  group.className = 'group';
  group.append(...parts);
  return group;
}
