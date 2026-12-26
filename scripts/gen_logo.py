#!/usr/bin/env python3
"""Generate the Vice-italic neon XENON wordmark (assets/xenon_logo.png)."""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

W, H = 960, 240
SCALE = 2
CW, CH = W * SCALE, H * SCALE
SHEAR = 0.28  # ~15.6 deg forward Vice italic slant

def shear_pt(x, y, cy):
    return (x + (cy - y) * SHEAR, y)

def poly(pts, ox, oy, sx, sy, cy):
    return [shear_pt(ox + px * sx, oy + py * sy, cy) for px, py in pts]

def letter_polys(ch):
    """Return list of filled polygons in normalized 0..1 x 0..1 box (bold italic geometric display)."""
    # Heavy geometric display strokes (Vice City / futuristic synthwave inspired)
    t = 0.24  # stroke thickness
    if ch == "X":
        return [
            [(0.02, 0.0), (0.31, 0.0), (0.98, 1.0), (0.69, 1.0)],
            [(0.69, 0.0), (0.98, 0.0), (0.31, 1.0), (0.02, 1.0)],
        ]
    if ch == "E":
        return [
            [(0.06, 0.0), (0.96, 0.0), (0.96, t), (0.06, t)],
            [(0.06, 0.5 - t * 0.45), (0.80, 0.5 - t * 0.45), (0.80, 0.5 + t * 0.45), (0.06, 0.5 + t * 0.45)],
            [(0.06, 1.0 - t), (0.96, 1.0 - t), (0.96, 1.0), (0.06, 1.0)],
            [(0.06, 0.0), (0.06 + t * 1.05, 0.0), (0.06 + t * 1.05, 1.0), (0.06, 1.0)],
        ]
    if ch == "N":
        return [
            [(0.05, 0.0), (0.05 + t * 1.02, 0.0), (0.05 + t * 1.02, 1.0), (0.05, 1.0)],
            [(0.95 - t * 1.02, 0.0), (0.95, 0.0), (0.95, 1.0), (0.95 - t * 1.02, 1.0)],
            [(0.05, 0.0), (0.05 + t * 1.18, 0.0), (0.95, 1.0), (0.95 - t * 1.18, 1.0)],
        ]
    if ch == "O":
        # Chamfered octagonal racing O with crisp horizontal/vertical thickness
        c = 0.20
        outer = [
            (c, 0.0), (1.0 - c, 0.0), (1.0, c), (1.0, 1.0 - c),
            (1.0 - c, 1.0), (c, 1.0), (0.0, 1.0 - c), (0.0, c),
        ]
        ix = 0.25
        iy = 0.23
        ic = 0.09
        inner = [
            (ix + ic, iy), (1.0 - ix - ic, iy), (1.0 - ix, iy + ic), (1.0 - ix, 1.0 - iy - ic),
            (1.0 - ix - ic, 1.0 - iy), (ix + ic, 1.0 - iy), (ix, 1.0 - iy - ic), (ix, iy + ic),
        ]
        return [("hole", outer, inner)]
    return []

def render_mask():
    mask = Image.new("L", (CW, CH), 0)
    draw = ImageDraw.Draw(mask)
    word = "XENON"
    lw = 128 * SCALE
    lh = 112 * SCALE
    gap = 28 * SCALE
    total_w = len(word) * lw + (len(word) - 1) * gap
    start_x = (CW - total_w) / 2 - 4 * SCALE
    start_y = 48 * SCALE
    cy = start_y + lh / 2

    for i, ch in enumerate(word):
        ox = start_x + i * (lw + gap)
        for p in letter_polys(ch):
            if isinstance(p, tuple) and p[0] == "hole":
                draw.polygon(poly(p[1], ox, start_y, lw, lh, cy), fill=255)
                draw.polygon(poly(p[2], ox, start_y, lw, lh, cy), fill=0)
            else:
                draw.polygon(poly(p, ox, start_y, lw, lh, cy), fill=255)

    # Signature italic Vice speed-underline swooshes
    y1 = start_y + lh + 22 * SCALE
    h1 = 9 * SCALE
    x_left = start_x - 28 * SCALE
    x_right = start_x + total_w + 18 * SCALE
    draw.polygon(
        [
            shear_pt(x_left, y1, cy),
            shear_pt(x_right, y1, cy),
            shear_pt(x_right - 14 * SCALE, y1 + h1, cy),
            shear_pt(x_left + 12 * SCALE, y1 + h1, cy),
        ],
        fill=255,
    )
    y2 = y1 + 16 * SCALE
    h2 = 4 * SCALE
    draw.polygon(
        [
            shear_pt(x_left + 90 * SCALE, y2, cy),
            shear_pt(x_right - 60 * SCALE, y2, cy),
            shear_pt(x_right - 72 * SCALE, y2 + h2, cy),
            shear_pt(x_left + 100 * SCALE, y2 + h2, cy),
        ],
        fill=180,
    )
    return mask

def make_gradient(size, stops):
    w, h = size
    grad = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    px = grad.load()
    for y in range(h):
        t = y / max(1, h - 1)
        # interpolate stops
        for i in range(len(stops) - 1):
            t0, c0 = stops[i]
            t1, c1 = stops[i + 1]
            if t0 <= t <= t1:
                u = (t - t0) / max(1e-6, t1 - t0)
                r = int(c0[0] + (c1[0] - c0[0]) * u)
                g = int(c0[1] + (c1[1] - c0[1]) * u)
                b = int(c0[2] + (c1[2] - c0[2]) * u)
                for x in range(w):
                    px[x, y] = (r, g, b, 255)
                break
    return grad

def make_horizontal_gradient(size, stops):
    w, h = size
    grad = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    px = grad.load()
    for x in range(w):
        t = x / max(1, w - 1)
        for i in range(len(stops) - 1):
            t0, c0 = stops[i]
            t1, c1 = stops[i + 1]
            if t0 <= t <= t1:
                u = (t - t0) / max(1e-6, t1 - t0)
                r = int(c0[0] + (c1[0] - c0[0]) * u)
                g = int(c0[1] + (c1[1] - c0[1]) * u)
                b = int(c0[2] + (c1[2] - c0[2]) * u)
                for y in range(h):
                    px[x, y] = (r, g, b, 255)
                break
    return grad

def main():
    mask = render_mask()
    canvas = Image.new("RGBA", (CW, CH), (0, 0, 0, 0))

    # 1. Outer soft Vice neon glow (pink-left to gold-right)
    glow_mask = mask.filter(ImageFilter.GaussianBlur(radius=18 * SCALE))
    glow_grad = make_horizontal_gradient(
        (CW, CH),
        [
            (0.0, (255, 46, 159)),
            (0.45, (255, 89, 130)),
            (0.80, (255, 168, 88)),
            (1.0, (255, 214, 102)),
        ],
    )
    glow_alpha = glow_mask.point(lambda a: min(255, int(a * 0.95)))
    glow_layer = Image.new("RGBA", (CW, CH), (0, 0, 0, 0))
    glow_layer.paste(glow_grad, (0, 0), glow_alpha)
    canvas = Image.alpha_composite(canvas, glow_layer)

    # 2. Dark crisp drop shadow for contrast over bright game sky
    shadow_mask = mask.filter(ImageFilter.MaxFilter(5))
    shadow_layer = Image.new("RGBA", (CW, CH), (12, 8, 24, 0))
    shadow_layer.putalpha(shadow_mask.point(lambda a: int(a * 0.72)))
    canvas.alpha_composite(shadow_layer, dest=(5 * SCALE, 6 * SCALE))

    # 3. Thin dark chrome rim
    rim_mask = mask.filter(ImageFilter.MaxFilter(5))
    rim_layer = Image.new("RGBA", (CW, CH), (26, 12, 36, 0))
    rim_layer.putalpha(rim_mask.point(lambda a: int(a * 0.85)))
    canvas.alpha_composite(rim_layer)

    # 4. Main Vice Sunset fill (hot magenta -> coral -> amber -> bright gold)
    fill_v = make_gradient(
        (CW, CH),
        [
            (0.00, (255, 255, 255)),
            (0.24, (255, 242, 248)),
            (0.38, (255, 62, 165)),
            (0.54, (255, 120, 108)),
            (0.70, (255, 198, 92)),
            (1.00, (255, 232, 138)),
        ],
    )
    fill_h = make_horizontal_gradient(
        (CW, CH),
        [
            (0.00, (255, 62, 165)),
            (0.50, (255, 128, 120)),
            (1.00, (255, 214, 102)),
        ],
    )
    fill = Image.blend(fill_v, fill_h, 0.36)
    fill_layer = Image.new("RGBA", (CW, CH), (0, 0, 0, 0))
    fill_layer.paste(fill, (0, 0), mask)
    canvas.alpha_composite(fill_layer)

    # 5. Crisp upper chrome highlight sheen
    sheen = Image.new("RGBA", (CW, CH), (0, 0, 0, 0))
    sd = ImageDraw.Draw(sheen)
    sd.rectangle([0, 44 * SCALE, CW, 82 * SCALE], fill=(255, 255, 255, 95))
    sd.rectangle([0, 82 * SCALE, CW, 92 * SCALE], fill=(255, 240, 210, 45))
    sheen_masked = Image.new("RGBA", (CW, CH), (0, 0, 0, 0))
    sheen_masked.paste(sheen, (0, 0), mask)
    canvas.alpha_composite(sheen_masked)

    out = canvas.resize((W, H), Image.Resampling.LANCZOS)
    out_path = Path(__file__).resolve().parent.parent / "assets" / "xenon_logo.png"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out.save(out_path, optimize=True)
    print(f"Wrote {out_path} ({out.size}, {out_path.stat().st_size} bytes)")

if __name__ == "__main__":
    main()
