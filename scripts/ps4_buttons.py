"""Rasterize controller glyphs for the PS4 software renderer."""

from PIL import Image, ImageDraw, ImageFont


def render(key):
    width = 44 if key in (5, 6) else 36
    image = Image.new("RGBA", (width * 4, 144))
    d = ImageDraw.Draw(image)
    if width == 44:
        d.rounded_rectangle((4, 16, 171, 126), 26, "#1a1c2a", "white", 5)
        font = ImageFont.truetype("assets/Lato-Bold.ttf", 80)
        d.text(
            (88, 70), "L1" if key == 5 else "R1", font=font, anchor="mm", fill="white"
        )
    else:
        d.ellipse((2, 2, 141, 141), "#191b29", "white", 4)
        if key == 1:
            for a, b in [(40, 104), (104, 40)]:
                d.line((a, 40, b, 104), "#84baff", 15)
        elif key == 2:
            d.ellipse((27, 27, 116, 116), outline="#ff7475", width=13)
        elif key == 3:
            d.line(
                [(72, 26), (25, 102), (119, 102), (72, 26), (65, 38)],
                "#58ead0",
                13,
                joint="curve",
            )
        elif key == 4:
            d.rectangle((33, 33, 110, 110), outline="#ffa2d7", width=13)
        else:
            for turn in ([0, 90, 180, 270] if key == 7 else [90, 270]):
                arrow = Image.new("RGBA", image.size)
                ImageDraw.Draw(arrow).polygon([(72, 15), (50, 42), (94, 42)], "white")
                image.alpha_composite(arrow.rotate(turn))
            d.ellipse((60, 60, 84, 84), "white")
    return image.resize((44, 36), Image.Resampling.LANCZOS)


def generate(path):
    with path.open("w") as out:
        print("static const uint32_t buttons[8][36][44] = {", file=out)
        for key in range(1, 9):
            icon = render(key)
            print("{", file=out)
            for y in range(36):
                print(
                    "{"
                    + ",".join(
                        "0x%02x%02x%02x%02x" % icon.getpixel((x, y)) for x in range(44)
                    )
                    + "},",
                    file=out,
                )
            print("},", file=out)
        print("};", file=out)
