"""Build the platform icon family. Run from repo root with pillow and resvg-py."""
from pathlib import Path
from io import BytesIO
from zipfile import ZipFile, ZIP_DEFLATED
from PIL import Image, ImageDraw, ImageFont
from resvg_py import svg_to_bytes

root = Path("assets/icons")
root.mkdir(exist_ok=True)
# Vector outline of the torii and snake in assets/anime-sama-icon.png.
mark = """M57 46Q256 106 454 46L466 114Q385 130 317 138L338 180Q300 170 268 185L257 163L113 445H38L196 138L133 129Q137 89 101 74Q93 73 99 81Q129 99 117 126L47 114Z
M102 79C201 135 3 202 116 273L102 299C-14 228 179 143 102 79Z
M205 292C281 329 150 420 233 420C277 420 293 363 263 327C201 253 242 164 341 194C380 199 387 195 396 223C400 235 420 241 418 258C414 275 372 270 349 249C309 211 272 264 310 305C382 389 325 468 232 466C102 457 215 344 183 323Z
M370 231C369 241 387 252 388 242C388 234 374 222 370 231Z
M323 274L355 273Q370 280 391 283L474 445H400Z"""

def grad(name, colors, direction='x2="0" y2="1"'):
    stops = ''.join(f'<stop offset="{i/(len(colors)-1)}" stop-color="#{c}"/>' for i,c in enumerate(colors))
    return f'<linearGradient id="{name}" {direction}>{stops}</linearGradient>'

def logo(size=360,y=256,color="white"):
    return f'<path transform="translate({256-size/2} {y-size/2}) scale({size/512})" fill="{color}" fill-rule="evenodd" d="{mark}"/>'

def disc(x,y,r,c):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{c}"/>'

def rect(x,y,w,h,r,c):
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{c}"/>'

def wave(color,delta=0):
    return ''.join(f'<path d="M-50 {320+delta+i*3} C150 {80+delta+i*11} 300 {530+delta-i*6} 560 {220+delta+i*4}" stroke="{color}" fill="none" stroke-width="1.5" opacity=".26"/>' for i in range(25))

def keys(color):
    return f'''<g fill="none" stroke="{color}" stroke-width="8" stroke-linejoin="round" transform="translate(0 431)">
    <path d="M127 18L150 -21L173 18Z"/><circle cx="221" r="20"/>
    <path d="M275 -17L309 17M309 -17L275 17M344 -19h38v38h-38Z"/></g>'''

labels = {}
def tile(key,name,bg,art,rounded=0):
    labels[key]=name
    svg = ('<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 512 512"><defs>'
           +grad('bg',bg.split())+grad('metal',['ffffff','b7c5d6','faffff'])
           +grad('ice',['fff','dae9ff','fff'])+grad('sea',['18d7ff','0057de','142177'])
           +grad('dark',['151d34','020416'])+grad('green',['adf341','48b713','117224'])
           +f'<clipPath id="lens"><circle cx="256" cy="256" r="239"/></clipPath><clipPath id="edge">{rect(0,0,512,512,rounded,"white")}</clipPath></defs>'
           +'<g clip-path="url(#edge)">'+rect(0,0,512,512,0,"url(#bg)")+art+'</g></svg>')
    (root/f"{key}.svg").write_text(svg,encoding="utf-8")
    (root/f"{key}.png").write_bytes(svg_to_bytes(svg_string=svg))

tile('ps3','PlayStation 3','374253 090b12 020308',wave('#c2dbff',30)+logo(390,245,'url(#metal)'))
tile('ps4','PlayStation 4','0385ec 0045b5 001653',wave('#67e6ff',10)+logo(368,217)+keys('#a7edff'))
# Curved white faceplates, blue edge lighting and a recessed centre.
tile('ps5','PlayStation 5','182b58 080e23 00020a',
     wave('#447fff',75)+
     '''<g id="plate"><path fill="#154aff" d="M0 0H107Q-5 223 97 512H0Z"/>
     <path fill="#56dfff" d="M0 0H99Q-14 223 89 512H0Z"/>
     <path fill="url(#ice)" d="M0 0H94Q-19 223 84 512H0Z"/></g>
     <use xmlns:xlink="http://www.w3.org/1999/xlink" xlink:href="#plate" transform="translate(512 0) scale(-1 1)"/>'''+
     logo(385,221,'url(#ice)')+keys('#90dfff'))
tile('vita','PS Vita','20216b 090839',disc(256,256,247,'url(#ice)')+disc(256,256,239,'url(#sea)')+'<g clip-path="url(#lens)">'+wave('#4effff',45)+'</g>'+
     '<path fill="white" opacity=".18" d="M45 218Q100 8 300 30Q444 53 478 200Q262 127 45 280Z"/>'+logo(353))
tile('xbox360','Xbox 360','ffffff bbc7ce f5fcff',
     '''<radialGradient id="orb" cx=".38" cy=".22" r=".8">
     <stop stop-color="#b5f62b"/><stop offset=".54" stop-color="#56ab00"/>
     <stop offset="1" stop-color="#09531c"/></radialGradient>
     <path fill="url(#orb)" d="M-20 0Q133 6 256 84Q379 6 532 0
     Q438 94 449 256Q438 418 532 512Q379 506 256 428Q133 506 -20 512
     Q74 418 63 256Q74 94 -20 0Z"/>'''+
     disc(256,256,203,'url(#orb)')+disc(256,256,182,'#103e1740')+
     '<path fill="white" opacity=".17" d="M80 212A182 182 0 0 1 432 212Q256 130 80 212Z"/>'+
     logo(340,261))
tile('switch','Nintendo Switch','fa2442 e60019 ba0019',
     rect(22,76,87,360,43,'#a30020')+rect(403,76,87,360,43,'#a30020')+
     rect(16,68,87,360,43,'#1de6ff')+rect(409,68,87,360,43,'#ff7461')+
     disc(60,162,28,'#152237')+disc(452,334,28,'#152237')+
     disc(60,158,20,'#37465a')+disc(452,330,20,'#37465a')+
     ''.join(disc(x+dx,y+dy,10,'#152237') for x,y in [(60,295),(452,201)]
             for dx,dy in [(0,-24),(24,0),(0,24),(-24,0)])+logo(322))
tile('wiiu','Wii U','13cffa 0093cc 006198',
     rect(49,44,414,424,96,'white')+rect(73,68,366,341,73,'url(#sea)')+disc(394,437,14,'#039aca')+logo(320,238))
# Keep the lower screen and controls distinct at the 48 px SMDH size.
tile('3ds','Nintendo 3DS','ff3c46 b9001f 890014',
     rect(16,16,480,350,34,'#101427')+rect(45,40,422,301,15,'url(#dark)')+
     '<path fill="#223355" d="M45 178V54Q45 40 60 40H452L45 236Z"/>'+
     logo(330,189)+rect(0,359,512,16,0,'#600721')+
     rect(112,389,288,156,22,'#1b1426')+rect(131,406,250,138,9,'url(#sea)')+
     disc(57,439,33,'#770e28')+disc(57,432,26,'#e1e6f4')+
     ''.join(disc(x,y,12,'white') for x,y in [(455,407),(426,436),(484,436),(455,465)]))
tile('windows','Windows','49dafa 0757d8 00298a',
     ''.join(rect(x,y,226,226,9,'#ffffff25') for x in [23,263] for y in [23,263])+
     '<path d="M249 23H23V249M489 23H263V249M249 263H23V489M489 263H263V489" stroke="white" stroke-opacity=".4" stroke-width="4" fill="none"/>'+logo(391),79)
tile('linux','Linux','394255 080d18',disc(220,92,29,'white')+disc(292,92,29,'white')+
     disc(226,99,13,'#0e1221')+disc(286,99,13,'#0e1221')+
     '<path fill="#ffb629" d="M207 140Q256 99 305 140L256 166Z M35 461Q90 399 178 449L167 470H35ZM477 461Q422 399 334 449L345 470H477Z"/>'+logo(319,306),104)
tile('android','Android','102e42 071c2a 00151a',
     '''<path d="M161 112L134 65M351 112L378 65" stroke="#52efab" stroke-width="16" stroke-linecap="round"/>
     <path d="M91 185C116 35 396 35 421 185Z" fill="#52efab"/>'''+
     disc(182,138,13,'#092732')+disc(330,138,13,'#092732')+
     logo(280,318,'url(#ice)'),99)
tile('ios','iOS','8dfaff 3e8eff 6532cf fc689a',
     '''<g transform="rotate(-17 256 256)"><rect x="58" y="58" width="396" height="396" rx="96" fill="white" opacity=".24"/></g>
     <rect x="57" y="57" width="398" height="398" rx="102" fill="url(#sea)" stroke="#d7faff" stroke-width="6"/>
     <path fill="white" opacity=".16" d="M60 295V158Q60 60 158 60H354Q452 60 452 158Q248 160 60 295Z"/>'''+logo(361))

def raster(key, size):
    return Image.open(BytesIO(svg_to_bytes(svg_path=str(root/f"{key}.svg"), width=size,height=size))).convert("RGBA")

for key,size in [('ps4',512),('ps3',320),('ps5',512),('vita',128),('3ds',48),('wiiu',128),('xbox360',128),('linux',256),('windows',256)]:
    icon=raster(key,size)
    if key=='vita':
        icon=icon.convert('RGB').quantize(256)
    if key=='ps3':
        canvas=Image.new('RGBA',(320,176))
        canvas.paste(raster(key,176),(72,0))
        icon=canvas
    icon.save(root/f'{key}-icon.png')
raster('switch',256).convert('RGB').save(root/'switch.jpg',quality=97,subsampling=0)
raster('windows',256).save(root/'windows.ico',sizes=[(s,s) for s in (16,20,24,32,40,48,64,96,128,256)])
for f in Path("ios/Assets.xcassets/AppIcon.appiconset").glob("icon-*.png"):
    raster("ios",int(f.stem.split('-')[1])).convert("RGB").save(f)
for density,size in zip(('mdpi','hdpi','xhdpi','xxhdpi','xxxhdpi'),(48,72,96,144,192)):
    folder=Path("android/app/src/main/res")/f"mipmap-{density}"
    raster("android",size).save(folder/'ic_launcher.png')
    svg=(root/'android.svg').read_text().replace('rx="99"','rx="256"')
    (folder/'ic_launcher_round.png').write_bytes(svg_to_bytes(svg_string=svg,width=size,height=size))

preview=Image.new('RGB',(1080,818),'#0c1120')
draw=ImageDraw.Draw(preview)
font=ImageFont.truetype("assets/Lato-Bold.ttf",21)
for n,(key,label) in enumerate(labels.items()):
    x,y=135+n%4*270,30+n//4*267
    pic=raster(key,196)
    preview.paste(pic,(x-98,y),pic)
    draw.text((x,y+215),label,font=font,fill='white',anchor='mt')
preview.save(root/'preview.png')
Path('dist').mkdir(exist_ok=True)
with ZipFile('dist/Anime-Sama-Icons.zip','w',ZIP_DEFLATED) as z:
    for f in [*root.glob('*.*'),*Path('android/app/src/main/res').glob('mipmap-*/ic_launcher*.png'),*Path('ios/Assets.xcassets/AppIcon.appiconset').glob('*')]:
        z.write(f)
