# ADR-004: Universos Fechados, Bases SVG Parametrizadas via CSS e Uso Dual (Tirinhas + Vídeo)

- **Status:** Aceito
- **Data:** 2026-12-06
- **Contexto:** O Ayvu operava em estética P&B chiaroescuro inspirada em *Hellboy* e permitia mistura livre de sprites. Para o universo `skz`, esse estilo pesa demais na atmosfera íntima e exige reaproveitamento entre tirinhas estáticas e vídeos do **Sarau**.
- **Decisão:**
  1. **Isolamento Estrito:** Arquivar `ufsc` e criar o universo fechado `universos/skz/`, bloqueando cruzamento de assets.
  2. **SVG + CSS Parametrizado:** Padronizar classes semânticas (`.pele`, `.cabelo`, `.roupa-primaria`, `.rubor`, `.sombra-suave`) com tema `suave_limpo`.
  3. **Achatamento Pré-Rasterização:** Resolver o CSS em SVG plano antes de entregar ao navegador ou ao rasterizador `resvg`/`usvg` do Sarau.
  4. **Compatibilidade Dual:** Compartilhar moldes espaciais e âncoras de balão entre tirinhas (Ayvu) e quadros `16:9` (Sarau).
- **Consequências:**
  - *Positivas:* Zero retrabalho artístico entre mídias; consistência visual absoluta por universo.
  - *Negativas / Trade-offs:* Exige rigor na nomenclatura de IDs/classes nos SVGs.
