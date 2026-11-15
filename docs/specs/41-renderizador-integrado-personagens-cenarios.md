# Especificação Técnica — Ticket #41: Renderizador Integrado de Personagens e Cenários no Ayvu Render

> **Objetivo:** Acoplar o carregamento determinístico dos sprites vetoriais dos personagens (silhuetas opacas e hachuras em nanquim) e os recortes de câmera dos cenários declarativos diretamente no motor nativo em Rust/WASM (`src/renderer/svg.rs`), eliminando dependência de scripts auxiliares em Python e garantindo zones verticais/horizontais 100% disjuntas (zero colisão entre balões e elenco).

---

## 1. Mapeamento de Ativos e Carregamento

### Personagens Suportados
O motor reconhece os nomes canônicos e aliases dos personagens, mapeando para seus vetores embutidos:
* **Maresia** (`"maresia"`, `"tubarao"`, `"shark"`): `tubarao_aaamed_noir.svg` (310 x 423 pt)
* **Arti** (`"arti"`): `arti_sarouel_noir.svg` (214 x 396 pt)
* **Billi** (`"billi"`): `billi_detailed_ink_noir.svg` (246 x 387 pt)
* **Brisa** (`"brisa"`, `"capivara"`): `brisa_villarrenal_noir.svg` (162 x 320 pt)
* **Neblina** (`"neblina"`, `"garoa"`, `"jacare"`): `garoa_twink_calimed.svg` (183 x 310 pt)
* **Aly** (`"aly"`): `aly_detailed_v2_noir.svg` (238 x 343 pt)

### Cenário HU da UFSC
* Manifesto: `assets/backdrops/hu_fachada.json`
* Vetor 1-bit: `site/preview/hu_fachada_chiaroscuro_noir.svg`

---

## 2. Invariante Estrita de Não-Colisão (Disjunção Espacial)

1. **Terço Superior = Zona Exclusiva de Texto/Balões:**
   * Nenhum topo de cabeça (*crown anchor*) pode penetrar a zona ocupada pela base da pilha de balões.
   * Em planos gerais (`establishing`), a escala é mantida em ~`0.43` na linha de chão (`y = 290`), mantendo a cabeça mais alta abaixo de `y = 108` e os balões confinados em `y <= 60`.
   * Em planos aproximados (`two_shot`, `solo_medium`, `closeup`), o enquadramento posiciona a cabeça dos personagens abaixo de `y = 150` ou em colunas laterais estritamente desimpedidas.

2. **Largura Justa dos Balões (Fim do Espaço Morto à Direita):**
   * A largura do balão é calculada pelo avanço horizontal real do texto (`Patrick Hand`) + exatamente `14px` de respiro em cada lateral (`total_padding = 28px`).

---

## 3. Autonomia do Binário `ayvu`

O comando `ayvu render roteiro.md -o prancha.svg` executa ponta a ponta:
1. Parseia o frontmatter e as seções de quadro em Markdown (`src/parser.rs`).
2. Aplica as câmeras virtuais e recorta os cenários (`src/camera.rs`).
3. Aloca os personagens nos slots horizontais travados (`src/layout.rs`).
4. Empilha os balões em *stepped docking* com geometria *squircle* contínua (`src/balloon.rs`).
5. Renderiza o cabeçalho editorial e o rodapé com coração e novelo 1-bit (`src/editorial.rs`).
6. Emite o SVG autônomo com fonte WOFF2 base64 embutida.
