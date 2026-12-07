# ADR-007: Especificação do Molde Base SVG, Hierarquia de Camadas e Âncoras Semânticas (`skz`)

- **Status:** Aceito
- **Data:** 2026-12-06
- **Contexto:** Necessidade de contrato geométrico único para alinhar peças modulares, moldes íntimos e balões de fala.
- **Decisão:**
  1. **Canvas Canônico:** `viewBox="0 0 1000 1400"` com pivô anatômico dos olhos (`data-anchor-olhos`) cravado em `(500, 460)`.
  2. **Ordem de Empilhamento (Z-Index):** (1) `#camada-cabelo-tras`, (2) `#camada-corpo-base`, (3) `#camada-roupa`, (4) `#camada-cabeca-base`, (5) `#camada-expressao`, (6) `#camada-cabelo-frente`, (7) `#camada-acessorios`.
  3. **Âncoras Obrigatórias:** `data-anchor-olhos="500,460"`, `data-anchor-boca="500,565"`, `data-anchor-ombro-esq="330,740"`, `data-anchor-ombro-dir="670,740"`, `data-safe-zone="260,180,740,980"`.
  4. **Trava MVP:** Validar primeiro com `cabeca_base.svg`, `corpo_padrao.svg`, cabelos de `hyunjin` e `felix` e 3 expressões (`neutro`, `envergonhado`, `apaixonado`).
- **Consequências:**
  - *Positivas:* Elimina desalinhamento entre módulos e impede balões sobre rostos.
  - *Negativas / Trade-offs:* Exige validação geométrica antes de incorporar novos SVGs.
