#!/usr/bin/env python3
"""
Pipeline de processamento e vetorização estrita para o padrão Graphic Novel Noir do Ayvu.

Garante:
1. Binarização estrita 1-bit (zero grayscale, zero anti-aliasing cinza intermediário).
2. Máscara convexa/sólida opaca branca (`.silhouette`) para que o personagem bloqueie
   completamente os fundos escuros de cenários noturnos sem ficar com rosto transparente.
3. Traço em nanquim preto puro (`.ink`) de alta fidelidade gerado via Potrace.
4. Padronização em cota métrica real (pt = escala calibrada de altura).
"""

import sys
import os
import argparse
import subprocess
import re
import shutil
import numpy as np
from PIL import Image
from scipy.ndimage import binary_fill_holes

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def process_character_noir(src_jpg, output_dir=None, out_prefix=None, target_h=396, threshold_ink=150, pad=4):
    """
    Processa uma ilustração raster gerada e a converte em SVG vetorial padronizado do Ayvu.
    """
    if output_dir is None:
        output_dir = os.path.join(REPO_ROOT, "site/preview")
    os.makedirs(output_dir, exist_ok=True)
    raw_dir = os.path.join(output_dir, "raw")
    os.makedirs(raw_dir, exist_ok=True)

    im = Image.open(src_jpg)
    arr_gray = np.array(im.convert('L'))

    # Detectar bounding box do personagem descartando fundo branco
    fg_mask = arr_gray < 220
    rows = np.where(fg_mask.any(axis=1))[0]
    cols = np.where(fg_mask.any(axis=0))[0]

    if len(rows) == 0 or len(cols) == 0:
        raise ValueError(f"Nenhum traço detectado em {src_jpg}")

    r_min, r_max = max(0, rows.min() - pad), min(arr_gray.shape[0], rows.max() + pad + 1)
    c_min, c_max = max(0, cols.min() - pad), min(arr_gray.shape[1], cols.max() + pad + 1)

    cropped = im.crop((c_min, r_min, c_max, r_max))
    w_crop, h_crop = cropped.size
    scaled_w = int(round(w_crop * (target_h / h_crop)))

    # Redimensionamento de alta qualidade
    resized = cropped.resize((scaled_w, target_h), Image.Resampling.LANCZOS)
    arr_res = np.array(resized.convert('L'))

    # Binarização estrita da tinta preta
    black_ink = arr_res < threshold_ink

    # Máscara sólida convexa para silhueta opaca:
    # Varre linha a linha preenchendo o espaço entre o extremo esquerdo e direito da tinta
    # e aplica binary_fill_holes para garantir opacidade 100% no rosto e corpo.
    solid_mask = np.zeros_like(black_ink, dtype=bool)
    fg_rows = np.where(black_ink.any(axis=1))[0]
    for r in fg_rows:
        cols_in_row = np.where(black_ink[r])[0]
        if len(cols_in_row) > 0:
            solid_mask[r, cols_in_row.min():cols_in_row.max()+1] = True
    solid_mask = binary_fill_holes(solid_mask)

    # Exportar PBMs temporários para o potrace
    ink_pbm = Image.fromarray((~black_ink).astype(np.uint8) * 255).convert('1')
    sil_pbm = Image.fromarray((~solid_mask).astype(np.uint8) * 255).convert('1')

    ink_pbm_path = f"/tmp/{out_prefix}_ink.pbm"
    sil_pbm_path = f"/tmp/{out_prefix}_sil.pbm"
    ink_pbm.save(ink_pbm_path)
    sil_pbm.save(sil_pbm_path)

    ink_svg_tmp = f"/tmp/{out_prefix}_ink.svg"
    sil_svg_tmp = f"/tmp/{out_prefix}_sil.svg"

    subprocess.run(['potrace', '-s', '-t', '0', '-O', '0.1', '-W', f'{scaled_w}pt', '-H', f'{target_h}pt', '-o', ink_svg_tmp, ink_pbm_path], check=True)
    subprocess.run(['potrace', '-s', '-t', '0', '-O', '0.1', '-W', f'{scaled_w}pt', '-H', f'{target_h}pt', '-o', sil_svg_tmp, sil_pbm_path], check=True)

    with open(ink_svg_tmp) as f:
        ink_txt = f.read()
    with open(sil_svg_tmp) as f:
        sil_txt = f.read()

    ink_paths = re.findall(r'<path d=\"[^\"]+\"[^/]*/>', ink_txt)
    sil_paths = re.findall(r'<path d=\"[^\"]+\"[^/]*/>', sil_txt)

    svg_content = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {scaled_w} {target_h}" width="{scaled_w}" height="{target_h}">
  <defs>
    <style>
      .{out_prefix}-silhouette {{ fill: #ffffff; stroke: none; }}
      .{out_prefix}-ink {{ fill: #000000; stroke: none; }}
    </style>
  </defs>
  <!-- 1. Silhueta sólida 100% opaca -->
  <g class="{out_prefix}-silhouette" transform="translate(0, {target_h}) scale(0.1, -0.1)">
    {' '.join(sil_paths)}
  </g>
  <!-- 2. Tinta Nanquim Graphic Novel -->
  <g class="{out_prefix}-ink" transform="translate(0, {target_h}) scale(0.1, -0.1)">
    {' '.join(ink_paths)}
  </g>
</svg>
'''

    out_svg_path = os.path.join(output_dir, f"{out_prefix}.svg")
    out_png_path = os.path.join(output_dir, f"{out_prefix}_1bit.png")
    out_raw_path = os.path.join(raw_dir, f"{out_prefix}_raw.jpg")

    with open(out_svg_path, 'w') as f:
        f.write(svg_content)
    ink_pbm.save(out_png_path)
    shutil.copy2(src_jpg, out_raw_path)

    print(f"[OK] {out_prefix}: {scaled_w}x{target_h} pt -> {out_svg_path}")
    return scaled_w, target_h

def main():
    parser = argparse.ArgumentParser(description="Processa ilustrações para o padrão Graphic Novel Noir do Ayvu.")
    parser.add_argument("--input", "-i", required=True, help="Caminho para o JPG de entrada")
    parser.add_argument("--output-dir", "-o", default="site/preview", help="Diretório de saída dos SVGs")
    parser.add_argument("--prefix", "-p", required=True, help="Prefixo identificador do asset")
    parser.add_argument("--height", "-H", type=int, required=True, help="Altura métrica alvo em pontos (pt)")
    parser.add_argument("--threshold", "-t", type=int, default=150, help="Limiar de binarização de tinta (padrão 150)")

    args = parser.parse_args()
    process_character_noir(args.input, args.output_dir, args.prefix, args.height, args.threshold)

if __name__ == "__main__":
    main()
