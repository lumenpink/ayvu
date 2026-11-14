#!/usr/bin/env python3
"""
Gera o demonstrativo visual completo da arquitetura do Motor de Composição do Ayvu (Tickets #35 a #40).
Demonstra:
1. Quatro planos canônicos: Establishing (1.0x), Two-Shot (1.35x), Solo Medium (1.6x), Close-up (2.3x).
2. Todos os tipos de balão:
   - Squircle orgânico com rabicho curvo em cunha contínua
   - Grito/Pânico (jagged squircle serrilhado)
   - Pensamento/Sussurro (cloud balloon com bolinhas decrescentes)
   - Caption Box (90° padrão e invertido fundo preto)
3. Casos de diálogo e empilhamento:
   - Bate-bola rápido A-B-A com Stepped Docking no topo
   - Monólogo com fala grande e balanceamento sem hifenização
   - 5 personagens em cena de grupo no chão
4. Fonte Patrick Hand embutida em WOFF2 base64 diretamente no SVG
5. Moldura editorial: cabeçalho com título/autoria e rodapé canônico 1-bit chiaroscuro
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
    # Encontra os grupos de silhueta e ink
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

def squircle_path(x, y, w, h, bow=4, r=8, tail=None):
    """
    Retângulo abaulado (squircle orgânico estilo Comic Chat 96).
    Se tail fornecido: (tip_x, tip_y, base_x, base_w)
    Garante que tip_y é estritamente inferior à base do balão (tip_y > y + h).
    """
    d = []
    p0 = (x + r, y)
    d.append(f"M {p0[0]} {p0[1]}")
    # Topo abaulado
    d.append(f"C {x + w*0.3} {y - bow}, {x + w*0.7} {y - bow}, {x + w - r} {y}")
    # Canto superior direito
    d.append(f"A {r} {r} 0 0 1 {x + w} {y + r}")
    # Lateral direita abaulada
    d.append(f"C {x + w + bow} {y + h*0.3}, {x + w + bow} {y + h*0.7}, {x + w} {y + h - r}")
    # Canto inferior direito
    d.append(f"A {r} {r} 0 0 1 {x + w - r} {y + h}")
    
    # Base inferior com ou sem rabicho integrado
    if tail:
        tip_x, tip_y, base_x, base_w = tail
        # Trava de segurança: rabicho SEMPRE aponta para baixo do balão
        tip_y = max(tip_y, y + h + 18)
        t_start = min(max(base_x + base_w, x + r + 15), x + w - r)
        t_end = max(min(base_x, t_start - 12), x + r)
        
        # Linha até o início do rabicho
        d.append(f"L {t_start} {y + h}")
        # Curva suave até a ponta (com leve arqueamento)
        ctrl1_x = t_start - 2
        ctrl1_y = y + h + (tip_y - (y + h)) * 0.4
        d.append(f"Q {ctrl1_x} {ctrl1_y} {tip_x} {tip_y}")
        # Curva de volta à base
        ctrl2_x = t_end + (tip_x - t_end) * 0.35
        ctrl2_y = y + h + (tip_y - (y + h)) * 0.65
        d.append(f"Q {ctrl2_x} {ctrl2_y} {t_end} {y + h}")
        # Linha até o canto inferior esquerdo
        d.append(f"L {x + r} {y + h}")
    else:
        d.append(f"C {x + w*0.7} {y + h + bow}, {x + w*0.3} {y + h + bow}, {x + r} {y + h}")
        
    # Canto inferior esquerdo
    d.append(f"A {r} {r} 0 0 1 {x} {y + h - r}")
    # Lateral esquerda abaulada
    d.append(f"C {x - bow} {y + h*0.7}, {x - bow} {y + h*0.3}, {x} {y + r}")
    # Canto superior esquerdo
    d.append(f"A {r} {r} 0 0 1 {p0[0]} {p0[1]}")
    d.append("Z")
    return " ".join(d)

def jagged_squircle_path(x, y, w, h, tail=None):
    """Balão de grito / choque / pânico com bordas serrilhadas pontiagudas."""
    cx = x + w / 2
    cy = y + h / 2
    rx = w / 2
    ry = h / 2
    num_teeth = 22
    pts = []
    tail_inserted = False
    
    for i in range(num_teeth):
        angle = 2 * math.pi * i / num_teeth
        # Zona inferior para inserir o rabicho apontando para baixo
        if tail and not tail_inserted and (math.pi * 0.42 <= angle <= math.pi * 0.58):
            tip_x, tip_y = tail[0], tail[1]
            tip_y = max(tip_y, y + h + 20)
            base_x = tail[2] if len(tail) > 2 else cx - 15
            base_w = tail[3] if len(tail) > 3 else 30
            pts.append((base_x + base_w, y + h))
            pts.append((tip_x, tip_y))
            pts.append((base_x, y + h))
            tail_inserted = True
            continue
        dist = 1.14 if (i % 2 == 1) else 0.88
        bx = cx + rx * math.cos(angle) * dist
        by = cy + ry * math.sin(angle) * dist
        pts.append((bx, by))
        
    d = [f"M {pts[0][0]:.1f} {pts[0][1]:.1f}"]
    for p in pts[1:]:
        d.append(f"L {p[0]:.1f} {p[1]:.1f}")
    d.append("Z")
    return " ".join(d)

def cloud_balloon_path(x, y, w, h):
    """Balão de pensamento em nuvem compacta de arcos suaves."""
    cx = x + w / 2
    cy = y + h / 2
    rx = w / 2
    ry = h / 2
    num_bumps = 16
    pts = []
    for i in range(num_bumps):
        angle = 2 * math.pi * i / num_bumps
        px = cx + rx * math.cos(angle)
        py = cy + ry * math.sin(angle)
        pts.append((px, py))
    
    d = [f"M {pts[0][0]:.1f} {pts[0][1]:.1f}"]
    for i in range(len(pts)):
        p_next = pts[(i + 1) % len(pts)]
        mid_x = (pts[i][0] + p_next[0]) / 2
        mid_y = (pts[i][1] + p_next[1]) / 2
        vec_x = mid_x - cx
        vec_y = mid_y - cy
        length = math.hypot(vec_x, vec_y)
        bulge = 6.0
        ctrl_x = mid_x + (vec_x / length) * bulge
        ctrl_y = mid_y + (vec_y / length) * bulge
        d.append(f"Q {ctrl_x:.1f} {ctrl_y:.1f} {p_next[0]:.1f} {p_next[1]:.1f}")
    d.append("Z")
    return " ".join(d)

def thought_dots(tip_x, tip_y, start_x, start_y):
    """Gera 3 bolinhas decrescentes para o pensamento."""
    p1 = (start_x + (tip_x - start_x)*0.25, start_y + (tip_y - start_y)*0.25, 5.5)
    p2 = (start_x + (tip_x - start_x)*0.60, start_y + (tip_y - start_y)*0.60, 4.0)
    p3 = (start_x + (tip_x - start_x)*0.92, start_y + (tip_y - start_y)*0.92, 2.5)
    svg = f"""
    <circle cx="{p1[0]:.1f}" cy="{p1[1]:.1f}" r="{p1[2]}" fill="#ffffff" stroke="#000000" stroke-width="2"/>
    <circle cx="{p2[0]:.1f}" cy="{p2[1]:.1f}" r="{p2[2]}" fill="#ffffff" stroke="#000000" stroke-width="2"/>
    <circle cx="{p3[0]:.1f}" cy="{p3[1]:.1f}" r="{p3[2]}" fill="#ffffff" stroke="#000000" stroke-width="2"/>
    """
    return svg

def caption_box(x, y, w, h, text, subtext="", inverted=False):
    """Etiqueta de narração/ação de cantos retos 90°."""
    if inverted:
        return f"""
        <g class="caption-inverted">
          <rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#000000" stroke="#000000" stroke-width="1.5" />
          <text x="{x + 10}" y="{y + h/2 + 4}" font-family="'Patrick Hand', cursive" font-size="13" font-weight="bold" fill="#ffffff" letter-spacing="0.5">{text}</text>
        </g>"""
    else:
        return f"""
        <g class="caption-standard">
          <rect x="{x}" y="{y}" width="{w}" height="{h}" fill="#ffffff" stroke="#000000" stroke-width="2" />
          <rect x="{x + 2}" y="{y + 2}" width="{w - 4}" height="{h - 4}" fill="none" stroke="#000000" stroke-width="0.75" />
          <text x="{x + 10}" y="{y + h/2 + 4}" font-family="'Patrick Hand', cursive" font-size="13" font-weight="bold" fill="#000000">{text}</text>
        </g>"""

# 4. Montagem dos 5 Quadros Canônicos

# -------------------------------------------------------------
# QUADRO 1: ESTABLISHING (1.0x) - 5 PERSONAGENS EM CENA
# -------------------------------------------------------------
p1_w, p1_h = 760, 310
p1_ground = 285
scale_p1 = 0.52

# Maresia está na extrema esquerda (X=25), boca por volta de X=110, Y=115
# Para deixar CRISTALINO quem está falando, o balão do Maresia é ancorado
# na coluna dele (X=20 a X=310) com o rabicho apontando diretamente para sua boca!
# A Caption Box fica posicionada à direita no terço superior.

q1_content = f"""
  <!-- Backdrop HU (1.0x) -->
  <g transform="translate(0, -20) scale(0.95)">
    {hu_ink}
  </g>
  <line x1="0" y1="{p1_ground}" x2="{p1_w}" y2="{p1_ground}" stroke="#000000" stroke-width="2" stroke-dasharray="4,4" opacity="0.4"/>

  <!-- Elenco de 5 Personagens -->
  <g transform="translate(25, 65) scale({scale_p1})">{chars['shark']}</g>
  <g transform="translate(175, 79) scale({scale_p1})">{chars['arti']}</g>
  <g transform="translate(310, 84) scale({scale_p1})">{chars['billi']}</g>
  <g transform="translate(455, 119) scale({scale_p1})">{chars['brisa']}</g>
  <g transform="translate(595, 124) scale({scale_p1})">{chars['neblina']}</g>

  <!-- Balão de Fala do Maresia (Diretamente sobre ele na esquerda) -->
  <path d="{squircle_path(20, 14, 290, 64, bow=3, tail=(110, 115, 80, 24))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="35" y="38" font-family="'Patrick Hand', cursive" font-size="14" fill="#000000">Partiu treino da AAAMED aqui no HU,</text>
  <text x="35" y="56" font-family="'Patrick Hand', cursive" font-size="14" fill="#000000">ou a galera do internato já tá com medo?</text>

  <!-- Caption Box no Topo Direito -->
  {caption_box(330, 14, 415, 26, "SEGUNDA-FEIRA, 7H02. ENTRADA PRINCIPAL DO HU/UFSC...")}
"""

# -------------------------------------------------------------
# QUADRO 2: TWO-SHOT (1.35x) - BATE-BOLA RÁPIDO A-B-A
# -------------------------------------------------------------
p2_w, p2_h = 370, 340
scale_p2 = 0.68
p2_ground = 390 # corte nas coxas/joelhos

# Falante A (Maresia - Esquerda): mouth ~(105, 130)
# Falante B (Brisa - Direita): mouth ~(275, 185)

q2_content = f"""
  <!-- Backdrop HU (1.35x zoom) -->
  <g transform="translate(-160, -70) scale(1.35)">
    {hu_ink}
  </g>

  <!-- Falante A (Maresia - Esquerda) e Falante B (Brisa - Direita) -->
  <g transform="translate(10, {p2_ground - 423*scale_p2}) scale({scale_p2})">{chars['shark']}</g>
  <g transform="translate(230, {p2_ground - 320*scale_p2}) scale({scale_p2})">{chars['brisa']}</g>

  <!-- Stepped Docking A-B-A descendo do topo -->
  <!-- Balão 1 (A: Maresia - Topo Esquerda, base Y=62, tail aponta para Y=95) -->
  <path d="{squircle_path(12, 10, 215, 52, bow=3, tail=(105, 95, 75, 20))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="24" y="32" font-family="'Patrick Hand', cursive" font-size="13.5" fill="#000000">Você viu o edital do internato?!</text>
  <text x="24" y="48" font-family="'Patrick Hand', cursive" font-size="13.5" fill="#000000">Disseram que abriram 4 vagas!</text>

  <!-- Balão 2 (B: Brisa - Degrau à Direita, base Y=120, tail aponta para Y=165) -->
  <path d="{squircle_path(142, 68, 216, 52, bow=3, tail=(275, 165, 215, 20))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="154" y="90" font-family="'Patrick Hand', cursive" font-size="13.5" fill="#000000">Relaxa! A Villarrenal vai dominar</text>
  <text x="154" y="106" font-family="'Patrick Hand', cursive" font-size="13.5" fill="#000000">a pediatria inteira com folga.</text>

  <!-- Balão 3 (A: Maresia - Degrau de volta à Esquerda, base Y=178, tail aponta para Y=220) -->
  <path d="{squircle_path(14, 128, 210, 50, bow=3, tail=(100, 220, 65, 20))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="26" y="150" font-family="'Patrick Hand', cursive" font-size="13.5" fill="#000000">Então partiu comemorar logo</text>
  <text x="26" y="166" font-family="'Patrick Hand', cursive" font-size="13.5" fill="#000000">com pastel na Trindade!</text>
"""

# -------------------------------------------------------------
# QUADRO 3: SOLO MEDIUM (1.6x) - FALA GRANDE / MONÓLOGO
# -------------------------------------------------------------
p3_w, p3_h = 370, 340
scale_p3 = 0.88
p3_ground = 410

q3_content = f"""
  <!-- Backdrop HU (1.6x zoom com moldura limpa) -->
  <g transform="translate(-290, -110) scale(1.6)">
    {hu_ink}
  </g>

  <!-- Falante Único Centralizado (Neblina Twink CALIMED) -->
  <g transform="translate(110, {p3_ground - 310*scale_p3}) scale({scale_p3})">{chars['neblina']}</g>

  <!-- Caption Box Invertida [plantão] -->
  {caption_box(12, 10, 346, 24, "DIRETORIA DO CALIMED • DEFESA ESTUDANTIL", inverted=True)}

  <!-- Balão de Fala Grande (Balanceamento sem quebra no meio de palavras, base Y=160, tail aponta para Y=195) -->
  <path d="{squircle_path(16, 40, 338, 120, bow=4, tail=(200, 195, 160, 26))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="30" y="66" font-family="'Patrick Hand', cursive" font-size="14" fill="#000000">Segundo o artigo 12 do estatuto do CALIMED,</text>
  <text x="30" y="86" font-family="'Patrick Hand', cursive" font-size="14" fill="#000000">nenhuma rodada de preceptoria no HU pode</text>
  <text x="30" y="106" font-family="'Patrick Hand', cursive" font-size="14" fill="#000000">iniciar sem café coado fresco e pão de queijo</text>
  <text x="30" y="126" font-family="'Patrick Hand', cursive" font-size="14" fill="#000000">quentinho para os estudantes da emergência!</text>
  <text x="30" y="146" font-family="'Patrick Hand', cursive" font-size="14" font-weight="bold" fill="#000000">É uma questão inegociável de sobrevivência!</text>
"""

# -------------------------------------------------------------
# QUADRO 4: CLOSE-UP (2.3x) - GRITO / PÂNICO (JAGGED SQUIRCLE)
# -------------------------------------------------------------
p4_w, p4_h = 370, 340
scale_p4 = 1.15
p4_ground = 440

q4_content = f"""
  <!-- Backdrop HU (2.3x zoom - apontando para zona de céu limpo) -->
  <g transform="translate(-480, -40) scale(2.3)">
    {hu_ink}
  </g>

  <!-- Personagem em Close (Billi com piercings) -->
  <g transform="translate(120, {p4_ground - 387*scale_p4}) scale({scale_p4})">{chars['billi']}</g>

  <!-- Balão Serrilhado de Pânico / Grito (Jagged Squircle com rabicho apontando para a boca da Billi) -->
  <path d="{jagged_squircle_path(20, 18, 330, 95, tail=(210, 145, 190, 25))}" fill="#ffffff" stroke="#000000" stroke-width="3.5" />
  <text x="45" y="48" font-family="'Patrick Hand', cursive" font-size="16" font-weight="bold" fill="#000000">O PROFESSOR CHEGOU ANTES</text>
  <text x="45" y="70" font-family="'Patrick Hand', cursive" font-size="16" font-weight="bold" fill="#000000">DO HORÁRIO E JÁ TÁ COM</text>
  <text x="45" y="92" font-family="'Patrick Hand', cursive" font-size="16" font-weight="bold" fill="#000000">A LISTA DE CHAMADA NA MÃO?!</text>
"""

# -------------------------------------------------------------
# QUADRO 5: PENSAMENTO / SUSSURRO (NUVEM COM BOLINHAS)
# -------------------------------------------------------------
p5_w, p5_h = 370, 340
scale_p5_a = 0.70
scale_p5_b = 0.65
p5_ground = 380

q5_content = f"""
  <!-- Backdrop HU (1.4x zoom) -->
  <g transform="translate(-220, -85) scale(1.4)">
    {hu_ink}
  </g>

  <!-- Personagens: Brisa (Pensativa) e Arti (Ao lado) -->
  <g transform="translate(18, {p5_ground - 396*scale_p5_b}) scale({scale_p5_b})">{chars['arti']}</g>
  <g transform="translate(195, {p5_ground - 320*scale_p5_a}) scale({scale_p5_a})">{chars['brisa']}</g>

  <!-- Balão de Fala Regular do Arti (base Y=66, tail aponta para Y=105) -->
  <path d="{squircle_path(12, 14, 180, 52, bow=2, tail=(85, 105, 45, 18))}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="24" y="36" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">Calma Billi... Ele nem</text>
  <text x="24" y="52" font-family="'Patrick Hand', cursive" font-size="13" fill="#000000">achou a caneta ainda.</text>

  <!-- Balão de Pensamento da Brisa (Cloud + Bolinhas) -->
  <path d="{cloud_balloon_path(150, 72, 206, 75)}" fill="#ffffff" stroke="#000000" stroke-width="2.5" />
  <text x="168" y="96" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">Ainda bem que fingi que tava</text>
  <text x="168" y="112" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">anotando os sinais vitais...</text>
  <text x="168" y="128" font-family="'Patrick Hand', cursive" font-size="12.5" fill="#000000">Nem estudei pro quiz!</text>
  {thought_dots(255, 175, 235, 148)}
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
        src: url(data:font/woff2;charset=utf-8;base64,{patrick_hand_b64}) format('woff2');
      }}
      .tubarao_aaamed_noir-silhouette, .arti_sarouel_noir-silhouette, .billi_detailed_ink_noir-silhouette, .brisa_villarrenal_noir-silhouette, .garoa_twink_calimed-silhouette, .aly_detailed_v2_noir-silhouette {{ fill: #ffffff; stroke: none; }}
      .tubarao_aaamed_noir-ink, .arti_sarouel_noir-ink, .billi_detailed_ink_noir-ink, .brisa_villarrenal_noir-ink, .garoa_twink_calimed-ink, .aly_detailed_v2_noir-ink {{ fill: #000000; stroke: none; }}
      
      .panel-border {{ fill: #ffffff; stroke: #000000; stroke-width: 3.5; }}
      .title-text {{ font-family: 'Patrick Hand', cursive; font-size: 26px; font-weight: bold; fill: #000000; letter-spacing: 0.5px; }}
      .author-text {{ font-family: 'Patrick Hand', cursive; font-size: 16px; font-weight: bold; fill: #000000; }}
      .footer-text {{ font-family: 'Patrick Hand', cursive; font-size: 14px; fill: #111111; }}
    </style>

    <!-- Recortes de cada quadro -->
    <clipPath id="clip-q1"><rect x="0" y="0" width="{p1_w}" height="{p1_h}" rx="2"/></clipPath>
    <clipPath id="clip-q2"><rect x="0" y="0" width="{p2_w}" height="{p2_h}" rx="2"/></clipPath>
    <clipPath id="clip-q3"><rect x="0" y="0" width="{p3_w}" height="{p3_h}" rx="2"/></clipPath>
    <clipPath id="clip-q4"><rect x="0" y="0" width="{p4_w}" height="{p4_h}" rx="2"/></clipPath>
    <clipPath id="clip-q5"><rect x="0" y="0" width="{p5_w}" height="{p5_h}" rx="2"/></clipPath>
  </defs>

  <!-- Fundo Geral da Prancha -->
  <rect width="800" height="1160" fill="#ffffff" />

  <!-- ======================================================== -->
  <!-- CABEÇALHO EDITORIAL AYVU                                  -->
  <!-- ======================================================== -->
  <g transform="translate(20, 42)">
    <text x="0" y="0" class="title-text">A CHAMADA DA PRIMEIRA AULA</text>
    <text x="760" y="-3" class="author-text" text-anchor="end">Lumen Pink</text>
    <line x1="0" y1="12" x2="760" y2="12" stroke="#000000" stroke-width="2.5" />
  </g>

  <!-- ======================================================== -->
  <!-- QUADRO 1: ESTABLISHING (1.0x) • 5 PERSONAGENS EM CENA    -->
  <!-- ======================================================== -->
  <g transform="translate(20, 68)">
    <rect width="{p1_w}" height="{p1_h}" class="panel-border" />
    <g clip-path="url(#clip-q1)">
      {q1_content}
    </g>
  </g>

  <!-- ======================================================== -->
  <!-- QUADRO 2: TWO-SHOT (1.35x) • BATE-BOLA RÁPIDO A-B-A      -->
  <!-- ======================================================== -->
  <g transform="translate(20, 396)">
    <rect width="{p2_w}" height="{p2_h}" class="panel-border" />
    <g clip-path="url(#clip-q2)">
      {q2_content}
    </g>
  </g>

  <!-- ======================================================== -->
  <!-- QUADRO 3: SOLO MEDIUM (1.6x) • MONÓLOGO & FALA GRANDE    -->
  <!-- ======================================================== -->
  <g transform="translate(410, 396)">
    <rect width="{p3_w}" height="{p3_h}" class="panel-border" />
    <g clip-path="url(#clip-q3)">
      {q3_content}
    </g>
  </g>

  <!-- ======================================================== -->
  <!-- QUADRO 4: CLOSE-UP (2.3x) • GRITO / JAGGED SQUIRCLE       -->
  <!-- ======================================================== -->
  <g transform="translate(20, 754)">
    <rect width="{p4_w}" height="{p4_h}" class="panel-border" />
    <g clip-path="url(#clip-q4)">
      {q4_content}
    </g>
  </g>

  <!-- ======================================================== -->
  <!-- QUADRO 5: PENSAMENTO & SUSSURRO • NUVEM COM ARCOS        -->
  <!-- ======================================================== -->
  <g transform="translate(410, 754)">
    <rect width="{p5_w}" height="{p5_h}" class="panel-border" />
    <g clip-path="url(#clip-q5)">
      {q5_content}
    </g>
  </g>

  <!-- ======================================================== -->
  <!-- RODAPÉ CANÔNICO AYVU (COM ÍCONES 1-BIT DE CORAÇÃO E NOVELO) -->
  <!-- ======================================================== -->
  <g transform="translate(20, 1125)">
    <line x1="0" y1="0" x2="760" y2="0" stroke="#000000" stroke-width="1.5" />
    <g transform="translate(390, 20)">
      <text x="0" y="0" class="footer-text">Feito com</text>
      <g transform="translate(56, -11)">{heart_icon}</g>
      <text x="74" y="0" class="footer-text">e</text>
      <g transform="translate(86, -11)">{yarn_icon}</g>
      <text x="105" y="0" class="footer-text">no Ayvu —</text>
      <text x="168" y="0" class="footer-text" font-weight="bold">https://ayvu.2lp.in</text>
    </g>
  </g>
</svg>'''

output_path = os.path.join(OUTPUT_DIR, "prancha_composicao_demo.svg")
with open(output_path, "w") as f:
    f.write(prancha_svg)

print(f"[OK] Prancha demonstrativa atualizada com sucesso em: {output_path}")
print(f"Tamanho total: {len(prancha_svg)} bytes")
