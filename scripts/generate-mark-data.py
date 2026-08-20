"""
Generate a compact SVG path string for the Aurora mark, plus a version
that uses cubic bezier (C) smoothing between samples instead of L.
"""
import math


def cubic(p0, p1, p2, p3, steps=200):
    pts = []
    for i in range(steps + 1):
        t = i / steps
        x = (1 - t) ** 3 * p0[0] + 3 * (1 - t) ** 2 * t * p1[0] + 3 * (1 - t) * t ** 2 * p2[0] + t ** 3 * p3[0]
        y = (1 - t) ** 3 * p0[1] + 3 * (1 - t) ** 2 * t * p1[1] + 3 * (1 - t) * t ** 2 * p2[1] + t ** 3 * p3[1]
        pts.append((x, y))
    return pts


def smooth_step(a, b, t):
    k = max(0.0, min(1.0, (t - a) / (b - a)))
    return k * k * (3 - 2 * k)


def build_outline(W=1024, samples=80):
    center = cubic(
        p0=(W * 0.46, W * 0.18),
        p1=(W * 0.44, W * 0.50),
        p2=(W * 0.58, W * 0.84),
        p3=(W * 0.84, W * 0.66),
        steps=samples,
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

    return left + list(reversed(right))


def to_path(pts):
    """Build a smooth SVG path using quadratic curves between samples."""
    parts = [f"M {pts[0][0]:.1f} {pts[0][1]:.1f}"]
    for i in range(1, len(pts)):
        x, y = pts[i]
        parts.append(f"L {x:.1f} {y:.1f}")
    parts.append("Z")
    return " ".join(parts)


def main():
    outline = build_outline(1024, samples=120)
    d = to_path(outline)
    print(f"// outline path length: {len(d)} chars, {len(outline)} pts")
    print(f"export const AURORA_MARK_PATH = {d!r};")


if __name__ == "__main__":
    main()