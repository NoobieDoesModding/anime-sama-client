"""Regenerate the small, offline landscape thumbnails with rsvg-convert."""
import json
import random
import subprocess
import shutil
from pathlib import Path

OUT = Path(__file__).resolve().parents[1] / "assets" / "themes"
PALETTES = json.loads((OUT / "palettes.json").read_text(encoding="utf-8"))
# Sky, horizon, mountain, light, sun. Palette IDs are stored on device.
SKIES = {
    1: ("6664ed", "ffc9bb", "5142ba", "baaaff", "edff96"),
    2: ("131137", "7972cb", "292363", "625cc6", "ebebff"),
    3: ("cf294c", "ffc4ac", "89304b", "ed7782", "fff0bf"),
    4: ("f789ad", "ffdcba", "ac3871", "f7839d", "fff5ce"),
    5: ("5cbba3", "fff3b4", "277661", "9fd190", "fff5bf"),
    6: ("582674", "ff894f", "722555", "db5471", "ffdb7e"),
    7: ("072952", "5aebc4", "0e4860", "228993", "d2fff5"),
}


def scene(p):
    i = p["id"]
    sky, horizon, mountain, light, sun = SKIES.get(i, tuple(
        p[key][1:] for key in ("hero", "accent" if p["dark"] else "background", "hero",
                               "panel" if p["dark"] else "accent", "glow")
    ))
    dark = p["hero"] if i != 3 else "#123e3d"
    rng = random.Random(i)
    stars = ""
    if p["dark"] or i == 3:
        for _ in range(52):
            x, y = rng.randrange(288), rng.randrange(96)
            stars += f'<circle cx="{x}" cy="{y}" r="{rng.uniform(.5, 2 if i == 3 else 1):.2f}" fill="white" opacity=".8"/>'
    return f"""
    <defs>
      <linearGradient id="sky{i}" x2="0" y2="1">
        <stop stop-color="#{sky}"/><stop offset=".76" stop-color="#{horizon}"/>
      </linearGradient>
    </defs>
    <rect width="288" height="144" fill="url(#sky{i})"/>
    {stars}
    <g fill="#{sun}">
      <circle cx="185" cy="58" r="44" opacity=".12"/>
      <circle cx="185" cy="58" r="35" opacity=".24"/>
      <circle cx="185" cy="58" r="28"/>
    </g>
    <path fill="#fff" opacity=".43" d="M0 39h48l28 3H0M244 55h44v5l-93-2zM144 32l-43-2 17-2h48z"/>
    <path fill="#{light}" d="M0 70l35 18 42-9 61 19 80-17 19-9 51 9v63H0"/>
    <path fill="#{mountain}" d="M25 121Q89 88 122 50l13-1q33 32 107 57v38H25"/>
    <path fill="#{light}" d="M135 49q33 32 107 57l-49-2-45-24 6 10-26-33"/>
    <path fill="#fff" opacity=".92" d="M97 75l25-25 13-1 26 21-19-7 4 9-16-12-9 10 2-8-10 9 2-6"/>
    <path fill="#{horizon}" d="M0 101h288v43H0"/>
    <path fill="#{light}" d="M0 104h141l-58 4 132 3-89 4 162 7v22H0"/>
    <path fill="{dark}" opacity=".72" d="M288 78q-17 1-41 12l-18 2-38 12h97M0 81l25 4 26 10 40 6H0"/>
    <g fill="{dark}">
      <path d="M0 89l41 18 20 1 36 13 32 6 61 6 42-14 56-23v48H0"/>
      <path d="M23 39q40 8 80 0l-5 8-69 1zM31 56h64v4H31zM58 46h9v12h-9zM42 46h6l-2 72H35zM77 46h6l7 72H79z"/>
      <path d="M261 53l-11 25h5l-13 18h8l-16 21h54l-14-21h7l-14-18h5zM229 86l-9 17h4l-11 18h31l-10-18h4z"/>
    </g>
    <path fill="none" stroke="{dark}" stroke-width="2" d="M197 27q6 0 9 4 1-5 7-7m8 15q5-1 7 2 2-4 6-5"/>
    """


scenes = {p["id"]: scene(p) for p in PALETTES}
scenes[0] = scenes[1] + '<clipPath id="night"><path d="M166 0H288V144H122Z"/></clipPath>' + \
    f'<g clip-path="url(#night)">{scenes[2]}</g>'
for key, content in scenes.items():
    svg = f'<svg xmlns="http://www.w3.org/2000/svg" width="288" height="144">{content}</svg>'
    path = OUT / f"theme{key}@3x.png"
    if shutil.which("rsvg-convert"):
        subprocess.run(["rsvg-convert", "-o", path], input=svg.encode(), check=True)
    else:
        import resvg_py
        path.write_bytes(resvg_py.svg_to_bytes(svg_string=svg))
