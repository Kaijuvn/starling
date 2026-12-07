#!/usr/bin/env python3
"""LD Launcher icon: neon-violet isometric cube + LD monogram, all Android/desktop sizes."""
import math
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = Path("/home/user/starling/src/starling-0.9.0")
SIZES = [16, 24, 32, 48, 64, 128, 256, 512]
MASTER = 1024  # supersample, downscale for crisp edges

def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))

def rounded_mask(size, radius):
    m = Image.new("L", (size, size), 0)
    ImageDraw.Draw(m).rounded_rectangle([0, 0, size - 1, size - 1], radius=radius, fill=255)
    return m

def build_master() -> Image.Image:
    S = MASTER
    img = Image.new("RGB", (S, S))
    top, bottom = (26, 10, 46), (74, 26, 128)          # deep violet gradient
    for y in range(S):
        ImageDraw.Draw(img).line([(0, y), (S, y)], fill=lerp(top, bottom, y / S))
    # soft radial glow behind the cube
    glow = Image.new("L", (S, S), 0)
    ImageDraw.Draw(glow).ellipse([S*0.18, S*0.16, S*0.82, S*0.80], fill=110)
    glow = glow.filter(ImageFilter.GaussianBlur(S // 7))
    img = Image.composite(Image.new("RGB", (S, S), (122, 60, 220)), img, glow.point(lambda v: v // 3))

    # isometric cube, neon outline
    cx, cy, r = S/2, S*0.44, S*0.235
    top_v   = [(cx, cy - r), (cx + r*0.866, cy - r/2), (cx, cy), (cx - r*0.866, cy - r/2)]
    left_v  = [(cx - r*0.866, cy - r/2), (cx, cy), (cx, cy + r), (cx - r*0.866, cy + r/2)]
    right_v = [(cx, cy), (cx + r*0.866, cy - r/2), (cx + r*0.866, cy + r/2), (cx, cy + r)]
    neon = (216, 180, 254)
    cube = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    d = ImageDraw.Draw(cube)
    w = S // 42
    for face, fill in ((top_v, (168, 85, 247, 92)), (left_v, (126, 34, 206, 108)), (right_v, (88, 28, 160, 128))):
        d.polygon(face, fill=fill)
        d.line(face + [face[0]], fill=neon + (255,), width=w, joint="curve")
    halo = cube.filter(ImageFilter.GaussianBlur(S // 28))            # neon halo
    img = Image.alpha_composite(img.convert("RGBA"), halo)
    img = Image.alpha_composite(img, halo)
    img = Image.alpha_composite(img, cube)

    # LD monogram
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", S // 5)
    except OSError:
        font = ImageFont.load_default()
    t = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    td = ImageDraw.Draw(t)
    bb = td.textbbox((0, 0), "LD", font=font)
    td.text(((S - bb[2] + bb[0]) / 2, S*0.74 - bb[1]), "LD", font=font, fill=(243, 232, 255, 255))
    img = Image.alpha_composite(img, t.filter(ImageFilter.GaussianBlur(S // 90)))
    img = Image.alpha_composite(img, t)
    return img

def svg() -> str:
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#1a0a2e"/><stop offset="1" stop-color="#4a1a80"/>
    </linearGradient>
    <filter id="glow" x="-40%" y="-40%" width="180%" height="180%">
      <feGaussianBlur stdDeviation="3" result="b"/>
      <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
    </filter>
  </defs>
  <rect width="128" height="128" rx="26" fill="url(#bg)"/>
  <g filter="url(#glow)" stroke="#d8b4fe" stroke-width="4" stroke-linejoin="round">
    <polygon points="64,26 97,45 64,64 31,45" fill="#a855f7" fill-opacity="0.45"/>
    <polygon points="31,45 64,64 64,102 31,83" fill="#7e22ce" fill-opacity="0.5"/>
    <polygon points="64,64 97,45 97,83 64,102" fill="#581ca0" fill-opacity="0.6"/>
  </g>
  <text x="64" y="122" font-family="sans-serif" font-weight="bold" font-size="22"
        fill="#f3e8ff" text-anchor="middle">LD</text>
</svg>
"""

def main():
    master = build_master()
    for n in SIZES:
        out = ROOT / f"packaging/icons/hicolor/{n}x{n}/apps/horizon.png"
        assert out.exists(), f"missing {out}"
        icon = master.resize((n, n), Image.LANCZOS)
        if n >= 48:  # launcher icons sit on any wallpaper: give them the rounded plate
            plate = Image.new("RGBA", (n, n), (0, 0, 0, 0))
            plate.paste(icon, (0, 0), rounded_mask(n, int(n * 0.22)))
            icon = plate
        else:
            icon = icon.convert("RGB")
        icon.save(out)
        print(f"  OK  {out.relative_to(ROOT)}")
    (ROOT / "packaging/icons/hicolor/scalable/apps/horizon.svg").write_text(svg(), encoding="utf-8")
    print("  OK  packaging/icons/hicolor/scalable/apps/horizon.svg")
    fork = ROOT / "packaging/icons/fork/launcher.svg"
    if fork.exists():
        fork.write_text(svg(), encoding="utf-8")
        print("  OK  packaging/icons/fork/launcher.svg")
    master.resize((512, 512), Image.LANCZOS).save("/home/user/starling/ld_icon_preview.png")
    print("preview -> /home/user/starling/ld_icon_preview.png")

if __name__ == "__main__":
    main()
