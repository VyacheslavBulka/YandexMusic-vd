"""Crop the app-icon tile from a Windows preview screenshot into brand assets."""
from __future__ import annotations

import struct
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
SRC = Path(
    r"C:\Users\MTX2024\.cursor\projects\d-yamusic-rs-main\assets"
    r"\image-88483ac3-c7dc-4193-95c5-7f17528d3bf9.png"
)
OUT = ROOT / "icons"
DOCS = ROOT / "docs"


def is_grey(r: int, g: int, b: int) -> bool:
    return 20 <= r <= 55 and abs(r - g) <= 6 and abs(g - b) <= 6


def is_black(r: int, g: int, b: int) -> bool:
    return r <= 8 and g <= 8 and b <= 8


def is_spark(r: int, g: int, b: int) -> bool:
    return (r > 160 and g > 70 and b < 120) or (r > 200 and g > 200 and b > 200)


def crop_icon(im: Image.Image) -> Image.Image:
    im = im.convert("RGBA")
    w, h = im.size
    px = im.load()

    # Icon face = near-black / spark pixels below the top chrome, above the slider.
    xs: list[int] = []
    ys: list[int] = []
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if a < 8 or is_grey(r, g, b):
                continue
            if is_black(r, g, b) or is_spark(r, g, b):
                # Skip solid black title/chrome strip at the top of the screenshot.
                if y < 12:
                    continue
                # Skip the thin progress bar under the tile.
                if y > h - 10:
                    continue
                xs.append(x)
                ys.append(y)

    if not xs:
        raise SystemExit("icon tile not found in source image")

    left, right = min(xs), max(xs)
    top, bottom = min(ys), max(ys)
    side = max(right - left + 1, bottom - top + 1)
    cx = (left + right) // 2
    cy = (top + bottom) // 2
    half = (side + 1) // 2
    box = (
        max(0, cx - half),
        max(0, cy - half),
        min(w, cx - half + side),
        min(h, cy - half + side),
    )
    return im.crop(box)


def round_mask(size: int, radius: float) -> Image.Image:
    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    return mask


def to_master(im: Image.Image, size: int = 1024) -> Image.Image:
    im = im.convert("RGBA")
    # Any leftover transparency becomes black tile fill.
    solid = Image.new("RGBA", im.size, (0, 0, 0, 255))
    solid.paste(im, (0, 0), im)
    master = solid.resize((size, size), Image.Resampling.LANCZOS)
    master.putalpha(round_mask(size, radius=size * 0.22))
    return master


def png_bytes(im: Image.Image) -> bytes:
    buf = BytesIO()
    im.save(buf, format="PNG")
    return buf.getvalue()


def write_ico(path: Path, images: list[Image.Image]) -> None:
    entries = []
    offset = 6 + 16 * len(images)
    blobs = []
    for im in images:
        data = png_bytes(im)
        w, h = im.size
        entries.append((w if w < 256 else 0, h if h < 256 else 0, len(data), offset))
        blobs.append(data)
        offset += len(data)

    parts = [struct.pack("<HHH", 0, 1, len(images))]
    for w, h, size, off in entries:
        parts.append(struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, size, off))
    parts.extend(blobs)
    path.write_bytes(b"".join(parts))


def main() -> None:
    OUT.mkdir(exist_ok=True)
    DOCS.mkdir(exist_ok=True)

    tile = crop_icon(Image.open(SRC))
    print("crop", tile.size)
    master = to_master(tile)
    master.save(OUT / "brand.png")
    for s in (16, 32, 48, 64, 128, 256, 512):
        master.resize((s, s), Image.Resampling.LANCZOS).save(OUT / f"brand-{s}.png")

    write_ico(
        OUT / "app.ico",
        [master.resize((s, s), Image.Resampling.LANCZOS) for s in (16, 24, 32, 48, 64, 128, 256)],
    )
    master.resize((256, 256), Image.Resampling.LANCZOS).save(DOCS / "logo.png")
    for s, name in ((16, "16"), (32, "32"), (48, "48"), (64, "64"), (128, "128"), (256, "256")):
        master.resize((s, s), Image.Resampling.LANCZOS).save(ROOT / "packaging" / "icons" / f"{name}.png")
    print("ok", (OUT / "app.ico").stat().st_size, "bytes")


if __name__ == "__main__":
    main()
