# Pipeline e Especificação Técnica — Graphic Novel Noir / Chiaroscuro (#33)

- **Status:** Homologado / Documentação de Pipeline
- **Alinhamento:** GOST 1.4.0 / Ayvu Core v2.0 / Padrão Chiaroscuro Geométrico / Fotos de Referência (`~/ref`)
- **Público:** Natasha

---

## 1. Contexto e Árvore de Decisão

### O Problema do Vetor Procedural Primitivo
Nas fases iniciais de exploração vetorial nativa, tentou-se vetorizar os personagens usando fórmulas analíticas e polígonos procedurais. O resultado convergiu para um estilo "Bitmoji" ou "vetor corporativo infantilizado", desprovido da dramaticidade, peso gráfico e expressividade requeridos pelo ecossistema Ayvu. A abordagem procedural foi formalmente descartada.

### A Escolha: Graphic Novel Noir / Chiaroscuro Geométrico
Optou-se pela estética clássica de **Graphic Novel Noir** em alto contraste estrito, inspirada em Frank Miller (*Sin City*), David Mazzucchelli (*Batman: Ano Um*) e Will Eisner (*The Spirit*):
- **Massas de Sombra em Preto Puro (`#000000`):** Blocos sólidos e geométricos que esculpem roupas, cortes e anatomia.
- **Zero Meio-Tom / Zero Gradiente:** 100% binário preto e branco.
- **Silhueta Convexa Opaca (`#ffffff`):** Cada SVG contém uma camada `.silhouette` branca opaca subjacente à tinta (`.ink`). Isso resolve o problema que fazia rostos e peitorais ficarem transparentes quando sobrepostos a fundos escuros (como o céu noturno do HU).
- **Detalhes Faciais em Bico-de-Pena:** Para evitar que o chiaroscuro devorasse narizes e traços delicados, a binarização foi calibrada para preservar a ponte nasal, as asas e narinas, as covinhas e os piercings metálicos.

---

## 2. Decisões Anatômicas e Canônicas do Elenco

1. **Arti (1,73 m • 396 pt):**
   - Rosto doce, amigável e acolhedor (rejeitado o visual severo de assassino/John Wick).
   - Óculos redondos perfeitos de aros pretos finos, cavanhaque alinhado e fones de ouvido circum-aurais no pescoço.
   - **Calças Saruel (*drop-crotch harem pants*):** Cavalo rebaixado marcante com pregas volumosas afunilando em botas tratoradas sobre casaco longo aberto.
2. **Billi (1,69 m • 387 pt):**
   - Postura canônica elegante com blazer de alfaiataria médica e corte shag escuro com franja desfiada.
   - **Conjunto Completo de Piercings:** *Bridge piercing* entre os olhos sobre a ponte nasal, transversal na sobrancelha esquerda, *nostril* na narina esquerda e piercings labiais com esferas prateadas contrastadas.
   - Nariz expressivo com traço contínuo e covinhas nas bochechas.
3. **Aly (1,50 m • 343 pt):**
   - Fidelidade facial a `perfil.jpg` e `IMG_20260310_162131 (1).jpg`: sorriso doce e aberto mostrando dentes superiores, olhos amendoados e cachos nos ombros.
   - Nariz esculpido a nanquim (não lavado em branco puro).
   - **Biotipo Calibrado:** Silhueta feminina sutilmente acinturada (eliminando excesso pesado sem torná-la esquelética/esguia irreal), com jaqueta esportiva ajustada, jeans e All-Star.
4. **Garoa (1,35 m • 310 pt):**
   - Jacaré-de-papo-amarelo (*Caiman latirostris*) bípede.
   - Biotipo **Twink** (esguio, jovem e delicado, não halterofilista).
   - Camiseta esportiva preta com o letreiro **CALIMED** em negativo branco (Centro Acadêmico da Medicina da UFSC) e cauda única apoiada no chão.
5. **Tubarão AAAMEDUFSC (1,85 m • 423 pt):**
   - Novo mascote antropomórfico bípede, porte atlético e musculoso (1,85 m).
   - Camiseta esportiva da **AAAMED-UFSC** (Associação Atlética Acadêmica da Medicina da UFSC).
6. **Brisa Villarrenal (1,40 m • 320 pt):**
   - Capivara antropomórfica bípede.
   - **Proporção Humanoide:** Reduzida a silhueta esférica anterior para proporções bípedes proporcionais e esguias (~1:3 de largura/altura, 100 pt de largura), mantendo a cabeça/focinho dócil de capivara, blusão com a inscrição **Villarrenal** e saia plissada.
7. **Fachada Real do Hospital Universitário (HU UFSC):**
   - Fiel às fotos reais de Trindade (`/home/lumen/ref/ref/backdrops/hu/`): torre cilíndrica à esquerda com o brasão da UFSC, 3 pavilhões hospitalares em perspectiva escalonada, brises horizontais, totem monumental e iluminação do campus.

---

## 3. Matriz de Alturas e Cotas Métricas

A escala é unificada tendo o solo fixado na coordenada Y = 440 do canvas:

| Personagem | Identificador | Altura Real | Altura SVG | Largura SVG | % Arti |
|---|---|---|---|---|---|
| **Tubarão AAAMED** | `tubarao_aaamed_noir` | 1,85 m | 423 pt | 310 pt | 106,8% |
| **Arti** | `arti_sarouel_noir` | 1,73 m | 396 pt | 205 pt | 100,0% |
| **Billi** | `billi_detailed_ink_noir` | 1,69 m | 387 pt | 127 pt | 97,7% |
| **Aly** | `aly_detailed_v2_noir` | 1,50 m | 343 pt | 115 pt | 86,6% |
| **Brisa** | `brisa_humanoid_noir` | 1,40 m | 320 pt | 100 pt | 80,8% |
| **Garoa** | `garoa_twink_calimed` | 1,35 m | 310 pt | 183 pt | 78,3% |

---

## 4. Catálogo de Prompts Oficiais para Geração

A Natasha deve usar estes prompts exatos como base para reproduzir os personagens ou estendê-los para as 8 expressões canônicas (`happy`, `sad`, `thinking`, `shouting`, `angry`, `scared`, `laughing`, `neutral`).

### A. Arti (Saruel & Doce)
```text
Full-body character illustration in stark graphic novel noir ink style, 100% binary black and white only (#000000 and #ffffff), absolutely zero gray tones, no gradients, no color, pure clean black ink on an immaculate pure solid white background. Full-length portrait of Arti, an academic man (1.73m stature) standing upright in a relaxed 3/4 stage-left stance. Arti has a sweet, gentle, welcoming smile showing subtle teeth and warm friendly cheeks; intelligent kind eyes clearly visible through delicate thin round black spectacles. Neatly groomed dark goatee and moustache. Long straight dark hair framing his head and cascading smoothly down over his shoulders. Sleek over-ear headphones slung casually around his neck. He is wearing his iconic voluminous avant-garde drop-crotch sarouel trousers (harem pants) featuring a very low dropped crotch and rich angular fabric folds and deep drapery tapering down into rugged combat boots with chunky geometric lug soles. An open long trench coat / duster reaching past his knees billows open at his sides, fully displaying the distinctive dropped-crotch sarouel silhouette. Heavy black chiaroscuro shadow shapes, razor-sharp crisp ink line art, clean silhouette isolated on pure white background.
```

### B. Billi (Piercings & Nanquim Detalhado)
```text
Graphic novel noir character illustration in authentic David Mazzucchelli (Batman: Year One) and Frank Miller black-and-white ink tradition. Full-body portrait of Billi standing upright in a confident 3/4 stage-left stance, filling the vertical frame from head to boots. 100% pure binary black and white (#000000 ink on #ffffff background), zero gray halftones, zero color, zero wash.

CRITICAL FOCUS - HIGH DEFINITION FACIAL INKWORK & PIERCINGS:
- FULLY ARTICULATED, DETAILED NOSE: Defined nasal bridge with sharp continuous black pen lines tracing the curve of the bridge from brow to tip, crisp angular chiaroscuro ink shadow defining the side of the nose, distinct curved nostril wings and dark shaded nostrils, fully visible sculptural nose structure (NOT a blank white space).
- COMPLETE SIGNATURE PIERCINGS:
  1. Horizontal bridge piercing across the upper nasal bridge between the inner eye corners, clearly showing two distinct metallic spherical studs and barbell.
  2. Eyebrow piercing on her left eyebrow (sharp hoop or dual-bead curved barbell).
  3. Nostril piercing stud on her left nostril.
  4. Lower lip piercing studs with white specular dots.
  All piercings drawn with crisp micro-line inkwork and high-contrast white glints.
- EXPRESSION & EYES: Joyful, beaming wide smile showing clean white upper teeth, defined lips, pronounced authentic nasolabial smile lines, cheek dimples. Expressive almond-shaped eyes with winged black eyeliner, delicate eyelids, fine lower lashes, and dark inked irises with bright white catchlights.
- HAIR: Shag haircut in rich solid black ink with textured choppy fringe bangs across forehead, volume at temples, and spiky layered ends around ears and neck, accented with fine negative-space white ink lines.
- BODY & ATTIRE: Canonical 1.69m height proportion. Dark tailored blazer with crisp lapels, casual black shirt underneath, dark straight-leg trousers with sharp white crease lines, and black leather ankle boots.
- Clean vector-ready solid white background (#ffffff).
```

### C. Aly (Rosto Esculpido & Silhueta Valorizada)
```text
Full-body Graphic Novel Noir character illustration of Aly based on the woman in the reference photos, rendered in the iconic pen-and-brush chiaroscuro comic style of David Mazzucchelli (Batman: Year One) and Will Eisner.

STRICT INKING RULES:
100% binary pure black and white (#000000 and #ffffff). Absolutely zero grey tones, zero halftones, zero color, zero screentones. Crisp black ink outlines and bold solid black shadow fills isolated on a pure flat solid white background (#ffffff).

FACIAL INKWORK & LIKENESS (TOP PRIORITY):
- Accurately captures Aly's face from reference photos (~/ref/aly/perfil.jpg).
- SMILE: Authentic, radiant, wide open-mouthed sweet smile displaying a bright clean row of white upper teeth, dark inky mouth interior, pronounced curving nasolabial smile lines, and high lifted smiling apple cheeks.
- NOSE: Fully articulated, sculptural nose! Definite black ink linework defining the nose bridge from the eyebrow down to the rounded tip. Finely inked nostril curves, with sharp angular black chiaroscuro shadow along the side and beneath the tip so the nose stands out with three-dimensional graphic weight on her face (never a blank void).
- EYES: Warm, expressive dark almond eyes with smiling lower eye crinkles, defined upper eyelid creases, delicate eyelashes, and natural full dark eyebrows.
- HAIR: Rich, voluminous shoulder-length brunette curls and waves rendered with expressive ink strokes, curls framing her cheeks, and rich deep black shadow blocks. Clean bare forehead (no paint/writing). Clean neck, no necklace.

PETITE FEMININE BODY & ATTIRE:
- Full-length standing figure (petite 1.50m height) facing 3/4 stage-left with natural poise.
- Flattering, feminine silhouette: neatly tapered waist, naturally proportionate bust and hips with smooth, elegant curves (flattering and tailored, NOT baggy or boxy).
- Casual zip-up track jacket tailored neatly at the waist with crisp fold lines, dramatic black chiaroscuro shadow blocking, and a vertical front zipper rendered in crisp white negative space.
- Classic straight-to-slim jeans contouring her legs, low-top canvas sneakers (Chuck Taylor style with white rubber toe caps).
```

### D. Garoa (Twink CALIMED)
```text
Generate an authentic Graphic Novel illustration of Garoa, the bipedal caiman mascot of UFSC, with a TWINK / SLENDER & DELICATE build (NOT bodybuilder, NOT muscular).

CHARACTER IDENTITY:
- Garoa: Male Caiman latirostris (broad-snouted caiman).
- Stature & Build: TWINK / YOUTHFUL, SLENDER, DELICATE & LIGHTWEIGHT bipedal frame (approx 1.35m tall). He has a lean, charming, youthful build.
- Broad characteristic caiman snout with a playful, cute, toothy grin and friendly eyes.
- Graceful tail resting on the ground behind his feet.
- CLOTHING: Wearing a casual short-sleeve t-shirt with the bold lettering "CALIMED" (or "CALI" on top and "MED" below) in crisp white negative block text on a black t-shirt.
- Clean open negative spaces between arms, legs, and tail.

STYLE:
- Graphic novel ink in 100% binary black and white (#000000 and #ffffff). Zero grays, zero halftones, zero color.
- Solid black shadow masses with crisp white cuts.
- Full-body standing upright facing 3/4 stage-left on a pure solid flat white background (#ffffff). Clean silhouette for vectorization.
```

### E. Tubarão AAAMEDUFSC
```text
Generate an authentic Graphic Novel character illustration of a new anthropomorphic mascot: a MUSCULAR / POWERFUL ATHLETIC SHARK (Tubarão da AAAMEDUFSC).

CHARACTER IDENTITY:
- Species: Anthropomorphic Great White Shark bipedal character.
- Stature & Build: IMPOSING, MUSCULAR, POWERFUL ATHLETIC BUILD (heavy shoulders, strong arms, athletic stance, standing ~1.85m tall).
- Shark head with wide confident grin displaying sharp triangular shark teeth, dorsal fin visible on back, gills along neck, and sleek marine skin.
- CLOTHING: Wearing a sporty short-sleeve athletic college jersey/t-shirt representing AAAMEDUFSC (Associação Atlética Acadêmica da Medicina da UFSC).
- Lettering across the chest: bold block text "AAAMED" on the top line and "UFSC" on the bottom line, cut in crisp negative white on a dark shirt.
- Athletic shorts or training pants, bare webbed shark feet or athletic shoes.

STYLE:
- Graphic novel ink in 100% binary black and white (#000000 and #ffffff). Zero grays, zero halftones, zero color.
- Bold chiaroscuro shadow blocks carving his muscular physique.
- Full-body standing upright facing 3/4 stage-left on a pure solid flat white background (#ffffff). Clean silhouette for vectorization.
```

### F. Brisa Villarrenal (Proporção Humanoide)
```text
Generate an authentic Graphic Novel Noir character illustration of Brisa as a BIPEDAL ANTHROPOMORPHIC CAPYBARA WITH PROPORTIONATE HUMANOID BODY (SLENDER / NATURAL HUMAN PROPORTIONS, NOT excessively fat, NOT a giant round ball).

CHARACTER SPECIFICATIONS:
1. ANTHROPOMORPHIC HUMANOID BODY (SLENDER/NATURAL HUMAN PROPORTIONS):
   - Stature: 1.40m tall bipedal young capybara character.
   - Body build: Natural humanoid female silhouette with balanced, proportionate limbs and waist (approx 1:3 width-to-height ratio, similar to a petite human girl). She must NOT be an oversized round ball or heavily obese.
   - Standing gracefully upright on two feet, relaxed friendly posture facing 3/4 stage-left.
2. CAPYBARA HEAD & CHARM:
   - Lovable, cute capybara head with characteristic gentle blunt muzzle, friendly expressive dark eyes, and small rounded furry ears with soft tufts.
   - Sweet, tranquil, lovable expression.
3. WARDROBE:
   - Cozy college blouson / sweater with the clear bold block lettering "Villarrenal" across the chest in crisp negative white on a dark sweater.
   - Cute knee-length pleated skirt beneath the sweater.
   - Simple flat shoes or boots on her feet.

STYLE:
- Graphic novel ink in 100% binary black and white (#000000 and #ffffff). Zero grays, zero color.
- Bold chiaroscuro black shadow masses and clean negative white cuts.
- Full-body standing upright on a pure flat solid white background (#ffffff). Clean silhouette for vectorization.
```

### G. HU Fachada Real da UFSC
```text
Generate an authentic architectural Graphic Novel Noir backdrop of the REAL University Hospital of UFSC (Hospital Universitário Polydoro Ernani de São Thiago in Florianópolis) in the high-contrast chiaroscuro style of Frank Miller (Sin City).

REFERENCE PHOTOS:
Strictly match the real architectural structure from /home/lumen/ref/ref/backdrops/hu/:
1. Prominent cylindrical concrete water tower on the FAR LEFT of the composition, with the round UFSC hospital emblem at the top.
2. The complex of 3 stepped horizontal hospital pavilions in perspective, featuring rhythmic continuous ribbon windows, concrete spandrels, and horizontal sunshades (brises-soleils).
3. The real vertical monumental entrance totem / signpost on the front lawn: "HOSPITAL UNIVERSITÁRIO - UNIVERSIDADE FEDERAL DE SANTA CATARINA - EBSERH" in crisp block lettering.
4. Characteristic campus twin-arm angled modernist streetlights.
5. The foreground sidewalk along Rua Professora Maria Flora Pausewang, with chain-link/wire perimeter fence and subtropical greenery.
6. NO generic movie hospital, NO red cross. Replicate the REAL UFSC brutalist campus architecture.

STYLE & COMPOSITION:
- 100% binary black and white (#000000 and #ffffff). Zero grays, zero halftones, zero color.
- Panoramic 16:9 landscape aspect ratio (approx 800 x 447 proportion).
- The lower 15-20% is clean street/sidewalk ground line, ideal for staging characters.
```

---

## 5. Como Processar Novas Expressões

Para gerar e integrar as 8 expressões de qualquer personagem:
1. Obtenha a ilustração rasterizada (`.jpg` ou `.png`) mantendo o fundo branco puro.
2. Execute o script de binarização e vetorização:
   ```bash
   python3 scripts/process_noir_assets.py \
     --input caminho/para/nova_expressao.jpg \
     --prefix {personagem}_{expressao}_noir \
     --height {altura_em_pt} \
     --output-dir assets/characters/{personagem}/
   ```
3. Para recompor os lineups e as cenas:
   ```bash
   python3 scripts/compose_noir_scenes.py
   ```
