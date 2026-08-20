"""
Generate the SVG path data for the Aurora mark from the same bezier +
width function used in the icon renderer. Writes one or more .svg files.
"""
import math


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


def build_outline_path(W=1024):
    """Return SVG path 'd' attribute string for the mark outline (no bg)."""
    # centerline in W-space
    center = cubic(
        p0=(W * 0.46, W * 0.18),
        p1=(W * 0.44, W * 0.50),
        p2=(W * 0.58, W * 0.84),
        p3=(W * 0.84, W * 0.66),
        steps=400,
    )

    def width(t):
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

    # Build a single closed path with quadratic Bezier smoothing via
    # cubic Bezier between sampled points (T commands are simpler).
    pts = left + list(reversed(right))
    # Use L (lineTo) — many short segments approximate the smooth outline.
    parts = [f"M {pts[0][0]:.2f} {pts[0][1]:.2f}"]
    for x, y in pts[1:]:
        parts.append(f"L {x:.2f} {y:.2f}")
    parts.append("Z")
    return " ".join(parts)


def main():
    out = "/Users/shawnsang/workroom/DeepSeek-Aurora/apps/desktop/public/aurora-mark.svg"
    W = 1024
    d = build_outline_path(W)
    # An SVG with the gradient defs and the mark only (no rounded square bg)
    svg = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {W}" width="{W}" height="{W}">
  <defs>
    <linearGradient id="aurora-grad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#A7C9B8"/>
      <stop offset="35%" stop-color="#6E94A2"/>
      <stop offset="65%" stop-color="#2E5670"/>
      <stop offset="100%" stop-color="#0F2847"/>
    </linearGradient>
  </defs>
  <path d="{d}" fill="url(#aurora-grad)"/>
</svg>
"""
    with open(out, "w") as f:
        f.write(svg)
    print(f"wrote {out} ({len(svg)} bytes)")


if __name__ == "__main__":
    main()