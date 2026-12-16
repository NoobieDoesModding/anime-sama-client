"""Bake the project's Lato, Bebas Neue and logo into alpha masks for OSScreen."""
import sys
from PIL import Image, ImageDraw, ImageFont


def array(values):
    return ",".join(map(str, values))


for name, path in [("", "Lato-Bold"), ("display_", "bebas/BebasNeue-Regular")]:
    font = ImageFont.truetype(f"assets/{path}.ttf", 28, layout_engine=ImageFont.Layout.BASIC)
    print(f"static const unsigned char {name}advance[] = {{")
    print(array(round(font.getlength(chr(i))) if i >= 32 else 0 for i in range(256)))
    print("};")
    print(f"static const unsigned char {name}glyph[256][36][32] = {{")
    for i in range(32, 256):
        mask = Image.new("L", (32, 36))
        ImageDraw.Draw(mask).text((1, 0), chr(i), font=font, fill=255)
        print(f"[{i}]={{")
        for y in range(36):
            print("{", array(mask.crop((0, y, 32, y+1)).tobytes()), "},")
        print("},")
    print("};")
icon = Image.open("assets/anime-sama-icon.png").convert("RGBA")
print("static const unsigned char logo[] = {")
print(array(icon.resize((64,64)).getchannel("A").tobytes()))
print("};")
tile = Image.new("RGBA", (128, 128), "#493de2")
tile.alpha_composite(icon.resize((102, 102)), (13, 13))
if len(sys.argv) > 2:
    tile.resize((48, 48), Image.Resampling.LANCZOS).save(sys.argv[1])
elif len(sys.argv) > 1:
    # LiveArea uses indexed PNGs for homebrew icons.
    tile.quantize(colors=256).save(sys.argv[1])
else:
    tile.save("target/wiiu/icon.png")
