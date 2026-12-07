"""Builds poster/poster.png (3840x2160): a timeline of the final project's features."""

from datetime import date
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path(__file__).resolve().parent.parent
R = ROOT / "renders"
OUT = ROOT / "poster" / "poster.png"

S = 2  # design at 1920x1080, render at 2x
W, H = 1920, 1080

BG = (10, 11, 18)
FG = (236, 238, 245)
DIM = (128, 134, 156)
LINE = (52, 56, 74)

FONT_DIR = "/Library/Fonts/"


def font(weight, size):
    return ImageFont.truetype(f"{FONT_DIR}SF-Pro-Display-{weight}.otf", size * S)


def mono(size):
    return ImageFont.truetype(f"{FONT_DIR}SF-Mono-Medium.otf", size * S)


def load(name):
    return Image.open(R / f"{name}.png").convert("RGB")


def crop(img, box, size, resample=Image.LANCZOS):
    """Crop box (x0, y0, x1, y1) in source pixels, then cover-fit to size."""
    x0, y0, x1, y1 = box
    tw, th = size
    bw, bh = x1 - x0, y1 - y0
    target = tw / th
    if bw / bh > target:  # too wide: trim sides
        nw = bh * target
        x0 += (bw - nw) / 2
        x1 = x0 + nw
    else:
        nh = bw / target
        y0 += (bh - nh) / 2
        y1 = y0 + nh
    return img.crop((round(x0), round(y0), round(x1), round(y1))).resize((tw, th), resample)


def spectrum(t):
    """Approximate visible spectrum colour for t in [0, 1] (violet to red)."""
    stops = [
        (0.00, (120, 70, 255)),
        (0.18, (40, 110, 255)),
        (0.36, (0, 210, 230)),
        (0.52, (40, 230, 90)),
        (0.68, (250, 235, 40)),
        (0.84, (255, 140, 30)),
        (1.00, (255, 45, 45)),
    ]
    for (a, ca), (b, cb) in zip(stops, stops[1:]):
        if t <= b:
            u = (t - a) / (b - a)
            return tuple(round(ca[i] + (cb[i] - ca[i]) * u) for i in range(3))
    return stops[-1][1]


# ---------------------------------------------------------------- panels
# Each panel function returns an RGB image of the given size (already at 2x).


def p_earth(sz):
    return crop(load("earth"), (0, 0, 1024, 768), sz)


def p_mirror(sz):
    return crop(load("mirror"), (40, 120, 780, 560), sz)


def p_glass(sz):
    return crop(load("glass"), (120, 120, 720, 560), sz)


def p_tinted(sz):
    return crop(load("tinted"), (120, 120, 720, 560), sz)


def p_gemcut(sz):
    w, h = sz
    out = Image.new("RGB", sz, BG)
    names = ["gems_girdle_only", "gems_pavilion_3", "gems_opaque"]
    gap = 3 * S
    rh = (h - 2 * gap) // 3
    for i, n in enumerate(names):
        tile = crop(load(n), (300, 205, 660, 395), (w, rh))
        out.paste(tile, (0, i * (rh + gap)))
    return out


def p_bounding(sz):
    w, h = sz
    img = crop(load("gems_opaque"), (250, 120, 710, 470), sz)
    img = Image.blend(img, Image.new("RGB", sz, BG), 0.25)
    d = ImageDraw.Draw(img, "RGBA")
    cx, cy, r = w * 0.50, h * 0.52, w * 0.30
    # rays: one misses the sphere (skipped), one hits
    d.line([(0, h * 0.10), (w, h * 0.16)], fill=(128, 134, 156, 200), width=2 * S)
    d.line([(0, h * 0.86), (cx, cy + r * 0.15)], fill=(127, 224, 196, 255), width=2 * S)
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(127, 224, 196, 255), width=3 * S)
    f = mono(15)
    d.text((10 * S, 10 * S), "", font=f)
    return img


def p_rayon(sz):
    w, h = sz
    img = crop(load("gems"), (200, 280, 1720, 800), sz)
    d = ImageDraw.Draw(img, "RGBA")
    rows, threads = 24, 12
    band = h / rows
    first = 9  # rows above this are finished; the next 12 are in flight
    for r in range(rows):
        y0, y1 = r * band, (r + 1) * band
        if r < first:
            continue
        k = r - first
        if k < threads:
            c = spectrum(k / (threads - 1))
            done = [0.82, 0.55, 0.94, 0.3, 0.68, 0.12, 0.47, 0.88, 0.22, 0.6, 0.38, 0.05][k]
            xd = w * done
            d.rectangle([xd, y0, w, y1], fill=BG + (255,))
            d.rectangle([xd - 2 * S, y0 + S, xd + 1 * S, y1 - S], fill=c + (255,))
        else:
            d.rectangle([0, y0, w, y1], fill=BG + (255,))
    return img


def p_dispersion(sz):
    w, h = sz
    out = Image.new("RGB", sz, BG)
    gap = 3 * S
    hh = (h - gap) // 2
    out.paste(crop(load("prism_rgb"), (280, 140, 470, 320), (w, hh)), (0, 0))
    out.paste(crop(load("prism"), (280, 140, 470, 320), (w, hh)), (0, hh + gap))
    return out


def p_ssaa(sz):
    w, h = sz
    out = Image.new("RGB", sz, BG)
    gap = 3 * S
    hh = (h - gap) // 2
    box = (1075, 470, 1215, 560)  # diamond's upper right edge
    out.paste(crop(load("gems_no_ssaa"), box, (w, hh), Image.NEAREST), (0, 0))
    out.paste(crop(load("gems"), box, (w, hh), Image.NEAREST), (0, hh + gap))
    return out


def p_tonemap(sz):
    w, h = sz
    box = (285, 160, 455, 315)
    a = crop(load("prism_3_clipped"), box, sz)
    b = crop(load("prism_rgb"), box, sz)
    out = Image.new("RGB", sz, BG)
    gap = 3 * S
    hh = (h - gap) // 2
    out.paste(crop(load("prism_3_clipped"), box, (w, hh)), (0, 0))
    out.paste(crop(load("prism_128_tonemapped"), box, (w, hh)), (0, hh + gap))
    return out


def p_caustics(sz):
    return crop(load("caustics_pure"), (150, 80, 750, 560), sz)


def p_dispersive(sz):
    return crop(load("caustics"), (150, 80, 750, 560), sz)


def p_hero(sz):
    return crop(load("gems"), (0, 180, 1920, 960), sz)


# ---------------------------------------------------------------- data

EVENTS = [
    # (title, start, end, panel, tag)
    ("Mesh rendering", date(2026, 11, 13), None, p_earth, "A4"),
    ("Reflection", date(2026, 11, 14), None, p_mirror, None),
    ("Refraction", date(2026, 11, 21), None, p_glass, None),
    ("Absorption", date(2026, 11, 21), date(2026, 11, 24), p_tinted, None),
    ("Brilliant cut generator", date(2026, 11, 24), date(2026, 11, 27), p_gemcut, None),
    ("Bounding spheres", date(2026, 12, 2), None, p_bounding, None),
    ("Rayon", date(2026, 12, 2), None, p_rayon, None),
    ("Dispersion", date(2026, 12, 3), None, p_dispersion, None),
    ("Supersampling", date(2026, 12, 3), None, p_ssaa, None),
    ("Tone mapping", date(2026, 12, 3), None, p_tonemap, None),
    ("Caustics", date(2026, 12, 4), date(2026, 12, 5), p_caustics, None),
    ("Dispersive caustics", date(2026, 12, 5), None, p_dispersive, None),
]

# small in-panel badges (corner labels) for comparisons
BADGES = {
    "Dispersion": [("RGB", "top"), ("16 λ", "bottom")],
    "Supersampling": [("1×", "top"), ("2×2", "bottom")],
    "Tone mapping": [("clip", "top"), ("peak scaling", "bottom")],
    "Mesh rendering": [("Assignment 4", "top")],
    "Brilliant cut generator": [("girdle", "r1"), ("pavilion", "r2"), ("crown", "r3")],
    "Rayon": [("12 threads", "br")],
    "Bounding spheres": [("skip", "tr"), ("test", "bl")],
}

D0, D1 = date(2026, 11, 13), date(2026, 12, 5)


def main():
    img = Image.new("RGB", (W * S, H * S), BG)
    d = ImageDraw.Draw(img, "RGBA")

    def sc(*v):
        return [round(x * S) for x in v]

    margin = 40
    stagger = 140
    gap_x = 12
    cw = (W - 2 * margin - stagger - 5 * gap_x) / 6
    ch = 318
    block = 58  # title + date block
    axis_y = H / 2
    top_img_y = margin
    bot_img_y = H - margin - ch

    hf = font("Semibold", 23)
    df = mono(14)
    bf = mono(13)

    nodes = []
    for i, (title, start, end, panel, tag) in enumerate(EVENTS):
        top = i % 2 == 0
        col = i // 2
        x = margin + col * (cw + gap_x) + (0 if top else stagger)
        y = top_img_y if top else bot_img_y
        pimg = panel((round(cw * S), ch * S))
        mask = Image.new("L", pimg.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, *pimg.size], radius=10 * S, fill=255)
        img.paste(pimg, sc(x, y), mask)
        d.rounded_rectangle(sc(x, y, x + cw, y + ch), radius=10 * S, outline=(255, 255, 255, 28), width=S)

        for text, pos in BADGES.get(title, []):
            tw = d.textlength(text, font=bf) / S + 12
            th = 20
            pad = 8
            bx, by = {
                "top": (x + pad, y + pad),
                "bottom": (x + pad, y + ch / 2 + pad),
                "left": (x + pad, y + ch - th - pad),
                "right": (x + cw - tw - pad, y + ch - th - pad),
                "br": (x + cw - tw - pad, y + ch - th - pad),
                "tr": (x + cw - tw - pad, y + pad),
                "bl": (x + pad, y + ch - th - pad),
            }.get(pos, (0, 0))
            if pos in ("r1", "r2", "r3"):
                r = int(pos[1]) - 1
                bx, by = x + pad, y + r * ch / 3 + pad * 0.6
            d.rounded_rectangle(sc(bx, by, bx + tw, by + th), radius=5 * S, fill=(10, 11, 18, 190))
            d.text(sc(bx + tw / 2, by + th / 2 + 0.5), text, font=bf, fill=FG, anchor="mm")

        if end:
            when = f"{start.day}–{end.day} {end.strftime('%b')}"
        else:
            when = f"{start.day} {start.strftime('%b')}"
        by0 = y + ch + 12 if top else y - 12 - block
        d.text(sc(x, by0 + 4), f"{i + 1:02d}", font=df, fill=DIM, anchor="lt")
        d.text(sc(x + 28, by0), title, font=hf, fill=FG, anchor="lt")
        d.text(sc(x + 28, by0 + 32), when, font=df, fill=DIM, anchor="lt")
        nx = x + 8
        ny = by0 + block + 6 if top else by0 - 6
        nodes.append((nx, ny, start))

    def colour(i, start):
        if start >= date(2026, 12, 3):
            return spectrum((i - 7) / (len(EVENTS) - 8))
        return (150, 156, 180)

    # axis: grey before dispersion, spectrum from dispersion onwards
    ax0, ax1 = margin, W - margin
    xd = nodes[7][0]
    d.line(sc(ax0, axis_y, xd, axis_y), fill=LINE, width=3 * S)
    steps = round((ax1 - xd) * S)
    for k in range(steps):
        xx = xd * S + k
        d.line([(xx, axis_y * S - 1.5 * S), (xx, axis_y * S + 1.5 * S)], fill=spectrum(k / steps))

    # pause between 27 Nov and 2 Dec
    xb = (nodes[4][0] + nodes[5][0]) / 2
    d.rectangle(sc(xb - 9, axis_y - 6, xb + 9, axis_y + 6), fill=BG)
    for o in (-5, 5):
        d.line(sc(xb + o - 4, axis_y + 8, xb + o + 4, axis_y - 8), fill=DIM, width=2 * S)

    mf = mono(13)
    d.text(sc(nodes[0][0] + 16, axis_y + 12), "NOV", font=mf, fill=DIM, anchor="lt")
    d.text(sc(xb + 18, axis_y + 12), "DEC", font=mf, fill=DIM, anchor="lt")

    for i, (nx, ny, start) in enumerate(nodes):
        c = colour(i, start)
        d.line(sc(nx, ny, nx, axis_y), fill=c + (150,), width=int(1.5 * S))
        d.ellipse(sc(nx - 6, axis_y - 6, nx + 6, axis_y + 6), fill=BG, outline=c, width=2 * S)
        d.ellipse(sc(nx - 2.5, axis_y - 2.5, nx + 2.5, axis_y + 2.5), fill=c)

    img.save(OUT)
    print("wrote", OUT)


if __name__ == "__main__":
    main()
