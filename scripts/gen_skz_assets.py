#!/usr/bin/env python3
"""Generate and trace SKZ PoC assets via ComfyUI LAN API + ImageMagick + Potrace."""

import copy
import json
import os
import re
import subprocess
import tempfile
import time
import urllib.parse
import urllib.request
from pathlib import Path

COMFY_URL = os.environ.get("COMFYUI_URL", "http://192.168.3.116:8188").rstrip("/")
REPO_ROOT = Path(__file__).resolve().parent.parent
SKZ_ROOT = REPO_ROOT / "universos" / "skz"
WORKFLOW_PATH = Path(__file__).resolve().parent / "workflow_api.json"


def build_guide_png(out_png: Path) -> None:
    """Renders canonical 1000x1400 guide SVG layers into an 896x1216 PNG for ControlNet."""
    cabeca = (SKZ_ROOT / "sprites/comum/cabeca_base.svg").read_text()
    corpo = (SKZ_ROOT / "sprites/comum/corpo_padrao.svg").read_text()
    expr = (SKZ_ROOT / "sprites/comum/expressoes/neutro.svg").read_text()

    def inner(svg: str) -> str:
        s = svg[svg.find(">") + 1 :]
        return s[: s.rfind("</svg>")]

    guide_svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1400">'
        '<rect width="1000" height="1400" fill="#ffffff"/>'
        '<g fill="#ffffff" stroke="#000000" stroke-width="5">'
        f"{inner(corpo)}{inner(cabeca)}{inner(expr)}"
        "</g></svg>"
    )
    svg_tmp = out_png.with_suffix(".svg")
    svg_tmp.write_text(guide_svg)
    subprocess.run(
        ["convert", str(svg_tmp), "-resize", "896x1216!", str(out_png)],
        check=True,
    )


def upload_image(png_path: Path, remote_name: str) -> str:
    boundary = "----SarauComfyBoundary7MA4YWxkTrZu0gW"
    data = png_path.read_bytes()
    body = (
        f"--{boundary}\r\n"
        f'Content-Disposition: form-data; name="image"; filename="{remote_name}"\r\n'
        f"Content-Type: image/png\r\n\r\n"
    ).encode() + data + f"\r\n--{boundary}--\r\n".encode()

    req = urllib.request.Request(
        f"{COMFY_URL}/upload/image",
        data=body,
        headers={"Content-Type": f"multipart/form-data; boundary={boundary}"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=30) as resp:
        res = json.loads(resp.read())
    return res["name"]


def run_workflow(prompt: dict) -> bytes:
    payload = json.dumps({"prompt": prompt}).encode()
    req = urllib.request.Request(
        f"{COMFY_URL}/prompt",
        data=payload,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=30) as resp:
        prompt_id = json.loads(resp.read())["prompt_id"]

    while True:
        time.sleep(1.5)
        with urllib.request.urlopen(f"{COMFY_URL}/history/{prompt_id}", timeout=30) as resp:
            hist = json.loads(resp.read())
        if prompt_id in hist:
            outputs = hist[prompt_id]["outputs"]
            for node_out in outputs.values():
                if "images" in node_out:
                    img = node_out["images"][0]
                    q = urllib.parse.urlencode(
                        {
                            "filename": img["filename"],
                            "subfolder": img.get("subfolder", ""),
                            "type": img.get("type", "output"),
                        }
                    )
                    with urllib.request.urlopen(f"{COMFY_URL}/view?{q}", timeout=30) as ir:
                        return ir.read()


def trace_hair_png_to_svg(png_path: Path, out_svg: Path) -> None:
    """Traces generated character portrait on white background into canonical 1000x1400 hair SVG."""
    pbm_path = png_path.with_suffix(".pbm")
    raw_svg = png_path.with_suffix(".traced.svg")
    subprocess.run(
        [
            "convert",
            str(png_path),
            "-colorspace",
            "Gray",
            "-threshold",
            "62%",
            "-resize",
            "1000x1400!",
            str(pbm_path),
        ],
        check=True,
    )
    subprocess.run(
        ["potrace", "-s", "-t", "20", "-O", "0.8", "-o", str(raw_svg), str(pbm_path)],
        check=True,
    )
    traced = raw_svg.read_text()
    m = re.search(r'(<g[^>]*transform="[^"]+"[^>]*>.*?</g>)', traced, re.DOTALL)
    inner_g = m.group(1) if m else ""
    inner_g = re.sub(r'fill="[^"]*"', 'class="cabelo"', inner_g)
    svg = (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1400">\n'
        '  <g id="camada-cabelo-tras">\n'
        f"    {inner_g}\n"
        "  </g>\n"
        '  <g id="camada-cabelo-frente">\n'
        "  </g>\n"
        "</svg>\n"
    )
    out_svg.write_text(svg)


def main() -> None:
    base_wf = json.loads(WORKFLOW_PATH.read_text())
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        guide_png = tmp_dir / "guide.png"
        build_guide_png(guide_png)
        uploaded_name = upload_image(guide_png, "skz_guide_1000x1400.png")
        print(f"Uploaded guide: {uploaded_name}")

        specs = [
            (
                "hyunjin",
                "1boy, solo, k-pop idol, long dark parted hair silhouette, clean black and white anime lineart, pure white background, no shading",
                42011,
            ),
            (
                "felix",
                "1boy, solo, k-pop idol, medium layered blond hair silhouette, clean black and white anime lineart, pure white background, no shading",
                42022,
            ),
        ]

        for char_id, pos_prompt, seed in specs:
            wf = copy.deepcopy(base_wf)
            wf["3"]["inputs"]["image"] = uploaded_name
            wf["5"]["inputs"]["text"] = pos_prompt
            wf["9"]["inputs"]["seed"] = seed
            wf["11"]["inputs"]["filename_prefix"] = f"sarau_skz_{char_id}"

            print(f"Generating {char_id} on ComfyUI...")
            png_bytes = run_workflow(wf)
            png_path = tmp_dir / f"{char_id}.png"
            png_path.write_bytes(png_bytes)

            out_svg = SKZ_ROOT / "sprites" / char_id / "cabelo.svg"
            trace_hair_png_to_svg(png_path, out_svg)
            print(f"Traced -> {out_svg}")


if __name__ == "__main__":
    main()
