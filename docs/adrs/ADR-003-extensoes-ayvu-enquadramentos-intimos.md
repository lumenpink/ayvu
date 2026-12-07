# ADR-003: Extensão de Expressões e Enquadramentos Íntimos no Núcleo do Ayvu

- **Status:** Aceito
- **Data:** 2026-12-06
- **Contexto:** O modelo clássico do Comic Chat (8 expressões e 3 enquadramentos: `cena_toda`, `falantes_apenas`, `solo`) atende diálogos gerais, mas é insuficiente para narrativas românticas e fanfics com *ships* (ex.: *Chamin*, *Hyunlix*), onde a proximidade física e a nuance emocional carregam a cena.
- **Decisão:** Estender o contrato de cena entre o **Sarau** e o **Ayvu** com:
  - **2 novas expressões faciais:** `envergonhado` e `apaixonado` (totalizando 10 estados emocionais).
  - **4 templates de enquadramento íntimo:** `olho_no_olho`, `abraco`, `beijo` e `colo` (totalizando 7 planos espaciais).
  - **Regra de Escopo (Rigging Predefinido):** Os 4 planos íntimos serão implementados como moldes espaciais fixos de composição de camadas (âncoras de posição, recorte e iluminação), evitando geração procedural livre de anatomia complexa.
  - **Uso Funcional de `ships:`:** A declaração de `ships` no cabeçalho do roteiro atuará exclusivamente como heurística automática para priorizar enquadramentos em dupla (`falantes_apenas` / `olho_no_olho`) e iluminação quente quando os integrantes do par falarem em sequência sem plano explícito.
- **Consequências:**
  - *Positivas:* Diferencial estético imediato frente a vídeos estáticos tradicionais; evita explosão combinatória de poses no Ayvu ao restringir cenas íntimas a 4 templates geométricos bem definidos.
  - *Negativas / Trade-offs:* Exige criação/calibração inicial das âncoras visuais para os 4 moldes íntimos nos assets de personagens do Ayvu.
