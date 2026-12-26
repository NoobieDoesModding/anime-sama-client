"""Build a self-contained, interactive preview from the shipped theme assets."""
import base64
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
assets = root / "assets/themes"
themes = json.loads((assets / "palettes.json").read_text(encoding="utf8"))
for p in themes:
    png = assets / f'theme{p["id"]}@3x.png'
    p["art"] = "data:image/png;base64," + base64.b64encode(png.read_bytes()).decode()

html = """<!doctype html><html lang="fr"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Anime-Sama · Apparence</title>
<style>
*{box-sizing:border-box}body{margin:0;background:var(--background);color:var(--ink);
font:16px system-ui;transition:background .18s}main{max-width:1100px;margin:auto;padding:0 4vw 5rem}
header{display:flex;align-items:center;justify-content:space-between;padding:1rem 0}
header b{font-size:1.25rem}small{color:var(--muted)}section{position:sticky;top:0;
background:var(--background);padding:10px 0;z-index:1}
article{display:flex;align-items:center;border-radius:22px;overflow:hidden;
background:var(--hero);color:white;min-height:145px}article div{padding:3%;flex:1}
article img{width:50%;object-fit:cover;align-self:stretch}
h1{font-size:clamp(21px,4vw,48px);margin:0}p{margin:.4em 0 1.5em}
mark{background:var(--glow);color:#151525;font-weight:bold;border-radius:10px;padding:.5em 1em}
nav{display:flex;gap:12px;padding:12px;background:var(--surface);border-radius:16px;margin-top:8px;
align-items:center;flex-wrap:wrap}nav b{color:var(--accent);background:var(--panel);padding:6px 12px;border-radius:8px}
#grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(190px,42%),1fr));gap:14px}
button{font:inherit;text-align:left;background:var(--surface);color:var(--ink);border:0;
border-radius:16px;padding:10px;cursor:pointer}button img{width:100%;border-radius:10px}
button strong{display:block;margin:6px 0}i{display:inline-block;width:20%;height:8px}
button[aria-pressed=true],button:focus-visible,button:hover{outline:3px solid var(--ring);outline-offset:2px}
@media(max-width:550px){body{font-size:13px}article img{width:41%}nav{gap:7px}article div{padding:6%}}
@media(prefers-reduced-motion:reduce){body{transition:none}}
</style><main><header><b>Anime-Sama</b><small>Galerie interactive · 32 thèmes</small></header>
<section><article><div aria-live="polite"><h1></h1><p></p><mark>▶ Reprendre</mark></div>
<img alt=""></article><nav><b>Accueil</b> Catalogue　 Ma liste　 Hors ligne</nav></section>
<h2>Choisir une ambiance</h2><div id="grid"></div></main>
<script>
const palettes=DATA, grid=document.querySelector('#grid');
function paint(el,p){for(const [k,v] of Object.entries(p))if(/^#[0-9a-f]{6}$/i.test(v))el.style.setProperty('--'+k,v)}
function show(p){
 paint(document.body,p); document.body.style.setProperty('--ring',p.accent);
 document.querySelector('h1').textContent=p.name; document.querySelector('p').textContent=p.hint;
 document.querySelector('article img').src=p.art;
 for(const b of grid.children)b.setAttribute('aria-pressed',String(b.value==p.id));
}
for(const p of palettes){
 const b=document.createElement('button'); paint(b,p); b.value=p.id;
 const image=new Image();image.src=p.art;image.alt='';b.append(image);
 const name=document.createElement('strong');name.textContent=p.name;b.append(name);
 for(const key of ['hero','panel','accent','glow','ink']){
  const swatch=document.createElement('i');swatch.style.background=p[key];b.append(swatch)}
 b.onclick=()=>show(p);grid.append(b);
}
show(palettes.find(p=>p.id===8));
</script></html>"""
(root / "dist").mkdir(exist_ok=True)
(root / "dist/Themes.html").write_text(html.replace("DATA", json.dumps(themes)), encoding="utf8")
