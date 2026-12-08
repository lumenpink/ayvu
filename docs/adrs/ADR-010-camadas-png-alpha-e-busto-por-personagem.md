# ADR-010: Sprites P&B por Pose/Expressão (Nano Banana + `rembg`/`potrace`) em vez de Paper-Doll 7 Camadas

- **Status:** Aceito (Atualizado em 2026-12-08)
- **Data:** 2026-12-07
- **Contexto:** O projeto inicial previa um *paper-doll* modular em 7 camadas SVG (`ADR-005`, `ADR-007`) gerado via ComfyUI (`animagine-xl-3.1`) + `vtracer` ou traço paramétrico. Nos testes empíricos da PoC `skz`:
  1. **Paper-doll paramétrico em código** ficou visualmente simples demais.
  2. **`vtracer` em retratos coloridos** gerou SVGs pesados (300–600 KB) com aspecto derretido e sem separação semântica de camadas.
  3. **ComfyUI (`animagine-xl-3.1` + `IP-Adapter`)** não manteve consistência entre expressões (mudava cor de olhos e estilo entre personagens) nem gerou traço P&B puro sem tons de cinza, além de não variar braços/poses de forma previsível como nos sprites do universo `ufsc`.
- **Decisão:**
  1. **Abandonar o paper-doll 7 camadas para os personagens do `skz`:** Adotar **sprites completos por `(personagem, expressao/pose)`** em traço nanquim P&B (mesmo fluxo validado no universo `ufsc`, onde as poses também variam braços), mantendo `manifesto.toml` e `POST /compose` compatíveis (e suporte opcional a `.png` base64 via `busto_path`).
  2. **Divisão de Ferramentas de Arte:**
     - **Personagens:** Gerados via **Nano Banana** (edição guiada consistente de corpo inteiro P&B + variações de expressão/braços), sem necessidade de pintar `#FF0000` manualmente.
     - **Pós-processamento local (`scripts/png_to_svg_skz.py`):** Recorte automático de transparência via `rembg` (`bria-rmbg-2.0`) + vetorização `potrace` em duas camadas (`#silhueta-opaca` + `#traco-nanquim`).
     - **Cenários (`camarim`, etc.):** Gerados no **ComfyUI** (RTX 3060 Ti na LAN).
- **Consequências:**
  - *Positivas:* Elimina edição manual pesada no Inkscape/GIMP, garante consistência de estilo e variações reais de braços/poses, e economiza tokens do Nano Banana ao deixá-lo restrito aos personagens.
  - *Negativas / Trade-offs:* Menor reuso modular de roupas individuais (cada pose/expressão é um sprite fechado); depende de cota do Nano Banana para novos personagens/poses (ou migração futura para Flux.1 Kontext local).
