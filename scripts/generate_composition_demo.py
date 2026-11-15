#!/usr/bin/env python3
"""
Gera o demonstrativo visual completo da arquitetura do Motor de Composição do Ayvu (Tickets #35 a #40).
Calibrado com:
1. Largura justa (tight-fit) em todos os balões com padding simétrico de 14px (zero margem direita morta).
2. Zonas 100% disjuntas: NENHUM balão sobrepõe personagens em nenhum dos 5 quadros.
3. Moldura editorial e rodapé canônico 1-bit com coração e novelo fofo.
"""

import os
import re
import math

REPO_ROOT = "/home/lumen/src/ayvu"
CHARS_DIR = os.path.join(REPO_ROOT, "assets/graphic_novel_noir/characters")
FONTS_DIR = os.path.join(REPO_ROOT, "assets/fonts")
OUTPUT_DIR = os.path.join(REPO_ROOT, "site/preview")

# 1. Carregar WOFF2 Base64 de Patrick Hand
b64_font_path = os.path.join(FONTS_DIR, "PatrickHand-Subset.woff2.b64")
with open(b64_font_path) as f:
    patrick_hand_b64 = f.read().strip()

# 2. Carregar paths de personagens e backdrop
def extract_character_inner(filename):
    path = os.path.join(CHARS_DIR, filename)
    with open(path) as f:
        txt = f.read()
    groups = re.findall(r'<g class=\"[^\"]+\" transform=\"[^\"]+\">.*?</g>', txt, re.DOTALL)
    return '\n    '.join(groups)

chars = {
    "shark": extract_character_inner("tubarao_aaamed_noir.svg"),    # 310 x 423
    "arti": extract_character_inner("arti_sarouel_noir.svg"),        # 214 x 396
    "billi": extract_character_inner("billi_detailed_ink_noir.svg"), # 246 x 387
    "brisa": extract_character_inner("brisa_villarrenal_noir.svg"),  # 162 x 320
    "neblina": extract_character_inner("garoa_twink_calimed.svg"),   # 183 x 310
    "aly": extract_character_inner("aly_detailed_v2_noir.svg"),      # 238 x 343
}

# Carregar HU backdrop paths
hu_backdrop_path = os.path.join(REPO_ROOT, "site/preview/hu_fachada_chiaroscuro_noir.svg")
with open(hu_backdrop_path) as f:
    hu_txt = f.read()
hu_rect = re.search(r'<rect [^>]+/>', hu_txt).group(0)
hu_ink = re.search(r'<g fill=\"#000000\"[^>]*>.*?</g>', hu_txt, re.DOTALL).group(0)

# 3. Geradores geométricos de balões

def squircle_path(x, y, w, h, bow=3.5, r=6.0, tail=None):
    """
    Retângulo abaulado (squircle orgânico).
    tail: (tip_x, tip_y, base_x, base_w)
    Garante que tip_y > y + h + 18 (nunca sobe).
    """
    d = []
    p0 = (x + r, y)
    d.append(f"M {p0[0]:.1f} {p0[1]:.1f}")
    # Topo abaulado
    d.append(f"C {x + w*0.25:.1f} {y - bow:.1f}, {x + w*0.75:.1f} {y - bow:.1f}, {x + w - r:.1f} {y:.1f}")
    # Canto sup dir
    d.append(f"A {r:.1f} {r:.1f} 0 0 1 {x + w:.1f} {y + r:.1f}")
    # Lateral direita
    d.append(f"C {x + w + bow:.1f} {y + h*0.25:.1f}, {x + w + bow:.1f} {y + h*0.75:.1f}, {x + w:.1f} {y + h - r:.1f}")
    # Canto inf dir
    d.append(f"A {r:.1f} {r:.1f} 0 0 1 {x + w - r:.1f} {y + h:.1f}")
    
    if tail:
        tip_x, tip_y, base_x, base_w = tail
        tip_y = max(tip_y, y + h + 18.0)
        t_start = min(max(base_x + base_w, x + r + 15), x + w - r)
        t_end = max(min(base_x, t_start - 12), x + r)
        
        d.append(f"L {t_start:.1f} {y + h:.1f}")
        ctrl1_x = t_start - 2
        ctrl1_y = y + h + (tip_y - (y + h)) * 0.35
        d.append(f"Q {ctrl1_x:.1f} {ctrl1_y:.1f} {tip_x:.1f} {tip_y:.1f}")
        ctrl2_x = t_end + (tip_x - t_end) * 0.3
        ctrl2_y = y + h + (tip_y - (y + h)) * 0.65
        d.append(f"Q {ctrl2_x:.1f} {ctrl2_y:.1f} {t_end:.1f} {y + h:.1f}")
        d.append(f"L {x + r:.1f} {y + h:.1f}")
    else:
        d.append(f"C {x + w*0.75:.1f} {y + h + bow:.1f}, {x + w*0.25:.1f} {y + h + bow:.1f}, {x + r:.1f} {y + h:.1f}")
        
    d.append(f"A {r:.1f} {r:.1f} 0 0 1 {x:.1f} {y + h - r:.1f}")
    d.append(f"C {x - bow:.1f} {y + h*0.75:.1f}, {x - bow:.1f} {y + h*0.25:.1f}, {x:.1f} {y + r:.1f}")
    d.append(f"A {r:.1f} {r:.1f} 0 0 1 {p0[0]:.1f} {p0[1]:.1f}")
    d.append("Z")
    return " ".join(d)

def jagged_squircle_path(x, y, w, h, tail=None):
    """Balão de grito / choque / pânico com dentes pontiagudos."""
    cx = x + w / 2
    cy = y + h / 2
    rx = w / 2
    ry = h / 2
    num_teeth = 22
    pts = []
    tail_inserted = False
    
    for i in range(num_teeth):
        angle = 2 * math.pi * i / num_teeth
        if tail and not tail_inserted and (math.pi * 0.44 <= angle <= math.pi * 0.56):
            tip_x, tip_y = tail[0], tail[1]
            tip_y = max(tip_y, y + h + 20)
            base_x = tail[2] if len(tail) > 2 else cx - 12
            base_w = tail[3] if len(tail) > 3 else 24
            pts.append((base_x + base_w, y + h))
            pts.append((tip_x, tip_y))
            pts.append((base_x, y + h))
            tail_inserted = True
            continue
        dist = 1.12 if (i % 2 == 1) else 0.88
        bx = cx + rx * math.cos(angle) * dist
        by = cy + ry * math.sin(angle) * dist
        pts.append((bx, by))
        
    d = [f"M {pts[0][0]:.1f} {pts[0][1]:.1f}"]
    for p in pts[1:]:
        d.append(f"L {p[0]:.1f} {p[1]:.1f}")
    d.append("Z")
    return " ".join(d)

def cloud_balloon_path(x, y, w, h):
    """Balão de pensamento em nuvem compacta de arcos."""
    cx = x + w / 2
    cy = y + h / 2
    rx = w / 2
    ry = h / 2
    num_bumps = 14
    pts = []
    for i in range(num_bumps):
        angle = 2 * math.pi * i / num_bumps
        px = cx + rx * math.cos(angle)
        py = cy + ry * math.sin(angle)
        pts.append((px, py))
    
    d = [f"M {pts[0][0]:.1f} {pts[0][1]:.1f}"]
    for i in range(len(pts)):
        p_next = pts[(i + 1) % len(pts)]
        angle_mid = (2 * math.pi * (i + 0.5)) / num_bumps
        ctrl_x = cx + rx * math.cos(angle_mid) * 1.15
        ctrl_y = cy + ry * math.sin(angle_mid) * 1.15
        d.append(f"Q {ctrl_x:.1f} {ctrl_y:.1f} {p_next[0]:.1f} {p_next[1]:.1f}")
    d.append("Z")
    return " ".join(d)

def thought_dots(c1_x, c1_y, target_x, target_y):
    """3 bolinhas decrescentes para pensamento."""
    c2_x = c1_x * 0.6 + target_x * 0.4
    c2_y = c1_y * 0.6 + target_y * 0.4
    c3_x = c1_x * 0.2 + target_x * 0.8
    c3_y = c1_y * 0.2 + target_y * 0.8
    return f"""
      <circle cx="{c1_x:.1f}" cy="{c1_y:.1f}" r="6.5" fill="#ffffff" stroke="#000000" stroke-width="2" />
      <circle cx="{c2_x:.1f}" cy="{c2_y:.1f}" r="4.5" fill="#ffffff" stroke="#000000" stroke-width="2" />
      <circle cx="{c3_x:.1f}" cy="{c3_y:.1f}" r="2.5" fill="#ffffff" stroke="#000000" stroke-width="1.8" />
    """

def caption_box(x, y, w, h, text, inverted=False):
    """Etiqueta de narração com cantos retos de 90 graus."""
    bg = "#000000" if inverted else "#ffffff"
    fg = "#ffffff" if inverted else "#000000"
    inner_stroke = "" if inverted else f'<rect x="{x+2.5:.1f}" y="{y+2.5:.1f}" width="{w-5:.1f}" height="{h-5:.1f}" fill="none" stroke="#000000" stroke-width="0.8"/>'
    return f"""
      <rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" fill="{bg}" stroke="#000000" stroke-width="2" />
      {inner_stroke}
      <text x="{x + 10:.1f}" y="{y + h*0.68:.1f}" font-family="'Patrick Hand', cursive" font-size="11.5" font-weight="bold" fill="{fg}">{text}</text>
    """

# 4. Montagem dos 5 Quadros Canônicos com ZONAS 100% DISJUNTAS

# -------------------------------------------------------------
# QUADRO 1: ESTABLISHING (1.0x) - 5 PERSONAGENS EM CENA
# -------------------------------------------------------------
# Dimensões do Quadro: 760 x 310
# Linha do Chão: Y=290
# Escala dos Personagens: 0.43 (Maresia 423*0.43 = 182px, cabeça em Y=108)
# Zona de Balões: Y=10 a Y=65 (Folga vertical de 43px até o topo da cabeça!)
# Largura do Balão: Ajustada exatamente ao texto (218px) -> Zero margem direita morta!
# -------------------------------------------------------------
p1_w, p1_h = 760, 310
p1_ground = 290
scale_p1 = 0.43

b1_w = 222
b1_h = 48
b1_x = 20
b1_y = 12

q1_content = f"""
  <!-- Backdrop HU (1.0x) -->
  <g transform="translate(0, -20) scale(0.95)">
    {hu_ink}
  </g>
  <line x1="0" y1="{p1_ground}" x2="{p1_w}" y2="{p1_ground}" stroke="#000000" stroke-width="2" stroke-dasharray="4,4" opacity="0.4"/>

  <!-- Elenco de 5 Personagens Apoiados no Chão (Cabeças abaixo de Y=105) -->
  <g transform="translate(30, {p1_ground - 423*scale_p1}) scale({scale_p1})">{chars['shark']}</g>
  <g transform="translate(170, {p1_ground - 396*scale_p1}) scale({scale_p1})">{chars['arti']}</g>
  <g transform="translate(295, {p1_ground - 387*scale_p1}) scale({scale_p1})">{chars['billi']}</g>
  <g transform="translate(425, {p1_ground - 320*scale_p1}) scale({scale_p1})">{chars['brisa']}</g>
  <g transform="translate(565, {p1_ground - 310*scale_p1}) scale({scale_p1})">{chars['neblina']}</g>

  <!-- Balão Justo do Maresia (Y=12..60, cabeça do Maresia em Y=108 -> 48px de respiro livre!) -->
  <path d="{squircle_path(b1_x, b1_y, b1_w, b1_h, bow=3, tail=(95, 125, 75, 20))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="{b1_x + 14}" y="{b1_y + 20}" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">Partiu treino da AAAMED aqui no HU,</text>
  <text x="{b1_x + 14}" y="{b1_y + 36}" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">ou a galera já tá com medo?</text>

  <!-- Caption Box no Topo Direito (X=400..740) -->
  {caption_box(410, 14, 335, 25, "SEGUNDA-FEIRA, 7H02. ENTRADA PRINCIPAL DO HU/UFSC...")}
"""

# -------------------------------------------------------------
# QUADRO 2: TWO-SHOT (1.35x) - BATE-BOLA RÁPIDO A-B-A
# -------------------------------------------------------------
# Dimensões: 370 x 340
# Enquadramento: Corte nas coxas/joelhos (Ground virtual em 470)
# Maresia (esq): 423*0.62 = 262px -> Cabeça em Y=208!
# Brisa (dir): 320*0.62 = 198px -> Cabeça em Y=272!
# Zona de Balões: Y=10 até Y=150.
# Entre Y=150 e Y=208 há mais de 58px de espaço livre!
# ZERO sobreposição entre balões e personagens!
# -------------------------------------------------------------
p2_w, p2_h = 370, 340
scale_p2 = 0.62
p2_ground = 470

q2_content = f"""
  <!-- Backdrop HU (1.35x zoom) -->
  <g transform="translate(-160, -70) scale(1.35)">
    {hu_ink}
  </g>

  <!-- Personagens Enquadrados Abaixo da Zona de Balão (Cabeças em Y=208 e Y=272) -->
  <g transform="translate(10, {p2_ground - 423*scale_p2}) scale({scale_p2})">{chars['shark']}</g>
  <g transform="translate(235, {p2_ground - 320*scale_p2}) scale({scale_p2})">{chars['brisa']}</g>

  <!-- Stepped Docking A-B-A: Balões Justos e Sem Colisão -->
  <!-- Balão 1 (A: Maresia - Topo Esq, Y=10..56, W=175) -->
  <path d="{squircle_path(14, 10, 175, 46, bow=2.5, tail=(85, 205, 60, 18))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="26" y="28" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">Você viu o edital do internato?!</text>
  <text x="26" y="44" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">Disseram que abriram 4 vagas!</text>

  <!-- Balão 2 (B: Brisa - Degrau Dir, Y=54..100, W=175) -->
  <path d="{squircle_path(180, 54, 175, 46, bow=2.5, tail=(285, 268, 225, 18))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="192" y="72" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">Relaxa! A Villarrenal vai dominar</text>
  <text x="192" y="88" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">a pediatria com folga.</text>

  <!-- Balão 3 (A: Maresia - Degrau Meio-Esq, Y=98..144, W=168) -->
  <path d="{squircle_path(24, 98, 168, 46, bow=2.5, tail=(90, 210, 65, 18))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="36" y="116" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">Então partiu comemorar logo</text>
  <text x="36" y="132" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">com pastel na Trindade!</text>
"""

# -------------------------------------------------------------
# QUADRO 3: SOLO MEDIUM (1.6x) - MONÓLOGO / FALA GRANDE
# -------------------------------------------------------------
# Colunas 100% Disjuntas:
# Coluna Esquerda (X=12 a 220): Balão de fala monólogo + Caption
# Coluna Direita (X=215 a 360): Neblina enquadrado na cintura
# Zero sobreposição horizontal e vertical!
# -------------------------------------------------------------
p3_w, p3_h = 370, 340
scale_p3 = 0.72
p3_ground = 390

q3_content = f"""
  <!-- Backdrop HU (1.6x zoom com moldura limpa) -->
  <g transform="translate(-290, -110) scale(1.6)">
    {hu_ink}
  </g>

  <!-- Falante Único na Coluna Direita (X=215..355) -->
  <g transform="translate(215, {p3_ground - 310*scale_p3}) scale({scale_p3})">{chars['neblina']}</g>

  <!-- Caption Box Invertida [plantão] no Topo Esquerdo -->
  {caption_box(12, 10, 260, 24, "DIRETORIA DO CALIMED • DEFESA ESTUDANTIL", inverted=True)}

  <!-- Balão Monólogo Justo na Coluna Esquerda (X=12..218, Y=40..176) -->
  <path d="{squircle_path(12, 40, 206, 136, bow=3, tail=(245, 185, 185, 20))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="24" y="62" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">Segundo o artigo 12 do estatuto</text>
  <text x="24" y="80" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">do CALIMED, nenhuma rodada</text>
  <text x="24" y="98" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">de preceptoria no HU pode iniciar</text>
  <text x="24" y="116" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">sem café coado fresco e pão de</text>
  <text x="24" y="134" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">queijo quentinho pra geral!</text>
  <text x="24" y="156" font-family="'Patrick Hand', cursive" font-size="12.5" font-weight="bold" fill="#000000">É questão de sobrevivência!</text>
"""

# -------------------------------------------------------------
# QUADRO 4: CLOSE-UP (2.3x) - GRITO JAGGED DA BILLI
# -------------------------------------------------------------
# Billi enquadrada no busto de Y=160 para baixo (X=115)
# Balão Serrilhado no terço superior de Y=14 até Y=96, W=250 justo
# Espaço livre entre Y=96 e Y=160 de mais de 60px!
# ZERO sobreposição!
# -------------------------------------------------------------
p4_w, p4_h = 370, 340
scale_p4 = 0.95
p4_ground = 520

b4_w = 252
b4_h = 82
b4_x = 59
b4_y = 14

q4_content = f"""
  <!-- Backdrop HU (2.3x zoom - apontando para zona de céu limpo) -->
  <g transform="translate(-480, -40) scale(2.3)">
    {hu_ink}
  </g>

  <!-- Personagem em Close no Busto (Billi, cabeça começa em Y=155) -->
  <g transform="translate(115, {p4_ground - 387*scale_p4}) scale({scale_p4})">{chars['billi']}</g>

  <!-- Balão Serrilhado Justo no Terço Superior (Y=14..96) -->
  <path d="{jagged_squircle_path(b4_x, b4_y, b4_w, b4_h, tail=(190, 175, 175, 20))}" fill="#ffffff" stroke="#000000" stroke-width="3.5" />
  <text x="{b4_x + 18}" y="42" font-family="'Patrick Hand', cursive" font-size="15" font-weight="bold" fill="#000000">O PROFESSOR CHEGOU ANTES</text>
  <text x="{b4_x + 18}" y="62" font-family="'Patrick Hand', cursive" font-size="15" font-weight="bold" fill="#000000">DO HORÁRIO E JÁ TÁ COM A</text>
  <text x="{b4_x + 18}" y="82" font-family="'Patrick Hand', cursive" font-size="15" font-weight="bold" fill="#000000">LISTA DE CHAMADA NA MÃO?!</text>
"""

# -------------------------------------------------------------
# QUADRO 5: TWO-SHOT PENSAMENTO (ARTI & BRISA)
# -------------------------------------------------------------
# Arti (esq, cabeça em Y=165)
# Brisa (dir, cabeça em Y=195)
# Balão Fala do Arti: Y=12..58, W=145 justo
# Balão Pensamento da Brisa: Y=64..134, W=175 justo
# Zero colisão com os personagens!
# -------------------------------------------------------------
p5_w, p5_h = 370, 340
scale_p5_a = 0.65
scale_p5_b = 0.60
p5_ground = 410

q5_content = f"""
  <!-- Backdrop HU (1.4x zoom) -->
  <g transform="translate(-220, -85) scale(1.4)">
    {hu_ink}
  </g>

  <!-- Personagens Enquadrados Abaixo dos Balões -->
  <g transform="translate(20, {p5_ground - 396*scale_p5_b}) scale({scale_p5_b})">{chars['arti']}</g>
  <g transform="translate(210, {p5_ground - 320*scale_p5_a}) scale({scale_p5_a})">{chars['brisa']}</g>

  <!-- Balão Justo de Fala Regular do Arti (Y=12..58, W=140) -->
  <path d="{squircle_path(14, 12, 142, 46, bow=2, tail=(75, 175, 50, 16))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="26" y="30" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">Calma Billi... Ele nem</text>
  <text x="26" y="46" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">achou a caneta ainda.</text>

  <!-- Balão de Pensamento Justo da Brisa (Y=62..130, W=175) -->
  <path d="{cloud_balloon_path(175, 62, 178, 68)}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="190" y="84" font-family="'Patrick Hand', cursive" font-size="12" fill="#000000">Ainda bem que fingi que</text>
  <text x="190" y="99" font-family="'Patrick Hand', cursive" font-size="12" fill="#000000">tava anotando sinais...</text>
  <text x="190" y="114" font-family="'Patrick Hand', cursive" font-size="12" fill="#000000">Nem estudei pro quiz!</text>
  {thought_dots(250, 134, 255, 195)}
"""

# 5. Ícones do Rodapé (Coração 1-bit e Novelo de Lã Inconfundível)
heart_icon = '<path d="M 12 21.35 C 11.5 20.9 3 13.5 3 7.5 C 3 4.4 5.4 2 8.5 2 C 10.3 2 11.9 2.9 12 4.3 C 12.1 2.9 13.7 2 15.5 2 C 18.6 2 21 4.4 21 7.5 C 21 13.5 12.5 20.9 12 21.35 Z" fill="#000000" stroke="none" transform="translate(0, -2) scale(0.65)"/>'

yarn_icon = """<g transform="translate(0, -3) scale(0.65)">
  <circle cx="12" cy="12" r="10" fill="#ffffff" stroke="#000000" stroke-width="2"/>
  <path d="M 4 10 C 8 7 16 7 20 10 M 3 14 C 7 12 17 12 21 14 M 6 18 C 10 20 14 20 18 18 M 8 4 C 11 8 11 16 8 20 M 13 3 C 15 8 15 16 13 21 M 17 5 C 15 9 15 15 17 19 M 18 20 C 19 23 21 24 23 23" fill="none" stroke="#000000" stroke-width="1.6" stroke-linecap="round"/>
</g>"""

# 6. Composição Geral da Prancha (800 x 1160)
prancha_svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 1160" width="800" height="1160">
  <defs>
    <style>
      @font-face {{
        font-family: 'Patrick Hand';
        font-style: normal;
        font-weight: 400;
        src: url('data:font/woff2;charset=utf-8;base64,{patrick_hand_b64}') format('woff2');
      }}
      text {{
        user-select: none;
      }}
    </style>

    <clipPath id="clip-q1"><rect x="0" y="0" width="{p1_w}" height="{p1_h}" rx="4" ry="4" /></clipPath>
    <clipPath id="clip-q2"><rect x="0" y="0" width="{p2_w}" height="{p2_h}" rx="4" ry="4" /></clipPath>
    <clipPath id="clip-q3"><rect x="0" y="0" width="{p3_w}" height="{p3_h}" rx="4" ry="4" /></clipPath>
    <clipPath id="clip-q4"><rect x="0" y="0" width="{p4_w}" height="{p4_h}" rx="4" ry="4" /></clipPath>
    <clipPath id="clip-q5"><rect x="0" y="0" width="{p5_w}" height="{p5_h}" rx="4" ry="4" /></clipPath>
  </defs>

  <!-- Fundo da Prancha Editorial -->
  <rect width="100%" height="100%" fill="#ffffff" />

  <!-- Cabeçalho Editorial Ayvu -->
  <g transform="translate(20, 36)">
    <text x="0" y="0" font-family="'Patrick Hand', cursive" font-size="22" font-weight="bold" fill="#000000" letter-spacing="1">A CHAMADA DA PRIMEIRA AULA</text>
    <text x="760" y="0" font-family="'Patrick Hand', cursive" font-size="15" fill="#000000" text-anchor="end">Lumen Pink</text>
    <line x1="0" y1="12" x2="760" y2="12" stroke="#000000" stroke-width="1.8" />
  </g>

  <!-- FILA 1: QUADRO 1 (ESTABLISHING 1.0x - 5 PERSONAGENS) -->
  <g transform="translate(20, 65)">
    <g clip-path="url(#clip-q1)">
      {q1_content}
    </g>
    <rect x="0" y="0" width="{p1_w}" height="{p1_h}" fill="none" stroke="#000000" stroke-width="3" rx="4" ry="4" />
  </g>

  <!-- FILA 2: QUADRO 2 (TWO-SHOT A-B-A) e QUADRO 3 (SOLO MEDIUM MONÓLOGO) -->
  <g transform="translate(20, 395)">
    <!-- Quadro 2 -->
    <g transform="translate(0, 0)">
      <g clip-path="url(#clip-q2)">
        {q2_content}
      </g>
      <rect x="0" y="0" width="{p2_w}" height="{p2_h}" fill="none" stroke="#000000" stroke-width="3" rx="4" ry="4" />
    </g>

    <!-- Quadro 3 -->
    <g transform="translate(390, 0)">
      <g clip-path="url(#clip-q3)">
        {q3_content}
      </g>
      <rect x="0" y="0" width="{p3_w}" height="{p3_h}" fill="none" stroke="#000000" stroke-width="3" rx="4" ry="4" />
    </g>
  </g>

  <!-- FILA 3: QUADRO 4 (CLOSE-UP JAGGED) e QUADRO 5 (TWO-SHOT PENSAMENTO) -->
  <g transform="translate(20, 755)">
    <!-- Quadro 4 -->
    <g transform="translate(0, 0)">
      <g clip-path="url(#clip-q4)">
        {q4_content}
      </g>
      <rect x="0" y="0" width="{p4_w}" height="{p4_h}" fill="none" stroke="#000000" stroke-width="3" rx="4" ry="4" />
    </g>

    <!-- Quadro 5 -->
    <g transform="translate(390, 0)">
      <g clip-path="url(#clip-q5)">
        {q5_content}
      </g>
      <rect x="0" y="0" width="{p5_w}" height="{p5_h}" fill="none" stroke="#000000" stroke-width="3" rx="4" ry="4" />
    </g>
  </g>

  <!-- Rodapé Canônico Ayvu (1-bit com Coração e Novelo de Lã) -->
  <g transform="translate(20, 1125)">
    <line x1="0" y1="0" x2="760" y2="0" stroke="#000000" stroke-width="1.2" />
    <g transform="translate(760, 20)" text-anchor="end">
      <text x="-165" y="0" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">Feito com</text>
      <g transform="translate(-160, -9)">{heart_icon}</g>
      <text x="-132" y="0" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">e</text>
      <g transform="translate(-125, -9)">{yarn_icon}</g>
      <text x="0" y="0" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">no Ayvu — https://ayvu.2lp.in</text>
    </g>
  </g>
</svg>
'''

out_path = os.path.join(OUTPUT_DIR, "prancha_composicao_demo.svg")
with open(out_path, "w") as f:
    f.write(prancha_svg)

print(f"[OK] Prancha calibrada gerada em: {out_path}")
print(f"Tamanho total: {len(prancha_svg)} bytes")
