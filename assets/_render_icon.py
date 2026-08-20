"""
Aurora (极光) app icon — Luminous Meridian (v13 — final).

One continuous calligraphic stroke. One quiet reference.

The mark is a single bezier from top to bottom-right with a width
function that swells the body and tapers the fluke. The gradient flows
continuously from glacial green at the top to deep navy at the base.

This is the committed final design — refined through twelve iterations
into a seal-like mark: a vertical curtain (aurora) with a single rising
fluke at its base (the silent DeepSeek reference).
"""

from PIL import Image, ImageDraw, ImageFilter
import math

SIZE = 1024
SCALE = 4
WORK = SIZE * SCALE

CREAM = (244, 239, 227, 255)
GLACIAL = (167, 201, 184, 255)
DEEP = (15, 40, 71, 255)


def cubic(p0, p1, p2, p3, steps=400):
    pts = []
    for i in range(steps + 1):
        t = i / steps
        x = (
            (1 - t) ** 3 * p0[0]
            + 3 * (1 - t) ** 2 * t * p1[0]
            + 3 * (1 - t) * t ** 2 * p2[0]
            + t ** 3 * p3[0]
        )
        y = (
            (1 - t) ** 3 * p0[1]
            + 3 * (1 - t) ** 2 * t * p1[1]
            + 3 * (1 - t) * t ** 2 * p2[1]
            + t ** 3 * p3[1]
        )
        pts.append((x, y))
    return pts


def smooth_step(a, b, t):
    k = max(0.0, min(1.0, (t - a) / (b - a)))
    return k * k * (3 - 2 * k)


def main():
    # Single continuous bezier: vertical curtain with a single sweep
    # outward and upward at the lower third. The centerline starts
    # top-left of canvas center, holds a quiet vertical line, then
    # curves into the fluke.
    center = cubic(
        p0=(WORK * 0.46, WORK * 0.18),
        p1=(WORK * 0.44, WORK * 0.50),
        p2=(WORK * 0.58, WORK * 0.84),
        p3=(WORK * 0.84, WORK * 0.66),
        steps=400,
    )

    def width(t):
        # Smooth envelope. Body breathes; fluke tapers with a clean
        # power curve. No discontinuities at the body→fluke transition.
        if t < 0.06:
            return 340 * smooth_step(0, 1, t / 0.06)
        if t < 0.62:
            u = (t - 0.06) / (0.62 - 0.06)
            return 340 + 55 * math.sin(u * math.pi)
        u = (t - 0.62) / (1 - 0.62)
        return 395 * (1 - u) ** 1.18 + 5

    left, right = [], []
    for i, (x, y) in enumerate(center):
        t = i / (len(center) - 1)
        if i < len(center) - 1:
            tx = center[i + 1][0] - center[i][0]
            ty = center[i + 1][1] - center[i][1]
        else:
            tx = center[i][0] - center[i - 1][0]
            ty = center[i][1] - center[i - 1][1]
        mag = math.hypot(tx, ty) or 1.0
        nx = -ty / mag
        ny = tx / mag
        w = width(t)
        left.append((x + nx * w, y + ny * w))
        right.append((x - nx * w, y - ny * w))
    outline = left + list(reversed(right))

    # Background.
    bg = Image.new("RGBA", (WORK, WORK), CREAM)
    radius = int(WORK * 0.225)
    mask = Image.new("L", (WORK, WORK), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        (0, 0, WORK - 1, WORK - 1), radius=radius, fill=255
    )
    bg.putalpha(mask)

    # Mark.
    mark = Image.new("RGBA", (WORK, WORK), (0, 0, 0, 0))
    ImageDraw.Draw(mark).polygon(outline, fill=(15, 40, 71, 255))

    # Continuous exponential vertical gradient.
    grad = Image.new("RGBA", (WORK, WORK))
    px = grad.load()
    for y in range(WORK):
        t = y / WORK
        local = 1 - math.exp(-2.8 * t)
        local = max(0.0, min(1.0, local))
        r = int(round(GLACIAL[0] * (1 - local) + DEEP[0] * local))
        g = int(round(GLACIAL[1] * (1 - local) + DEEP[1] * local))
        b = int(round(GLACIAL[2] * (1 - local) + DEEP[2] * local))
        for x in range(WORK):
            px[x, y] = (r, g, b, 255)

    alpha = mark.split()[3]
    recolored = Image.composite(grad, mark, alpha)

    # Subtle blur for organic edge.
    soft = recolored.filter(ImageFilter.GaussianBlur(radius=WORK * 0.0045))
    recolored = Image.composite(soft, recolored, recolored.split()[3])

    final = Image.alpha_composite(bg, recolored)
    final_ds = final.resize((SIZE, SIZE), Image.LANCZOS)

    final_ds.save("/Users/shawnsang/workroom/DeepSeek-Aurora/assets/aurora-icon.png", "PNG")
    flat = Image.new("RGB", (SIZE, SIZE), (250, 247, 240))
    flat.paste(final_ds, mask=final_ds.split()[3])
    flat.save("/Users/shawnsang/workroom/DeepSeek-Aurora/assets/aurora-icon-flat.png", "PNG")

    for s in (512, 256, 128, 64):
        thumb = final_ds.resize((s, s), Image.LANCZOS)
        thumb.save(f"/Users/shawnsang/workroom/DeepSeek-Aurora/assets/aurora-icon-{s}.png", "PNG")


if __name__ == "__main__":
    main()