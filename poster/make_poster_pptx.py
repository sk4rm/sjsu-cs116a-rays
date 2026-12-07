"""Builds poster/poster.pptx (48 x 36 in) from the instructor's template, poster/template.pptx.

Keeps the template's header art and its four column panels, and replaces the
sample content with this project's. Needs python-pptx and Pillow:

    python poster/make_poster_pptx.py

Export to PDF from PowerPoint or Keynote (File > Export > PDF) as poster/poster.pdf.
"""

import copy
import io
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont
from pptx import Presentation
from pptx.chart.data import CategoryChartData
from pptx.dml.color import RGBColor
from pptx.enum.chart import XL_CHART_TYPE, XL_LABEL_POSITION, XL_LEGEND_POSITION
from pptx.enum.text import MSO_ANCHOR, PP_ALIGN
from pptx.oxml.ns import qn
from pptx.util import Emu, Inches, Pt

ROOT = Path(__file__).resolve().parent.parent
R = ROOT / "renders"
TEMPLATE = ROOT / "poster" / "template.pptx"
OUT = ROOT / "poster" / "poster.pptx"

NAVY = (0x00, 0x34, 0x66)
GOLD = (0xF0, 0xA8, 0x00)
INK = (0x1A, 0x1A, 0x1A)
MUTED = (0x55, 0x5B, 0x66)
TINT = (0xEE, 0xF2, 0xF7)
BACKGROUND = (0xAA, 0xBA, 0xC9)  # the template's slide background

FONT = "Arial Narrow"
FONT_DIR = "/System/Library/Fonts/Supplemental/"

BODY = 30  # pt; the template's body text is 29.9 pt
SMALL = 24
DPI = 200  # raster resolution of images placed on the poster

# Column panels, from the template's layout (inches).
COL_X = [0.76, 12.57, 24.36, 36.17]
COL_W = 10.91
TOP = 6.17
BOTTOM = 35.22
PAD = 0.45


def pil_font(size_pt, bold=False):
    name = "Arial Narrow Bold.ttf" if bold else "Arial Narrow.ttf"
    return ImageFont.truetype(FONT_DIR + name, round(size_pt * DPI / 72))


def px(inches):
    return round(inches * DPI)


# ------------------------------------------------------------------ images


def load(name):
    return Image.open(R / f"{name}.png").convert("RGB")


def crop_to(img, box, w_in, h_in, resample=Image.LANCZOS):
    """Crop box (x0, y0, x1, y1), trimmed to the target aspect, then scaled to w_in x h_in."""
    x0, y0, x1, y1 = box
    target = w_in / h_in
    bw, bh = x1 - x0, y1 - y0
    if bw / bh > target:
        nw = bh * target
        x0 += (bw - nw) / 2
        x1 = x0 + nw
    else:
        nh = bw / target
        y0 += (bh - nh) / 2
        y1 = y0 + nh
    out = img.crop((round(x0), round(y0), round(x1), round(y1)))
    scale = px(w_in) / out.width
    if scale > 1 and resample == Image.LANCZOS:
        resample = Image.LANCZOS
    return out.resize((px(w_in), px(h_in)), resample)


def badge(img, text, corner="tl", size=22):
    d = ImageDraw.Draw(img, "RGBA")
    f = pil_font(size, bold=True)
    pad = px(0.08)
    l, t, r, b = d.textbbox((0, 0), text, font=f)
    tw, th = r - l, b - t
    m = px(0.1)
    x = m if corner[1] == "l" else img.width - tw - 2 * pad - m
    y = m if corner[0] == "t" else img.height - th - 2 * pad - m
    d.rounded_rectangle([x, y, x + tw + 2 * pad, y + th + 2 * pad], radius=px(0.06), fill=(10, 12, 20, 200))
    d.text((x + pad - l, y + pad - t), text, font=f, fill=(255, 255, 255))
    return img


def png(img):
    buf = io.BytesIO()
    img.save(buf, "PNG")
    buf.seek(0)
    return buf


# ------------------------------------------------------------------ diagrams


def arrow(d, a, b, color, width, head):
    d.line([a, b], fill=color, width=width)
    ang = math.atan2(b[1] - a[1], b[0] - a[0])
    for s in (+1, -1):
        p = (b[0] - head * math.cos(ang + s * 0.45), b[1] - head * math.sin(ang + s * 0.45))
        d.line([b, p], fill=color, width=width)
    d.polygon(
        [b, (b[0] - head * math.cos(ang + 0.45), b[1] - head * math.sin(ang + 0.45)),
         (b[0] - head * math.cos(ang - 0.45), b[1] - head * math.sin(ang - 0.45))],
        fill=color,
    )


def pipeline_diagram(w_in, h_in):
    """Two rows of boxes: the photon pass, then the camera pass that reads its grid."""
    img = Image.new("RGB", (px(w_in), px(h_in)), (255, 255, 255))
    d = ImageDraw.Draw(img)
    fb = pil_font(28, bold=True)
    fr = pil_font(25)
    rows = [
        ("1  Photon pass · 1 thread · 28.5 s", [
            ("Light", "photons in a\ncone per stone"),
            ("Stone", "reflect or\nrefract"),
            ("Floor", "store where\nthey land"),
            ("Photon grid", "3.3 M\nphotons"),
        ]),
        ("2  Camera pass · 12 threads · 31.8 s", [
            ("Pixel", "4 rays ×\n3 wavelengths"),
            ("Stone", "reflect +\nrefract tree"),
            ("Floor", "gather photons\nwithin r"),
            ("Image", "tone map,\nsave PNG"),
        ]),
    ]
    n = 4
    gap = px(0.3)
    bw = (img.width - (n - 1) * gap) // n
    bh = px(1.75)
    label_h = px(0.6)
    row_h = label_h + bh
    row_gap = (img.height - 2 * row_h) // 1
    centers = []
    for r, (label, boxes) in enumerate(rows):
        y0 = r * (row_h + row_gap)
        d.text((0, y0), label, font=fb, fill=NAVY)
        by = y0 + label_h
        row_c = []
        for i, (title, sub) in enumerate(boxes):
            bx = i * (bw + gap)
            fill = TINT if title != "Photon grid" else (255, 240, 205)
            outline = NAVY if title != "Photon grid" else GOLD
            d.rounded_rectangle([bx, by, bx + bw, by + bh], radius=px(0.12), fill=fill, outline=outline, width=px(0.025))
            d.text((bx + bw / 2, by + px(0.1)), title, font=fb, fill=NAVY, anchor="ma")
            d.multiline_text((bx + bw / 2, by + px(0.62)), sub, font=fr, fill=INK, anchor="ma", align="center", spacing=px(0.04))
            if i:
                arrow(d, (bx - gap + px(0.04), by + bh / 2), (bx - px(0.04), by + bh / 2), NAVY, px(0.025), px(0.12))
            row_c.append((bx + bw / 2, by, by + bh))
        centers.append(row_c)
    # photon grid -> camera floor
    gx, _, gy1 = centers[0][3]
    fx, fy0, _ = centers[1][2]
    mid = gy1 + (fy0 - gy1) / 2
    d.line([(gx, gy1 + px(0.04)), (gx, mid)], fill=GOLD, width=px(0.03))
    d.line([(gx, mid), (fx, mid)], fill=GOLD, width=px(0.03))
    arrow(d, (fx, mid), (fx, fy0 - px(0.04)), GOLD, px(0.03), px(0.12))
    d.text(((gx + fx) / 2, mid - px(0.08)), "read only", font=fr, fill=MUTED, anchor="md")
    return img


def cut_diagram(w_in, h_in):
    """Cross-section of the Tolkowsky brilliant, with a ray traced through it in 2D."""
    img = Image.new("RGB", (px(w_in), px(h_in)), (255, 255, 255))
    d = ImageDraw.Draw(img)
    n = 2.417
    table, crown, pav, girdle = 0.53, math.radians(34.5), math.radians(40.75), 0.03
    hc = (1 - table) * math.tan(crown)
    hp = math.tan(pav)
    poly = [(-table, hc), (table, hc), (1, 0), (1, -girdle), (0, -girdle - hp), (-1, -girdle), (-1, 0)]

    s = px(3.9)  # pixels per unit radius
    cx, cy = img.width * 0.42, px(0.7) + hc * s

    def P(p):
        return (cx + p[0] * s, cy - p[1] * s)

    d.polygon([P(p) for p in poly], fill=(232, 238, 246), outline=NAVY)
    d.line([P(p) for p in poly + [poly[0]]], fill=NAVY, width=px(0.03))
    d.line([P((-1, 0)), P((1, 0))], fill=(150, 165, 185), width=px(0.012))

    # trace a ray entering the table straight down
    def segs():
        for i in range(len(poly)):
            yield poly[i], poly[(i + 1) % len(poly)]

    o, v = (-0.32, hc + 0.22), (0.0, -1.0)
    path = [o]
    o = (o[0], hc)
    path.append(o)
    inside = True
    tir_points = []
    for _ in range(6):
        best = None
        for a, b in segs():
            ex, ey = b[0] - a[0], b[1] - a[1]
            den = v[0] * ey - v[1] * ex
            if abs(den) < 1e-9:
                continue
            t = ((a[0] - o[0]) * ey - (a[1] - o[1]) * ex) / den
            u = ((a[0] - o[0]) * v[1] - (a[1] - o[1]) * v[0]) / den
            if t > 1e-6 and 0 <= u <= 1 and (best is None or t < best[0]):
                best = (t, a, b)
        t, a, b = best
        hit = (o[0] + v[0] * t, o[1] + v[1] * t)
        path.append(hit)
        ex, ey = b[0] - a[0], b[1] - a[1]
        L = math.hypot(ex, ey)
        nx, ny = ey / L, -ex / L  # outward for a counter-clockwise polygon
        if nx * v[0] + ny * v[1] > 0:  # make normal face the ray
            nx, ny = -nx, -ny
        cosi = -(v[0] * nx + v[1] * ny)
        eta = n if inside else 1 / n
        k = 1 - eta * eta * (1 - cosi * cosi)
        if k < 0:
            v = (v[0] + 2 * cosi * nx, v[1] + 2 * cosi * ny)
            tir_points.append(hit)
            o = hit
            continue
        tx = eta * v[0] + (eta * cosi - math.sqrt(k)) * nx
        ty = eta * v[1] + (eta * cosi - math.sqrt(k)) * ny
        path.append((hit[0] + tx * 0.22, hit[1] + ty * 0.22))
        break

    pts = [P(p) for p in path]
    for i in range(len(pts) - 1):
        if i == len(pts) - 2:
            arrow(d, pts[i], pts[i + 1], GOLD, px(0.035), px(0.13))
        else:
            d.line([pts[i], pts[i + 1]], fill=GOLD, width=px(0.035))
    f = pil_font(26, bold=True)
    fr = pil_font(24)
    for p in tir_points:
        q = P(p)
        r = px(0.07)
        d.ellipse([q[0] - r, q[1] - r, q[0] + r, q[1] + r], fill=GOLD)

    # labels
    d.text(P((0, hc + 0.06)), "table 53%", font=f, fill=NAVY, anchor="md")
    d.text(P((0.80, hc * 0.45)), "  crown 34.5°", font=f, fill=NAVY, anchor="lm")
    d.text(P((0.53, -girdle - hp * 0.45)), "  pavilion 40.75°", font=f, fill=NAVY, anchor="lm")
    d.text(P((0.03, -girdle - hp - 0.08)), "culet", font=fr, fill=MUTED, anchor="ma")
    d.multiline_text(
        (img.width, img.height - px(0.05)),
        "Gold dots: total internal\nreflection (critical angle\n24.4° at n = 2.417)",
        font=fr, fill=MUTED, anchor="rd", align="right", spacing=px(0.04),
    )
    return img


# ------------------------------------------------------------------ pptx helpers


class Poster:
    def __init__(self):
        self.prs = Presentation(TEMPLATE)
        self.slide = self.prs.slides[0]
        self.shapes = self.slide.shapes
        keep = {153, 168, 169, 170}  # title, department, student name, logo
        self.header_proto = None
        for sh in list(self.shapes):
            if sh.shape_id == 154:
                self.header_proto = copy.deepcopy(sh._element)
            if sh.shape_id not in keep:
                sh._element.getparent().remove(sh._element)
        self.next_id = 300

    def _id(self):
        self.next_id += 1
        return self.next_id

    def set_runs(self, shape_id, paragraphs):
        """Replace the text of a kept template shape, keeping each paragraph's first run style."""
        sh = next(s for s in self.shapes if s.shape_id == shape_id)
        tf = sh.text_frame
        for p, text in zip(tf.paragraphs, paragraphs):
            runs = p.runs
            if text is None:
                continue
            runs[0].text = text
            for r in runs[1:]:
                r._r.getparent().remove(r._r)

    def header(self, text, x, y, w):
        el = copy.deepcopy(self.header_proto)
        el.find(qn("p:nvSpPr")).find(qn("p:cNvPr")).set("id", str(self._id()))
        el.find(qn("p:nvSpPr")).find(qn("p:cNvPr")).set("name", f"Header: {text}")
        xfrm = el.find(qn("p:spPr")).find(qn("a:xfrm"))
        xfrm.find(qn("a:off")).set("x", str(Inches(x)))
        xfrm.find(qn("a:off")).set("y", str(Inches(y)))
        xfrm.find(qn("a:ext")).set("cx", str(Inches(w)))
        xfrm.find(qn("a:ext")).set("cy", str(Inches(0.57)))
        el.find(".//" + qn("a:t")).text = text
        self.shapes._spTree.append(el)
        return 0.57

    def text(self, paras, x, y, w, h, size=BODY, color=INK, align=PP_ALIGN.LEFT, space_after=10,
             fill=None, inset=0.0, font=FONT, anchor=MSO_ANCHOR.TOP, name=None):
        """paras: list of paragraphs; each a string or a list of (text, {bold, italic, color, size, font})."""
        tb = self.shapes.add_textbox(Inches(x), Inches(y), Inches(w), Inches(h))
        if name:
            tb.name = name
        tf = tb.text_frame
        tf.word_wrap = True
        tf.auto_size = None
        for side in ("left", "right", "top", "bottom"):
            setattr(tf, f"margin_{side}", Inches(inset))
        tf.vertical_anchor = anchor
        if fill:
            tb.fill.solid()
            tb.fill.fore_color.rgb = RGBColor(*fill)
        for i, para in enumerate(paras):
            p = tf.paragraphs[0] if i == 0 else tf.add_paragraph()
            p.alignment = align
            p.space_after = Pt(space_after)
            runs = [(para, {})] if isinstance(para, str) else para
            for t, o in runs:
                r = p.add_run()
                r.text = t
                f = r.font
                f.name = o.get("font", font)
                f.size = Pt(o.get("size", size))
                f.bold = o.get("bold", False)
                f.italic = o.get("italic", False)
                f.color.rgb = RGBColor(*o.get("color", color))
                if o.get("sup"):
                    r._r.get_or_add_rPr().set("baseline", "30000")
        return tb

    def rect(self, x, y, w, h, color, name=None, outline=None):
        """A filled rectangle; outline=(r, g, b) draws a 0.75 pt edge like the template's panels."""
        from pptx.enum.shapes import MSO_SHAPE
        sh = self.shapes.add_shape(MSO_SHAPE.RECTANGLE, Inches(x), Inches(y), Inches(w), Inches(h))
        sh.fill.solid()
        sh.fill.fore_color.rgb = RGBColor(*color)
        if outline:
            sh.line.color.rgb = RGBColor(*outline)
            sh.line.width = Pt(0.75)
        else:
            sh.line.fill.background()
        sh.shadow.inherit = False
        if name:
            sh.name = name
        return sh

    def picture(self, img, x, y, w, h, name=None):
        pic = self.shapes.add_picture(png(img), Inches(x), Inches(y), Inches(w), Inches(h))
        if name:
            pic.name = name
        return pic

    def save(self):
        self.prs.save(OUT)
        print("wrote", OUT)


def formula_runs(formula, size=34):
    """Cambria Math runs; text after '^' up to the end is superscript.

    Spaces become narrow no-break spaces, as in typeset maths, so a formula
    stays short and never wraps in the middle.
    """
    base, _, sup = formula.replace(" ", "\u202f").partition("^")
    runs = [T(base, font="Cambria Math", size=size)]
    if sup:
        runs.append(T(sup, font="Cambria Math", size=size, sup=True))
    return runs


def M(t, **o):
    """An inline maths run, in Cambria Math."""
    return (t, dict(o, font="Cambria Math"))


def B(t, **o):
    return (t, dict(o, bold=True))


def I(t, **o):
    return (t, dict(o, italic=True))


def T(t, **o):
    return (t, o)


# ------------------------------------------------------------------ content


def main():
    P = Poster()

    P.set_runs(153, ["Final Project: Rendering Gemstones", "Brilliance, Fire, Color and Caustics in a Rust Ray Tracer"])
    # second line of the title shape is the course instructor line; add it back as a third paragraph
    title = next(s for s in P.shapes if s.shape_id == 153).text_frame
    p2 = title.paragraphs[1]
    p2.runs[0].font.size = Pt(54)
    p3 = copy.deepcopy(p2._p)
    p2._p.addnext(p3)
    title.paragraphs[2].runs[0].text = "Course Instructor: Kevin Smith"
    title.paragraphs[2].runs[0].font.size = Pt(44)
    title.paragraphs[2].runs[0].font.bold = False
    P.set_runs(169, ["Zi Hong Teoh", None])
    stu = next(s for s in P.shapes if s.shape_id == 169).text_frame
    stu.paragraphs[1].alignment = PP_ALIGN.LEFT
    r = stu.paragraphs[1].add_run()
    r.text = "CS 116A · Fall 2026"
    r.font.size = Pt(32)
    r.font.bold = False
    r.font.color.rgb = RGBColor(255, 255, 255)

    x1, x2, x3, x4 = (c + PAD for c in COL_X)
    cw = COL_W - 2 * PAD

    # ---------------- hero, across columns 1 and 2
    span_w = COL_X[1] + COL_W - COL_X[0]
    hx, hy, hw = COL_X[0] + 0.3, TOP + 0.57 + 0.3, span_w - 0.6
    below_hero = hy + hw / 2.5 + 0.87  # where the columns' first headers start
    # The hero is its own panel, separated from the columns below by a gap as wide
    # as the gaps between columns. The image is cropped shorter to make room.
    gap = COL_X[1] - (COL_X[0] + COL_W)
    hero_bottom = below_hero - gap
    hh = hero_bottom - 0.65 - 0.12 - hy
    P.rect(COL_X[0] - 0.05, hero_bottom, span_w + 0.1, gap, BACKGROUND, "Gap below hero")
    P.rect(COL_X[0], TOP, span_w, hero_bottom - TOP, (255, 255, 255), "Hero panel", outline=(0, 0, 0))
    P.header("Three Brilliant-cut Gemstones", COL_X[0], TOP, span_w)
    P.picture(crop_to(load("gems"), (100, 260, 1840, 956), hw, hh), hx, hy, hw, hh, "Hero image")
    y = hy + hh + 0.12
    P.text([[B("Sapphire "), T("n = 1.77, absorbs red and green   "), B("Diamond "),
             T("n = 2.417, clear   "), B("Emerald "), T("n = 1.58, absorbs red and blue")]],
           hx, y, hw, 0.55, size=SMALL, color=MUTED, align=PP_ALIGN.CENTER)

    # ---------------- column 1: introduction and the cut
    y = below_hero
    y += P.header("Introduction", COL_X[0], y, COL_W) + 0.25
    P.text([
        [T("A cut gem looks the way it does because of four optical effects: "),
         B("brilliance"), T(", light trapped by total internal reflection and sent back out the top; "),
         B("fire"), T(", dispersion splitting white light into colours; "),
         B("colour"), T(", absorption inside the stone; and "),
         B("caustics"), T(", light focused onto the floor.")],
        [T("This project extends my Rust ray tracer to produce all four from the physics, "
           "and shows each one switched off and on.")],
    ], x1, y, cw, 4.3)
    y += 4.3
    y += P.header("Methodology", COL_X[0], y, COL_W) + 0.3
    tile_w = (cw - 0.2) / 3
    tile_h = tile_w * 0.62
    steps = [("gems_girdle_only", "1 girdle"), ("gems_pavilion_3", "2 pavilion"), ("gems_opaque", "3 crown")]
    for i, (name, label) in enumerate(steps):
        im = badge(crop_to(load(name), (300, 195, 660, 400), tile_w, tile_h), label, size=20)
        P.picture(im, x1 + i * (tile_w + 0.1), y, tile_w, tile_h, f"Cut step {i + 1}")
    y += tile_h + 0.2
    dh = 6.55
    P.picture(cut_diagram(cw, dh), x1, y, cw, dh, "Cut cross-section diagram")
    y += dh + 0.15
    P.text([
        [T("The mesh is generated from "), B("Tolkowsky's 1919 proportions"),
         T(": 57 flat facets plus the girdle, no vertex normals. The pavilion angle is steep enough that "
           "light entering the table hits it beyond the critical angle and is reflected back out the top.")],
    ], x1, y, cw, BOTTOM - y - 0.2)

    # ---------------- column 2: two passes and the math
    y = below_hero
    y += P.header("Methodology (cont.)", COL_X[1], y, COL_W) + 0.3
    ph = 5.2
    P.picture(pipeline_diagram(cw, ph), x2, y, cw, ph, "Two-pass pipeline diagram")
    y += ph + 0.25
    P.text([
        [T("Photons are shot first, from each light toward each stone, and stored where they land on the floor. "
           "Camera rays then split at every facet into reflected and refracted rays, and the floor adds up "
           "nearby photons as caustics.")],
    ], x2, y, cw, 2.55)
    y += 2.55
    y += P.header("Relevant Maths", COL_X[1], y, COL_W) + 0.25
    eqs = [
        ("Refraction (Snell's Law)", "n₁ sin θ₁ = n₂ sin θ₂",
         "Refracted rays move closer or further from the normal depending on the material."),
        ("Fresnel (Schlick's Approximation)", "R = R₀ + (1 − R₀)(1 − cos θ)⁵",
         "Mix reflection and refraction."),
        ("Absorption", "T = e^−σd",
         "The greater the distance traveled, the greater that specific wavelength getting absorbed."),
        ("Dispersion (Cauchy)", "n(λ) = A + B / λ²",
         "Fitted to the stone's index at 589 nm and its dispersion."),
        ("Caustics", "E ≈ ΣΦₚ / πr²",
         "Total light in a surface is the sum of all photons' power."),
    ]
    eq_h = (BOTTOM - 0.3 - y - 0.15 * (len(eqs) - 1)) / len(eqs)
    for name, formula, words in eqs:
        P.text([
            [B(name + "   ", color=NAVY, size=24)] + formula_runs(formula, size=30),
            [(t, dict(o, size=25, color=MUTED)) for t, o in ([T(words)] if isinstance(words, str) else words)],
        ], x2, y, cw, eq_h, fill=TINT, inset=0.15, space_after=4, anchor=MSO_ANCHOR.MIDDLE, name=f"Equation: {name}")
        y += eq_h + 0.15

    # ---------------- column 3: before and after, measurement
    y = TOP
    y += P.header("Analysis and Results", COL_X[2], y, COL_W) + 0.25
    P.text([[B("Each feature off, then on. "), T("Same camera, lights and stones as the hero image.")]],
           x3, y, cw, 1.0, size=28)
    y += 1.0
    pw = (cw - 0.15) / 2
    pairs = [
        ("Dispersion", "gems_no_dispersion", "1 wavelength", "3 wavelengths", (735, 430, 1195, 720)),
        ("Absorption", "gems_no_absorption", "clear", "Beer–Lambert", (205, 300, 665, 590)),
        ("Caustics (photon mapping)", "gems_no_caustics", "no photons", "6 M photons", (1190, 410, 1650, 700)),
        ("Super-sampling Anti-aliasing (SSAA)", "gems_no_ssaa", "1 ray / pixel", "2×2 rays", (1040, 450, 1200, 550)),
    ]
    ph = pw * 0.63
    for title, off, a, b, box in pairs:
        P.text([[B(title, color=NAVY)]], x3, y, cw, 0.55, size=28, space_after=0)
        y += 0.6
        rs = Image.NEAREST if "ssaa" in off else Image.LANCZOS
        P.picture(badge(crop_to(load(off), box, pw, ph, rs), "OFF · " + a), x3, y, pw, ph, f"{title} off")
        P.picture(badge(crop_to(load("gems"), box, pw, ph, rs), "ON · " + b), x3 + pw + 0.15, y, pw, ph, f"{title} on")
        y += ph + 0.3

    y += 0.05
    y += P.header("Measurements", COL_X[2], y, COL_W) + 0.15
    data = CategoryChartData()
    cats = [
        "Base renderer (3.2 s)",
        "Base + dispersion (9.6 s)",
        "All but SSAA (35.5 s)",
        "All but dispersion (39.0 s)",
        "Everything on (60.3 s)",
    ]
    data.categories = cats
    data.add_series("Photon pass (1 thread)", (0, 0, 27.4, 27.7, 28.5))
    data.add_series("Render pass (12 threads)", (3.2, 9.6, 8.1, 11.3, 31.8))
    ch_h = BOTTOM - y - 2.35
    gf = P.shapes.add_chart(XL_CHART_TYPE.BAR_STACKED, Inches(x3 - 0.1), Inches(y), Inches(cw + 0.2), Inches(ch_h), data)
    gf.name = "Measurement chart"
    chart = gf.chart
    chart.font.size = Pt(22)
    chart.font.name = FONT
    chart.has_legend = True
    chart.legend.position = XL_LEGEND_POSITION.TOP
    chart.legend.include_in_layout = False
    chart.legend.font.size = Pt(22)
    plot = chart.plots[0]
    plot.gap_width = 45
    plot.overlap = 100
    for s, c in zip(plot.series, (GOLD, NAVY)):
        s.format.fill.solid()
        s.format.fill.fore_color.rgb = RGBColor(*c)
    va = chart.value_axis
    va.has_major_gridlines = True
    va.major_gridlines.format.line.color.rgb = RGBColor(0xD5, 0xDB, 0xE3)
    va.maximum_scale = 70
    va.minimum_scale = 0
    va.major_unit = 10
    va.has_title = True
    va.axis_title.text_frame.text = "seconds"
    va.axis_title.text_frame.paragraphs[0].runs[0].font.size = Pt(22)
    va.axis_title.text_frame.paragraphs[0].runs[0].font.bold = False
    va.format.line.fill.background()
    ca = chart.category_axis
    ca.format.line.color.rgb = RGBColor(0x99, 0x99, 0x99)
    ca.tick_labels.font.size = Pt(22)
    y += ch_h + 0.05
    P.text([
        [B("Conditions: "), T("hero scene at 1920×1080, 2×2 rays per pixel × 3 wavelengths, depth 12, "
                              "340 triangles, 6 M photons shot (3.3 M stored). Intel i5-12400F, 12 threads, "
                              "release build, one run each. Gathering photons is ⅔ of the render pass.")],
    ], x3, y, cw, BOTTOM - y - 0.15, size=SMALL, color=MUTED, space_after=0)

    # ---------------- column 4: bug, summary, references
    y = TOP
    y += P.header("Bug Image Example", COL_X[3], y, COL_W) + 0.3
    bw_ = (cw - 0.15) / 2
    bh_ = bw_ * 0.75
    P.picture(badge(crop_to(load("miles_morales"), (0, 0, 800, 600), bw_, bh_), "BUG"), x4, y, bw_, bh_, "Bug image")
    P.picture(badge(crop_to(load("glass"), (0, 0, 800, 600), bw_, bh_), "FIXED"), x4 + bw_ + 0.15, y, bw_, bh_, "Fixed image")
    y += bh_ + 0.2
    P.text([
        [T("Schlick was given "), T("𝐝·𝐧", font="Cambria Math"), T(", which is negative because "),
         T("𝐧", font="Cambria Math"), T(" faces the incoming ray. So "), T("(1 − 𝐝·𝐧)⁵", font="Cambria Math"),
         T(" reached 32 instead of staying in [0, 1], every bounce made it worse, "
           "and the 8-bit output clamped to black, white and red. "), B("Fix: "), T("use "),
         T("−𝐝·𝐧", font="Cambria Math"), T(", taken on the air side.")],
    ], x4, y, cw, 3.0, size=28)
    y += 3.0

    y += P.header("Test Scenes", COL_X[3], y, COL_W) + 0.3
    th_ = bw_ * 0.75
    P.picture(badge(crop_to(load("prism"), (250, 110, 560, 340), bw_, th_), "Prism, 16 λ"), x4, y, bw_, th_, "Prism test")
    P.picture(badge(crop_to(load("caustics"), (130, 90, 770, 570), bw_, th_), "Glass ball caustic"),
              x4 + bw_ + 0.15, y, bw_, th_, "Caustics test")
    y += th_ + 0.45

    y += P.header("Conclusions", COL_X[3], y, COL_W) + 0.25
    P.text([
        [B("Each effect needed its own piece of optics, "), T("and each can be switched off to see it alone.")],
        [B("Limits: "), T("fixed wavelength bands (stripes in a spectrum), one index per stone "
                          "(no birefringence or polarization), a single-threaded photon pass.")],
        [B("Next: "), T("adaptive spectral splitting (Thomas), a BVH for jewellery-sized scenes, "
                        "parallel photons with split random streams.")],
    ], x4, y, cw, 4.6, size=28, space_after=12)
    y += 4.6

    y += P.header("References", COL_X[3], y, COL_W) + 0.2
    refs = [
        ("[1] T. Whitted. An improved illumination model for shaded display. CACM 23(6), 1980.",
         "The recursive reflect/refract tree."),
        ("[2] C. Schlick. An inexpensive BRDF model for physically-based rendering. CGF 13(3), 1994.",
         "Fresnel factor, also the photon's reflect odds."),
        ("[3] S. Guy, C. Soler. Graphics gems revisited: fast and physically-based rendering of gemstones. ACM TOG 23(3), 2004.",
         "Per-channel absorption along each internal path."),
        ("[4] S. W. Thomas. Dispersive refraction in ray tracing. The Visual Computer 2(1), 1986.",
         "Index at the D line and B–G dispersion; the 57-facet cut."),
        ("[5] H. W. Jensen. Global illumination using photon maps. Rendering Techniques '96.",
         "Caustics map and the radiance estimate."),
        ("[6] M. Tolkowsky. Diamond Design. Spon, 1919.",
         "The cut's angles and table."),
    ]
    paras = []
    for cite, used in refs:
        paras.append([T(cite + " "), I("Used for: " + used, color=NAVY)])
    ref_h = BOTTOM - y - 1.9
    P.text(paras, x4, y, cw, ref_h, size=26, space_after=12)
    y += ref_h
    y += 0.45
    y += P.header("Acknowledgements", COL_X[3], y, COL_W) + 0.15
    P.text([[T("Thanks to Professor Kevin Smith for the course and guidance.")]], x4, y, cw, 0.6, size=24)

    P.save()


if __name__ == "__main__":
    main()
