const themeButtons = document.querySelectorAll('#themes [data-theme]');
function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  for (const button of themeButtons) {
    button.setAttribute('aria-pressed', button.dataset.theme === theme);
  }
}

let initialTheme = 'indigo';
try {
  const saved = localStorage.getItem('anime-sama-theme');
  if (Array.from(themeButtons).some(button => button.dataset.theme === saved)) initialTheme = saved;
} catch { /* Le stockage peut être bloqué pour les fichiers locaux. */ }
applyTheme(initialTheme);
for (const button of themeButtons) {
  button.addEventListener('click', () => {
    applyTheme(button.dataset.theme);
    try { localStorage.setItem('anime-sama-theme', button.dataset.theme); } catch {}
  });
}

for (const dialog of document.querySelectorAll('dialog')) {
  const close = document.querySelector('#dismiss').content.firstElementChild.cloneNode(true);
  dialog.prepend(close);
  close.addEventListener('click', () => dialog.close());
  dialog.addEventListener('click', event => {
    if (event.target !== dialog) return;
    const rect = dialog.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX > rect.right ||
        event.clientY < rect.top || event.clientY > rect.bottom) dialog.close();
  });
}

for (const button of document.querySelectorAll('[data-dialog]')) {
  button.setAttribute('aria-haspopup', 'dialog');
  button.addEventListener('click', () => {
    document.getElementById(button.dataset.dialog).showModal();
  });
}

const gallery = document.querySelector('.gallery');
const slides = Array.from(gallery.children);
const viewer = document.querySelector('#lightbox');
const expandedImage = viewer.querySelector('img');
let current = 0;

function showSlide(index) {
  current = (index + slides.length) % slides.length;
  const image = slides[current].querySelector('img');
  expandedImage.src = image.src;
  expandedImage.alt = image.alt;
  document.querySelector('#caption').textContent = slides[current].textContent;
}

slides.forEach((slide, index) => {
  slide.addEventListener('click', () => {
    showSlide(index);
    viewer.showModal();
  });
});

function moveGallery(direction) {
  const step = slides[1].offsetLeft - slides[0].offsetLeft;
  const end = gallery.scrollWidth - gallery.clientWidth;
  let left = (Math.round(gallery.scrollLeft / step) + direction) * step;
  if (direction > 0 && gallery.scrollLeft >= end - 1) left = 0;
  if (direction < 0 && gallery.scrollLeft <= 1) left = end;
  gallery.scrollTo({
    left,
    behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth'
  });
}
for (const control of document.querySelectorAll('[data-shift]')) {
  control.addEventListener('click', () => {
    const direction = Number(control.dataset.shift);
    if (viewer.open) showSlide(current + direction);
    else moveGallery(direction);
  });
}
viewer.addEventListener('keydown', event => {
  if (event.key === 'ArrowRight') showSlide(current + 1);
  if (event.key === 'ArrowLeft') showSlide(current - 1);
});

const links = Array.from(document.querySelectorAll('nav a'));
const sections = links.map(link => document.querySelector(link.hash));
function markSection() {
  const atEnd = window.scrollY + window.innerHeight >= document.documentElement.scrollHeight - 2;
  const padding = parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop);
  const target = sections.findLastIndex(section => section.getBoundingClientRect().top <= padding + 20);
  let index = Math.max(0, target);
  // Plusieurs liens peuvent aboutir au même défilement en bas de page.
  if (atEnd) {
    const requested = links.findIndex(link => link.hash === location.hash);
    if (requested >= 0 && sections[requested].getBoundingClientRect().top >= padding - 2) {
      index = requested;
    } else if (window.scrollY > 0) {
      index = sections.length - 1;
    }
  }
  for (const [i, link] of links.entries()) {
    if (i === index) link.setAttribute('aria-current', 'location');
    else link.removeAttribute('aria-current');
  }
}
window.addEventListener('scroll', markSection, {passive: true});
window.addEventListener('hashchange', markSection);
window.addEventListener('resize', markSection);
markSection();
