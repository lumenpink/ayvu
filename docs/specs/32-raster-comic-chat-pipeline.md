# Especificação Técnica — Arquivamento do Pipeline Raster 1-bit e Esteira Comic Chat (#32)

- **ID do Ticket:** #32
- **Status:** Concluído / Arquivado para Transição Vetorial
- **Autora:** Lumen Pink
- **Alinhamento:** GOST 1.4.0 / Ayvu Core v2.0 / Padrão Nanquim Comic Chat (Jim Woodring)

## 1. Contexto & Motivação do Arquivamento
Durante o desenvolvimento do elenco do Ayvu, realizou-se uma intensa exploração técnica para reproduzir com máxima fidelidade estética o nanquim de alto contraste do **Microsoft Comic Chat (1996)**, ilustrado originalmente por Jim Woodring.

Como a equipe decidiu migrar a arquitetura visual para **SVG Vetorial Nativo Puro Modular** (garantindo escalabilidade infinita, zero perda de detalhes em reduções de tirinha e manutenção limpa por nós), este documento e o diretório `assets/raster_archive/` preservam integralmente todos os assets em 1-bit, scripts, prompts e parâmetros matemáticos desenvolvidos.

---

## 2. Metrologia e Escalas Anatômicas Definidas

Para corrigir distorções de altura entre os personagens humanos e mascotes no campus da UFSC, foi estabelecida uma calibração métrica rigorosa baseada na altura real em metros, adotando o **Arti (1,73 m)** como linha de base de 396 pixels de altura (~228,9 pixels por metro):

| Personagem | Altura Real | Resolução Raster | Fator Escala | Proporção / Características Anatômicas |
| :--- | :---: | :---: | :---: | :--- |
| **Arti** | 1,73 m | 157 × 396 px | 100,0% | Base humana. Sobretudo longo, calça saruel, fones e óculos redondos. |
| **Billi** | 1,69 m | 126 × 387 px | 97,7% | Rosto fiel a `perfil.jpg` (covinhas, sorriso aberto), piercings, corte shag escuro e blazer. |
| **Aly** | 1,50 m | 106 × 343 px | 86,6% | Silhueta esguia e delicada, cachos naturais nos ombros, sem colar, jaqueta esportiva e All-Star. |
| **Garoa** (Jacaré macho) | ~1,35 m | 176 × 310 px | 78,3% | *Caiman latirostris* nativamente esguio, cauda única no chão, camisa UFSC BR. |
| **Brisa** (Capivara fêmea) | ~0,80 m | 148 × 185 px | 46,7% | Altura nivelada no quadril humano, pelagem escura com estrias de linóleo. |
| **HU Fachada** | Cenário | 800 × 447 px | N/A | Torre cilíndrica com cruz, retículas de meio-tom e marquises modernistas. |

---

## 3. Prompts Utilizados na Geração Generativa

### A. Aly (Versão Final Aprovada — `comic_chat_aly_v3_1794420262302.jpg`)
> "Generate an authentic Microsoft Comic Chat (1996, Jim Woodring style) character illustration in pure dip-pen black ink of Aly.
> REFERENCE PHOTOS: Strictly match her real face and body in /home/lumen/ref/aly/perfil.jpg and /home/lumen/ref/aly/IMG_20260310_162131 (1).jpg.
> CRITICAL CONSTRAINTS:
> 1. SLENDER & PETITE BUILD: Aly is a slim, petite 1.50m young woman. She must NOT be wide, stocky, or chubby. Draw a slender, lightweight frame with narrow shoulders and slim waist.
> 2. PROPORTIONATE HEAD SIZE: Her head must be anatomically proportionate to her body (approx 6.5 to 7 heads tall). Absolutely NO oversized bobblehead.
> 3. PRESERVE HER RECOGNIZABLE FACE: Exactly replicate the sweet, beaming smile showing teeth, joyful almond eyes, and warm facial contours from perfil.jpg.
> 4. HAIR: Shoulder-length natural wavy/curly dark hair that stays close to her cheeks, neck, and shoulders. Very controlled, realistic volume (NOT puffy, NOT an afro).
> 5. NO NECKLACE: Clean, open collar/neckline without any necklace or choker.
> 6. CLOTHING: Slim casual zip-up track jacket with drawstring cords, straight-leg denim jeans, and low-top canvas sneakers (Chuck Taylor All-Star style) with white rubber toe caps.
> 7. STYLE: Jim Woodring 1996 Comic Chat nanquim ink with organic linocut lines on plain solid white background. No floor, no gray tones, no shading washes. Full body standing upright facing 3/4 front stage-left."

### B. Billi (Rosto Fiel e Linóleo — `billi_avatar_photo_face_perfect_1794415565797.jpg`)
> "Generate a Microsoft Comic Chat (1996) full-body avatar in authentic Jim Woodring dip-pen ink of Billi, strictly preserving her real facial likeness from /home/lumen/ref/billi/perfil.jpg and closeups.
> Rounded friendly face with dimples and wide authentic beaming smile, dark shag haircut with short fringe/bangs on forehead, prominent metallic bridge piercing between eyes, eyebrow piercing, lip piercings.
> Tailored dark blazer with visible linocut white groove gouges and fabric tension folds, relaxed trousers, chunky leather boots. Pure black ink on pure white background, no gray washes."

### C. Garoa / Jacaré (Nativamente Thin — `jacare_avatar_thin_native_1794411682755.jpg`)
> "Authentic 1996 Microsoft Comic Chat (Jim Woodring style) full-body mascot character illustration of a Brazilian broad-snouted caiman (Caiman latirostris).
> Slender athletic build (thin agile frame, NOT bulky, NOT wide), wearing a white UFSC BR t-shirt, standing on two hind legs with exactly ONE long tapered tail resting behind him on the ground.
> Broad friendly alligator snout, textured scutes with linocut grooves, pure black and white ink on solid white background."

### D. HU Fachada (Retícula Equilibrada — `hu_backdrop_comic_chat_balanced_1794415585863.jpg`)
> "Authentic 1996 Microsoft Comic Chat background backdrop illustration of the Hospital Universitário da UFSC (HU) in Florianópolis, based on real architectural photos.
> Concrete brutalist water tower with cross, entrance pavilions, screentone/halftone dot patterns and rhythmic window hatchings, keeping foreground sidewalk clean for characters. Pure black and white ink, balanced mid-tones."

---

## 4. Pipeline de Binarização e Máscara Nimbus

O script `assets/raster_archive/scripts/process_comic_assets.py` garantiu os seguintes requisitos matemáticos:
1. **Zero Grayscale**: Array RGB e Canal Alfa restritos a `{0, 255}`.
2. **Nimbus Mask Sólida**: Flood-fill morfológico via `scipy.ndimage.binary_dilation` a partir das bordas da imagem para demarcar o fundo externo como `Alfa = 0`, preenchendo o interior do personagem com branco opaco `(255, 255, 255, 255)`.
3. **Tratamento de Vazios Negativos Fechados**:
   - Inserção de sementes manuais nos espaços oclusos entre pernas, entre braços e corpo, e entre cauda e membros, evitando "ilhas brancas presas" no meio do corpo.
4. **Reamostragem Nearest-Neighbor**:
   - Redimensionamento usando interpolação `NEAREST` para evitar reintrodução de antialiasing cinza na matriz de pixels.

---

## 5. Árvore de Decisão para a Natasha (Por que migrar para Vetor SVG Nativo?)

1. **O Gargalo da Escala em Tirinhas**:
   - Uma tirinha padrão do Ayvu precisa acomodar personagens em painéis de ~240 px de altura, exigindo que a figura humana tenha entre 120 px e 140 px.
   - Bitmaps de 1-bit perdem detalhes finos (piercings, vincos de 1px) quando reduzidos, ou sofrem aliasing ruidoso no navegador.
2. **Modularidade das Expressões**:
   - No raster, alternar expressões faciais exigia recortes retangulares sobrepostos (`face_crop`), criando o indesejável aspecto de "adesivo colado".
   - No **Vetor SVG Nativo**, a troca de expressão ocorre com precisão cirúrgica de nós (`<g id="face">`), mantendo o corpo fixo e permitindo escalabilidade infinita sem perda de contraste.

---

## 6. Arquivos Preservados no Repositório
- `assets/raster_archive/characters/`: PNGs 1-bit finais de Arti, Billi, Aly, Garoa e Brisa.
- `assets/raster_archive/backdrops/`: Backdrop 1-bit da Fachada do HU.
- `assets/raster_archive/composites/`: Composição da cena do HU, lineup métrico e teste de oclusão sobre fundo listrado.
- `assets/raster_archive/scripts/`: Script Python completo de binarização e tratamento morfológico.
