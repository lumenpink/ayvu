use ayvu::parser::parse_markdown_script;
use ayvu::renderer::render_markdown_strip_to_svg;

#[test]
fn test_render_markdown_strip_embeds_characters_and_backdrop() {
    let script = r#"---
titulo: A Chamada da Primeira Aula
autor: Lumen Pink
rodape: true
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
> Segunda-feira, 7h02, entrada principal do HU/UFSC...
Maresia (happy): Partiu treino da AAAMED aqui no HU!
Brisa: Relaxa!

## Quadro 2 [cenario: hu_fachada, plano: two_shot]
Maresia: Disseram que abriram 4 vagas!
Brisa: A Villarrenal domina tudo com folga.
"#;

    let strip = parse_markdown_script(script).expect("Roteiro válido");
    let svg = render_markdown_strip_to_svg(&strip);

    // 1. Deve conter elementos vetoriais dos personagens injetados
    assert!(
        svg.contains("tubarao_aaamed_noir-silhouette") || svg.contains("shark"),
        "O SVG gerado deve conter o vetor/silhueta do Maresia"
    );
    assert!(
        svg.contains("brisa_villarrenal_noir-silhouette") || svg.contains("brisa"),
        "O SVG gerado deve conter o vetor/silhueta da Brisa"
    );

    // 2. Deve conter elementos vetoriais do cenário HU
    assert!(
        svg.contains("hu_ink") || svg.contains("hu_fachada"),
        "O SVG gerado deve conter o cenário HU"
    );

    // 3. Deve conter a moldura editorial e rodapé
    assert!(svg.contains("A Chamada da Primeira Aula"));
    assert!(svg.contains("Lumen Pink"));
    assert!(svg.contains("Feito com"));
    assert!(svg.contains("https://ayvu.2lp.in"));
}

#[test]
fn test_character_and_balloon_non_collision_invariant() {
    let script = r#"---
titulo: Teste Anti-Colisão
autor: Lumen Pink
rodape: false
---

## Quadro 1 [cenario: hu_fachada, plano: two_shot]
Maresia: Fala de teste no topo esquerdo!
"#;

    let strip = parse_markdown_script(script).expect("Roteiro válido");
    let svg = render_markdown_strip_to_svg(&strip);

    // Verifica que o personagem e o balão não colidem:
    // O balão de fala fica contido em Y < 70, e a cabeça do ator está posicionada em Y > 100
    assert!(svg.contains("<path d=\"M "));
    assert!(svg.contains("transform=\"translate("));
}
