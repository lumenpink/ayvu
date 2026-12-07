# ADR-008: Manifesto Declarativo de Universo (`manifesto.toml`) e Moldes de Enquadramento Íntimo

- **Status:** Aceito
- **Data:** 2026-12-06
- **Contexto:** Padronização de configuração por universo e regras geométricas para os 4 planos íntimos (`olho_no_olho`, `abraco`, `beijo`, `colo`).
- **Decisão:**
  1. **`universos/<id>/manifesto.toml`:** Centraliza tema CSS, climas, `ships` (`Nome1_Nome2`), personagens e cenários com validação pré-renderização.
  2. **Regras dos 4 Planos Íntimos:** `olho_no_olho` (close alinhado por `data-anchor-olhos`), `abraco` (troncos acoplados pelas âncoras de ombro), `beijo` (foco labial com vinheta suave e supressão de balões no centro) e `colo` (empilhamento vertical base + sobreposto).
  3. **Fallback Determinístico:** Ausência de expressão/pose faz fallback explícito para `neutro` / `falantes_apenas` com aviso em log.
- **Consequências:**
  - *Positivas:* Comportamento previsível entre Ayvu e Sarau.
  - *Negativas / Trade-offs:* Exige manter `manifesto.toml` sincronizado com os assets em disco.
