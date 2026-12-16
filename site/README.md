# Site de présentation du client Anime-Sama

Le site est servi par GitHub Pages à partir de `site/dist/`. Pour le prévisualiser, ouvrez [dist/index.html](dist/index.html) ou lancez ce serveur depuis la racine du dépôt.

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory site/dist
```

Ouvrez ensuite [l’aperçu local](http://127.0.0.1:8765/). Le site fonctionne avec des ressources locales et sans compilation. Le dossier `dist/` à la racine du dépôt contient les exécutables de l’application.

## Mettre à jour la page

- Lors d’une publication, vérifiez les fichiers sur [GitHub Releases](https://github.com/NoobieDoesModding/anime-sama-client/releases), puis actualisez le lien de la bannière, les liens de téléchargement et les prérequis dans [dist/index.html](dist/index.html).
- Les captures d’écran, le logo et les polices proviennent de `assets/` à la racine du dépôt. Les licences de Lato et Bebas Neue sont incluses dans [dist/assets/fonts/](dist/assets/fonts/). L’icône Linux vient de [Devicon](https://github.com/devicons/devicon/blob/master/icons/linux/linux-original.svg), sous [licence MIT](dist/assets/devicon-LICENSE.txt).
- Le thème choisi est enregistré dans le navigateur sous la clé `anime-sama-theme`.

## Crédits des illustrations

Les huit illustrations de la bannière proviennent des sites officiels des séries et du Studio Ghibli. Les fichiers JPEG sont conservés dans `dist/assets/`. Le cadrage s’adapte à la largeur de l’écran. Les flèches permettent de changer d’illustration.

| Série ou film | Image originale | Crédits |
| --- | --- | --- |
| [Frieren · saison 2, épisode 37](https://frieren-anime.jp/story/2nd/ep37/) | [frieren-37.jpg](https://frieren-anime.jp/wp-content/uploads/2026/03/2-2.jpg) | © 山田鐘人・アベツカサ／小学館／「葬送のフリーレン」製作委員会 |
| [Jujutsu Kaisen · saison 3, épisode 56](https://jujutsukaisen.jp/episodes/) | [jujutsu-kaisen-56.jpg](https://jujutsukaisen.jp/images/episodes/56-1.jpg) | © 芥見下々／集英社・呪術廻戦製作委員会 |
| [Dan Da Dan · saison 2, épisode 19](https://anime-dandadan.com/story/19-2/) | [dandadan-19.jpg](https://anime-dandadan.com/wp/wp-content/uploads/2025/08/19_6.jpg) | © 龍幸伸／集英社・ダンダダン製作委員会 |
| [Spy × Family · saison 3, épisode 46](https://spy-family.net/tvseries/episodes/episode46.php) | [spy-family-46.jpg](https://spy-family.net/tvseries/assets/img/episodes/episode46_4.jpg) | © 遠藤達哉／集英社・SPY×FAMILY製作委員会 |
| [Le Château ambulant](https://www.ghibli.jp/works/howl/) | [howl005.jpg](https://www.ghibli.jp/gallery/howl005.jpg) | © 2004 Diana Wynne Jones/Hayao Miyazaki/Studio Ghibli, NDDMT |
| [Le Voyage de Chihiro](https://www.ghibli.jp/works/chihiro/) | [chihiro045.jpg](https://www.ghibli.jp/gallery/chihiro045.jpg) | © 2001 Hayao Miyazaki/Studio Ghibli, NDDTM |
| [Princesse Mononoké](https://www.ghibli.jp/works/mononoke/) | [mononoke049.jpg](https://www.ghibli.jp/gallery/mononoke049.jpg) | © 1997 Hayao Miyazaki/Studio Ghibli, ND |
| [Kiki la petite sorcière](https://www.ghibli.jp/works/majo/) | [majo044.jpg](https://www.ghibli.jp/gallery/majo044.jpg) | © 1989 Eiko Kadono/Hayao Miyazaki/Studio Ghibli, N |
