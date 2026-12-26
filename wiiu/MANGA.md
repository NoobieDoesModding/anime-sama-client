# Console manga reader

Open **Ma liste → Mangas**. The first screen lists recent updates. Use the
normal search button here or in a chapter list to search MangaDex. Confirm
a chapter to read. Left/right and shoulder buttons turn pages. Confirm toggles
page fit and full width. Up/down scroll, Search toggles the toolbar and Back
returns to the chapter list. Touch the edges to turn pages on Switch, Vita and
the Wii U GamePad. The 3DS uses the touch screen for controls.

The reader keeps one last-read chapter and page in `manga.bin` in the same
directory as favourites. It needs network access to resume. It does not store
page images on disk. It requests safe-rated titles, French and English
translations, and skips external chapters. Some results may have no readable
translations. The decoder accepts JPEG and PNG. Smaller consoles request the
compressed version first. Downloads are limited to 8 MiB per image and decoded
images to 12 megapixels (3 megapixels on 3DS).

## Parser and dependencies

The console implementation in `manga.c` uses Jansson and the existing network
worker. Its MangaDex request profile in `kotatsu.h` is extracted from
[Kotatsu Parsers Redo](https://github.com/Kotatsu-Redo/kotatsu-parsers-redo/blob/df7873874d7cd28e4a7e3142ac2c930afdbd4bab/src/main/kotlin/org/koitharu/kotatsu/parsers/site/all/MangaDexParser.kt)
(GPL-3.0, see `Kotatsu-GPL-3.0.txt`). Run `python scripts/kotatsu-mangadex.py`
from the project root to regenerate it. The script also accepts a local copy
of the pinned Kotlin file. The native implementation sets forcePort443 to
true and pages chapter feeds sequentially. There is no JVM, intermediary
server, or support for the other Kotatsu providers.

[stb_image 2.30](https://github.com/nothings/stb/blob/f0569113c93ad095470c54bf34a17b36646bbbb5/stb_image.h)
is included under the terms at the end of `stb_image.h`.
