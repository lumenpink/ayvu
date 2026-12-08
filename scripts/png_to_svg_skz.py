#!/usr/bin/env python3
"""Convert a B&W manga PNG (e.g. from Nano Banana) into an opaque-silhouette + ink SVG."""

import re
import subprocess
import sys
import tempfile
from pathlib import Path
from PIL import Image
from rembg import remove


def convert_png_to_svg(png_path: Path, out_svg: Path) -> None:
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        cut = remove(Image.open(png_path).convert("RGBA")).resize(
            (1000, 1400), Image.Resampling.LANCZOS
        )
        alpha = cut.getchannel("A")
        mask_bw = alpha.point(lambda p: 0 if p > 128 else 255).convert("1")
        sil_pbm = tmp_dir / "sil.pbm"
        sil_svg = tmp_dir / "sil.svg"
        mask_bw.save(sil_pbm)
        subprocess.run(
            ["potrace", "-s", "-t", "25", "-O", "0.8", "-o", str(sil_svg), str(sil_pbm)],
            check=True,
        )

        ink_pbm = tmp_dir / "ink.pbm"
        ink_svg = tmp_dir / "ink.svg"
        subprocess.run(
            [
                "convert",
                str(png_path),
                "-resize",
                "1000x1400!",
                "-colorspace",
                "Gray",
                "-negate",
                "-lat",
                "25x25+8%",
                "-negate",
                str(ink_pbm),
            ],
            check=True,
        )
        subprocess.run(
            ["potrace", "-s", "-t", "8", "-O", "0.6", "-o", str(ink_svg), str(ink_pbm)],
            check=True,
        )

        def extract_g(svg_text: str, fill_color: str) -> str:
            m = re.search(r'(<g[^>]*transform="[^"]+"[^>]*>.*?</g>)', svg_text, re.DOTALL)
            g = m.group(1) if m else ""
            return re.sub(r'fill="[^"]*"', f'fill="{fill_color}"', g)

        sil_g = extract_g(sil_svg.read_text(), "#faf6f2")
        ink_g = extract_g(ink_svg.read_text(), "#141013")

        out_svg.parent.mkdir(parents=True, exist_ok=True)
        out_svg.write_text(
            '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1400">\n'
            f'  <g id="silhueta-opaca">{sil_g}</g>\n'
            f'  <g id="traco-nanquim">{ink_g}</g>\n'
            "</svg>\n"
        )


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print(f"Usage: {sys.argv[0]} <input.png> <output.svg>", file=sys.stderr)
        sys.exit(1)
    convert_png_to_svg(Path(sys.argv[1]), Path(sys.argv[2]))
    print(f"Saved {sys.argv[2]}")
