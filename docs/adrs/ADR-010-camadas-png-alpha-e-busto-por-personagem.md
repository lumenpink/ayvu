# ADR-010: Suporte a Camadas PNG (Alpha) e Busto Próprio por Personagem

- **Status:** Aceito
- **Data:** 2026-12-07
- **Contexto:** Na PoC do universo `skz`, a vetorização automática de retratos *cel-shaded* com `vtracer` gerou SVGs pesados (300–600 KB) com perda de nitidez e sem separação semântica de camadas. Além disso, compartilhar uma única `cabeca_base` entre todos os integrantes anula a semelhança facial individual.
- **Decisão:**
  1. **Camadas PNG com Canal Alpha:** O `paper_doll.rs` e o `POST /compose` (`server.rs`) passam a aceitar arquivos `.png` (gerados via ComfyUI + IP-Adapter + `rembg`) em qualquer camada, embutindo-os como `<image href="data:image/png;base64,..." width="1000" height="1400"/>` dentro do `<g id="camada-...">` correspondente, mantendo compatibilidade nativa com `resvg`/`usvg` no Sarau.
  2. **Busto Próprio Opcional:** `[personagens.<id>]` no `manifesto.toml` aceita `busto_path` opcional (`.svg` ou `.png`), sobrescrevendo `cabeca_base_svg`/`corpo_padrao_svg` comuns quando a fidelidade facial individual for prioritária.
- **Alternativas Descartadas:**
  - *Forçar `vtracer` em retratos detalhados:* Descartado pela perda de qualidade e peso excessivo dos SVGs.
- **Consequências:**
  - *Positivas:* Permite arte fiel às referências sem perda de nitidez e sem alterar o contrato `POST /compose` nem o rasterizador do Sarau.
  - *Negativas / Trade-offs:* Camadas PNG embutidas não recebem recoloração CSS de `.pele` / `.cabelo`, dependendo apenas do `clima-overlay` global da cena.
