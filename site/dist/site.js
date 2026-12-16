const appearance = document.querySelector('#appearance');
const themeButtons = [...appearance.querySelectorAll('[data-theme]')];

function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  for (const button of themeButtons) {
    button.setAttribute('aria-pressed', String(button.dataset.theme === theme));
  }
}

try {
  const savedTheme = localStorage.getItem('anime-sama-theme');
  if (themeButtons.some(button => button.dataset.theme === savedTheme)) applyTheme(savedTheme);
} catch {
  // Le site reste utilisable quand le stockage est bloqué.
}

for (const button of themeButtons) {
  button.addEventListener('click', () => {
    applyTheme(button.dataset.theme);
    try {
      localStorage.setItem('anime-sama-theme', button.dataset.theme);
    } catch {
      // Le thème reste appliqué pour la page courante.
    }
  });
}
appearance.hidden = false;

const illustrations = [
  ['dandadan-19.jpg', 'Dan Da Dan'],
  ['frieren-37.jpg', 'Frieren'],
  ['jujutsu-kaisen-56.jpg', 'Jujutsu Kaisen'],
  ['spy-family-46.jpg', 'Spy × Family'],
  ['howl005.jpg', 'Le Château ambulant'],
  ['chihiro045.jpg', 'Le Voyage de Chihiro'],
  ['mononoke049.jpg', 'Princesse Mononoké'],
  ['majo044.jpg', 'Kiki la petite sorcière']
];
const heroImage = document.querySelector('#hero-image');
const heroCaption = document.querySelector('#hero-caption');
const heroControls = document.querySelector('#hero-controls');
let illustrationIndex = 0;

for (const button of heroControls.querySelectorAll('[data-hero-step]')) {
  button.addEventListener('click', () => {
    illustrationIndex = (illustrationIndex + Number(button.dataset.heroStep) + illustrations.length) % illustrations.length;
    const [file, title] = illustrations[illustrationIndex];
    heroImage.src = 'assets/' + file;
    heroCaption.textContent = title;
  });
}
heroControls.hidden = false;

const lightbox = document.querySelector('#lightbox');
const shots = [...document.querySelectorAll('[data-shot]')];
const enlargedShot = lightbox.querySelector('img');
const shotCaption = document.querySelector('#shot-caption');
let shotIndex = 0;
let openedFrom;

function showShot(index) {
  shotIndex = (index + shots.length) % shots.length;
  const shot = shots[shotIndex];
  enlargedShot.src = shot.href;
  enlargedShot.alt = shot.querySelector('img')?.alt ?? shot.dataset.shot;
  shotCaption.textContent = shot.dataset.shot;
}

if (typeof lightbox.showModal === 'function') {
  shots.forEach((shot, index) => {
    shot.setAttribute('aria-haspopup', 'dialog');
    shot.addEventListener('click', event => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      openedFrom = shot;
      showShot(index);
      lightbox.showModal();
    });
  });
}

for (const button of lightbox.querySelectorAll('[data-shot-step]')) {
  button.addEventListener('click', () => showShot(shotIndex + Number(button.dataset.shotStep)));
}

lightbox.addEventListener('keydown', event => {
  if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
    event.preventDefault();
    showShot(shotIndex + (event.key === 'ArrowLeft' ? -1 : 1));
  }
});

lightbox.addEventListener('click', event => {
  if (event.target !== lightbox) return;
  const { left, right, top, bottom } = lightbox.getBoundingClientRect();
  if (event.clientX < left || event.clientX > right || event.clientY < top || event.clientY > bottom) {
    lightbox.close();
  }
});

lightbox.addEventListener('close', () => openedFrom?.focus());
