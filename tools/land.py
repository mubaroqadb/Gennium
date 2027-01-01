#!/usr/bin/env python3
"""The landscape of a new tab as pictures for the website: python3 tools/land.py

It follows `paint_land` in src/finder.rs, with the shapes of src/mark.rs, and writes site/land-day.svg and land-night.svg.
"""
import math, os

W, H = 1600, 900
LEAN, FLAT = -0.42, 0.31
SIN, COS = math.sin(LEAN), math.cos(LEAN)


def n(v):
    return f"{v:.1f}".rstrip("0").rstrip(".")


def path(points):
    return "M" + " ".join(f"{n(x)} {n(y)}" for x, y in points) + "Z"


def lean(c, x, y):
    return c[0] + x * COS - y * SIN, c[1] + x * SIN + y * COS


def orbit(c, r, thick, near):
    """Half of the ring: the one in front of the planet, or the one behind it."""
    def line(out, turns):
        for i in turns:
            a = math.radians((0 if near else 180) + i * 5)
            away = math.hypot(r * FLAT * math.cos(a), r * math.sin(a))
            yield lean(c, r * math.cos(a) + out * r * FLAT * math.cos(a) / away, r * FLAT * math.sin(a) + out * r * math.sin(a) / away)
    return path([*line(thick / 2, range(37)), *line(-thick / 2, range(36, -1, -1))])


def belt(c, r, y, thick):
    def line(y, turns):
        half = math.sqrt(max(0, 1 - y * y)) * 0.995
        for i in turns:
            at = i / 8 - 1
            yield lean(c, r * at * half, r * (y + 0.16 * (1 - at * at) * half))
    return path([*line(y - thick, range(17)), *line(y + thick, range(16, -1, -1))])


def land(night):
    planet, bands, ring = ("#4b7273", "#628c8a", "#dcb14a") if night else ("#86b9b1", "#a0cac3", "#c79a2e")
    ridges = ("#062029", "#09303b", "#0d414c") if night else ("#d9e4e1", "#c4d5d1", "#adc4bf")
    u, out = H / 860, []
    if night:
        spread = lambda i, k: (i * k + (k >> 7)) % 997 / 997
        stars = "".join(f'<circle cx="{n(W * spread(i, 6173))}" cy="{n(H * 0.62 * spread(i, 3271))}" r="{n((0.8 + spread(i, 811)) * u)}"/>' for i in range(34))
        out.append(f'<g fill="#cfd6d6" opacity=".44">{stars}</g>')
    mid, big = (W * 0.80, H - 236 * u), 124 * u
    half = lambda near: f'<path fill="{ring}" d="{orbit(mid, 232 * u, 7 * u, near)}{orbit(mid, 206 * u, 2 * u, near)}"/>'
    belts = "".join(belt(mid, big, y, t) for y, t in ((-0.34, 0.085), (0.02, 0.13), (0.36, 0.07)))
    out += [half(False), f'<circle cx="{n(mid[0])}" cy="{n(mid[1])}" r="{n(big)}" fill="{planet}"/>', f'<path fill="{bands}" d="{belts}"/>', half(True)]
    for color, (base, tall, wave, at) in zip(ridges, ((150, 30, 520, 0.6), (92, 22, 640, 2.4), (40, 14, 760, 4.4))):
        def line(x):
            p = x / u / wave * math.tau + at
            return H - (base + tall * (0.65 * math.sin(p) + 0.35 * math.sin(p * 1.7 + at))) * u
        out.append(f'<path fill="{color}" d="{path([(x, line(x)) for x in range(0, W + 1, 20)] + [(W, H), (0, H)])}"/>')
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}">{"".join(out)}</svg>\n'


for name in ("day", "night"):
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "site", f"land-{name}.svg"), "w") as f:
        f.write(land(name == "night"))
