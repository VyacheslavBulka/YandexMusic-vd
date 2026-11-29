"""Crop user logo to transparent brand assets + multi-size Windows ICO."""
from __future__ import annotations

import struct
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
SRC = Path(
    r"C:\Users\MTX2024\.cursor\projects\d-yamusic-rs-main\assets"
    r"\image-a2784c46-27d4-409f-b612-e292ed222058.png"
)
OUT = ROOT / "icons"
DOCS = ROOT / "docs"


def make_transparent(im: Image.Image) -> Image.Image:
    im = im.convert("RGBA")
    px = im.load()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            r, g, b, a = px[x, y]
            if r < 28 and g < 28 and b < 28:
                px[x, y] = (r, g, b, 0)
    return im


def square_pad(im: Image.Image, margin_ratio: float = 0.06) -> Image.Image:
    bbox = im.getbbox()
    if bbox:
        im = im.crop(bbox)
    side = max(im.size)
    sq = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    sq.paste(im, ((side - im.size[0]) // 2, (side - im.size[1]) // 2), im)
    m = max(1, int(side * margin_ratio))
    canvas = Image.new("RGBA", (side + 2 * m, side + 2 * m), (0, 0, 0, 0))
    canvas.paste(sq, (m, m), sq)
    return canvas


def png_bytes(im: Image.Image) -> bytes:
    from io import BytesIO

    buf = BytesIO()
    im.save(buf, format="PNG")
    return buf.getvalue()


def write_ico(path: Path, images: list[Image.Image]) -> None:
    """Write a proper ICO with embedded PNGs (Vista+)."""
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

    master = square_pad(make_transparent(Image.open(SRC))).resize(
        (1024, 1024), Image.Resampling.LANCZOS
    )
    master.save(OUT / "brand.png")
    for s in (16, 32, 48, 64, 128, 256, 512):
        master.resize((s, s), Image.Resampling.LANCZOS).save(OUT / f"brand-{s}.png")

    ico_sizes = [16, 24, 32, 48, 64, 128, 256]
    write_ico(
        OUT / "app.ico",
        [master.resize((s, s), Image.Resampling.LANCZOS) for s in ico_sizes],
    )
    master.resize((256, 256), Image.Resampling.LANCZOS).save(DOCS / "logo.png")
    print("ok", OUT / "brand.png", (OUT / "app.ico").stat().st_size, "bytes")


if __name__ == "__main__":
    main()
