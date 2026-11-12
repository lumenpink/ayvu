#!/usr/bin/env python3
"""
Montagem e composição de cenas e lineups métricos para Graphic Novel Noir do Ayvu.
Garante:
1. Pés alinhados na linha do chão (ground line).
2. Escala proporcional e métrica exata de cada membro do elenco.
3. Inclusão dos caminhos inline para compatibilidade com tags <img> do navegador.
"""

import os
import re

def get_char_group(svg_path, x, y):
    with open(svg_path) as f:
        txt = f.read()
    groups = re.findall(r'<g class=\"[^\"]+\" transform=\"[^\"]+\">.*?</g>', txt, re.DOTALL)
    inner = '\n  '.join(groups)
    base = os.path.basename(svg_path)
    return f'''<!-- {base} at ({x}, {y}) -->
<g transform="translate({x}, {y})">
  {inner}
</g>'''

def get_char_group_scaled(svg_path, x, target_h_original, scale, y_ground):
    with open(svg_path) as f:
        txt = f.read()
    groups = re.findall(r'<g class=\"[^\"]+\" transform=\"[^\"]+\">.*?</g>', txt, re.DOTALL)
    inner = '\n    '.join(groups)
    y_pos = y_ground - (target_h_original * scale)
    base = os.path.basename(svg_path)
    return f'''<!-- {base} at X={x}, scaled={scale} -->
  <g transform="translate({x}, {y_pos}) scale({scale})">
    {inner}
  </g>'''

def get_backdrop_group(svg_path):
    with open(svg_path) as f:
        txt = f.read()
    rect = re.search(r'<rect [^>]+/>', txt).group(0)
    bg_group = re.search(r'<g fill=\"#000000\"[^>]*>.*?</g>', txt, re.DOTALL).group(0)
    return f'''{rect}
{bg_group}'''

REPO_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def compose_all(assets_dir=None, output_dir=None):
    if assets_dir is None:
        assets_dir = os.path.join(REPO_ROOT, "site/preview")
    if output_dir is None:
        output_dir = os.path.join(REPO_ROOT, "site/preview")
    os.makedirs(output_dir, exist_ok=True)

    # 1. Lineup Oficial (1220 x 480)
    g_shark = get_char_group(f'{assets_dir}/tubarao_aaamed_noir.svg', 15, 17)
    g_arti = get_char_group(f'{assets_dir}/arti_sarouel_noir.svg', 335, 44)
    g_billi = get_char_group(f'{assets_dir}/billi_detailed_ink_noir.svg', 550, 53)
    g_aly = get_char_group(f'{assets_dir}/aly_detailed_v2_noir.svg', 690, 97)
    g_brisa = get_char_group(f'{assets_dir}/brisa_humanoid_noir.svg', 820, 120)
    g_garoa = get_char_group(f'{assets_dir}/garoa_twink_calimed.svg', 935, 130)

    lineup_svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1220 480" width="1220" height="480">
  <defs>
    <style>
      .tubarao_aaamed_noir-silhouette, .arti_sarouel_noir-silhouette, .billi_detailed_ink_noir-silhouette, .aly_detailed_v2_noir-silhouette, .brisa_humanoid_noir-silhouette, .garoa_twink_calimed-silhouette {{ fill: #ffffff; stroke: none; }}
      .tubarao_aaamed_noir-ink, .arti_sarouel_noir-ink, .billi_detailed_ink_noir-ink, .aly_detailed_v2_noir-ink, .brisa_humanoid_noir-ink, .garoa_twink_calimed-ink {{ fill: #000000; stroke: none; }}
    </style>
  </defs>
  <rect width="1220" height="480" fill="#ffffff"/>
  <line x1="10" y1="440" x2="1210" y2="440" stroke="#e5e7eb" stroke-width="2" stroke-dasharray="4,4"/>
  
  <line x1="10" y1="17" x2="325" y2="17" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="2,2"/>
  <text x="15" y="12" font-family="monospace" font-size="10" fill="#64748b">Tubarão AAAMED (1.85m)</text>
  
  <line x1="325" y1="44" x2="540" y2="44" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="2,2"/>
  <text x="335" y="39" font-family="monospace" font-size="10" fill="#64748b">Arti Saruel (1.73m)</text>
  
  <line x1="540" y1="53" x2="680" y2="53" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="2,2"/>
  <text x="550" y="48" font-family="monospace" font-size="10" fill="#64748b">Billi Detalhada (1.69m)</text>
  
  <line x1="680" y1="97" x2="810" y2="97" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="2,2"/>
  <text x="690" y="92" font-family="monospace" font-size="10" fill="#64748b">Aly Rosto Esculpido (1.50m)</text>
  
  <line x1="810" y1="120" x2="925" y2="120" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="2,2"/>
  <text x="820" y="115" font-family="monospace" font-size="10" fill="#64748b">Brisa Humanóide (1.40m)</text>
  
  <line x1="925" y1="130" x2="1210" y2="130" stroke="#cbd5e1" stroke-width="1" stroke-dasharray="2,2"/>
  <text x="935" y="125" font-family="monospace" font-size="10" fill="#64748b">Garoa CALIMED (1.35m)</text>

  {g_shark}
  {g_arti}
  {g_billi}
  {g_aly}
  {g_brisa}
  {g_garoa}
</svg>'''

    with open(f'{output_dir}/lineup_sexteto_noir.svg', 'w') as f:
        f.write(lineup_svg)

    # 2. Cena Noturna no HU (800 x 447)
    scale_hu = 0.68
    y_ground_hu = 422
    g_hu_bg = get_backdrop_group(f'{assets_dir}/hu_fachada_chiaroscuro_noir.svg')
    g_shark_hu = get_char_group_scaled(f'{assets_dir}/tubarao_aaamed_noir.svg', 10, 423, scale_hu, y_ground_hu)
    g_arti_hu = get_char_group_scaled(f'{assets_dir}/arti_sarouel_noir.svg', 225, 396, scale_hu, y_ground_hu)
    g_billi_hu = get_char_group_scaled(f'{assets_dir}/billi_detailed_ink_noir.svg', 370, 387, scale_hu, y_ground_hu)
    g_aly_hu = get_char_group_scaled(f'{assets_dir}/aly_detailed_v2_noir.svg', 465, 343, scale_hu, y_ground_hu)
    g_brisa_hu = get_char_group_scaled(f'{assets_dir}/brisa_humanoid_noir.svg', 555, 320, scale_hu, y_ground_hu)
    g_garoa_hu = get_char_group_scaled(f'{assets_dir}/garoa_twink_calimed.svg', 640, 310, scale_hu, y_ground_hu)

    scene_svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 447" width="800" height="447">
  <defs>
    <style>
      .tubarao_aaamed_noir-silhouette, .arti_sarouel_noir-silhouette, .billi_detailed_ink_noir-silhouette, .aly_detailed_v2_noir-silhouette, .brisa_humanoid_noir-silhouette, .garoa_twink_calimed-silhouette {{ fill: #ffffff; stroke: none; }}
      .tubarao_aaamed_noir-ink, .arti_sarouel_noir-ink, .billi_detailed_ink_noir-ink, .aly_detailed_v2_noir-ink, .brisa_humanoid_noir-ink, .garoa_twink_calimed-ink {{ fill: #000000; stroke: none; }}
    </style>
  </defs>
  {g_hu_bg}
  {g_shark_hu}
  {g_arti_hu}
  {g_billi_hu}
  {g_aly_hu}
  {g_brisa_hu}
  {g_garoa_hu}
</svg>'''

    with open(f'{output_dir}/scene_sexteto_hu_noir.svg', 'w') as f:
        f.write(scene_svg)
    print(f"[OK] Composições geradas em {output_dir}")

if __name__ == "__main__":
    compose_all()
