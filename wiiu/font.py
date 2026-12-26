"""Bake the project's Lato, Bebas Neue and logo into alpha masks for OSScreen."""
import sys
from PIL import Image, ImageDraw, ImageFont


def array(values):
    return ",".join(map(str, values))


scale = 2 if "--ps4" in sys.argv else 1
for name, path in [("", "Lato-Bold"), ("display_", "bebas/BebasNeue-Regular")]:
    font = ImageFont.truetype(f"assets/{path}.ttf", 28, layout_engine=ImageFont.Layout.BASIC)
    print(f"static const unsigned char {name}advance[] = {{")
    print(array(round(font.getlength(chr(i))) if i >= 32 else 0 for i in range(256)))
    print("};")
    font = font.font_variant(size=28 * scale)
    print(f"static const unsigned char {name}glyph[256][{36*scale}][{32*scale}] = {{")
    for i in range(32, 256):
        mask = Image.new("L", (32 * scale, 36 * scale))
        ImageDraw.Draw(mask).text((scale, 0), chr(i), font=font, fill=255)
        print(f"[{i}]={{")
        for y in range(mask.height):
            print("{", array(mask.crop((0, y, mask.width, y+1)).tobytes()), "},")
        print("},")
    print("};")
icon = Image.open("assets/anime-sama-icon.png").convert("RGBA")
print("static const unsigned char logo[] = {")
print(array(icon.resize((64,64)).getchannel("A").tobytes()))
print("};")
