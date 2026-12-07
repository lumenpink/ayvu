# ADR-005: Composição Modular de Personagens em Camadas SVG (Paper-doll Vetorial)

- **Status:** Aceito
- **Data:** 2026-12-06
- **Contexto:** Desenhar sprites monolíticos para 8 integrantes × 10 expressões × 7 planos gera explosão combinatória insustentável.
- **Decisão:** Adotar encaixe modular de camadas SVG pré-alinhadas (`corpo`, `cabelo`, `expressao`, `roupa`, `acessorios`) sobre âncoras fixas, proibindo cinemática inversa ou articulação livre de membros para conter o escopo.
- **Consequências:**
  - *Positivas:* Reduz centenas de desenhos a um pequeno catálogo reutilizável.
  - *Negativas / Trade-offs:* Exige respeito estrito ao sistema de coordenadas base.
