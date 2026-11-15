use ayvu::camera::CameraPlan;
use ayvu::editorial::CaptionStyle;
use ayvu::model::BalloonType;
use ayvu::parser::parse_markdown_script;

#[test]
fn test_parse_markdown_frontmatter_and_panels() {
    let script = r#"---
titulo: A Chamada da Primeira Aula
autor: Lumen Pink
rodape: true
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
> Segunda-feira, 7h02, entrada principal do HU/UFSC...
Maresia (happy): Partiu treino da AAAMED aqui no HU, ou a galera já tá com medo?

## Quadro 2 [cenario: hu_fachada, plano: two_shot]
Maresia (shouting): Você viu o edital do internato?! Disseram que abriram 4 vagas!
Brisa (happy): Relaxa! A Villarrenal vai dominar a pediatria inteira com folga.

## Quadro 3 [cenario: hu_fachada, plano: solo_medium]
> [invertido] DIRETORIA DO CALIMED • DEFESA ESTUDANTIL
Neblina: Segundo o artigo 12 do estatuto do CALIMED...

## Quadro 4 [cenario: hu_fachada, plano: closeup]
Billi (scared): O PROFESSOR CHEGOU ANTES DO HORÁRIO?!

## Quadro 5 [cenario: hu_fachada, plano: two_shot]
Arti (neutral): Calma Billi... Ele nem achou a caneta ainda.
Brisa ~: Ainda bem que fingi que tava anotando os sinais vitais...
"#;

    let strip = parse_markdown_script(script).expect("Roteiro Markdown válido");

    // Validação do Frontmatter
    assert_eq!(strip.title.as_deref(), Some("A Chamada da Primeira Aula"));
    assert_eq!(strip.author.as_deref(), Some("Lumen Pink"));
    assert!(strip.show_footer);

    // Validação dos 5 Quadros
    assert_eq!(strip.panels.len(), 5);

    // Quadro 1
    let p1 = &strip.panels[0];
    assert_eq!(p1.backdrop.as_deref(), Some("hu_fachada"));
    assert_eq!(p1.camera_plan, CameraPlan::Establishing);
    assert_eq!(p1.captions.len(), 1);
    assert_eq!(p1.captions[0].style, CaptionStyle::Standard);
    assert!(p1.captions[0].text.contains("Segunda-feira"));
    assert_eq!(p1.dialogues.len(), 1);
    assert_eq!(p1.dialogues[0].speaker, "Maresia");
    assert_eq!(p1.dialogues[0].balloon_type, BalloonType::Speech);

    // Quadro 2
    let p2 = &strip.panels[1];
    assert_eq!(p2.camera_plan, CameraPlan::TwoShot);
    assert_eq!(p2.dialogues.len(), 2);
    assert_eq!(p2.dialogues[0].balloon_type, BalloonType::Shout);
    assert_eq!(p2.dialogues[1].speaker, "Brisa");

    // Quadro 3: Caption invertido
    let p3 = &strip.panels[2];
    assert_eq!(p3.camera_plan, CameraPlan::SoloMedium);
    assert_eq!(p3.captions.len(), 1);
    assert_eq!(p3.captions[0].style, CaptionStyle::Inverted);
    assert!(p3.captions[0].text.contains("CALIMED"));

    // Quadro 4: Closeup
    let p4 = &strip.panels[3];
    assert_eq!(p4.camera_plan, CameraPlan::Closeup);
    assert_eq!(p4.dialogues[0].speaker, "Billi");

    // Quadro 5: Pensamento com operador ~:
    let p5 = &strip.panels[4];
    assert_eq!(p5.dialogues.len(), 2);
    assert_eq!(p5.dialogues[1].speaker, "Brisa");
    assert_eq!(p5.dialogues[1].balloon_type, BalloonType::Thought);
}

#[test]
fn test_render_markdown_strip_to_svg_end_to_end() {
    let script = r#"---
titulo: A Chamada da Primeira Aula
autor: Lumen Pink
rodape: true
---

## Quadro 1 [cenario: hu_fachada, plano: establishing]
> Segunda-feira, 7h02, entrada principal do HU/UFSC...
Maresia (happy): Partiu treino da AAAMED aqui no HU!

## Quadro 2 [cenario: hu_fachada, plano: two_shot]
Maresia (shouting): Você viu o edital do internato?!
Brisa (happy): Relaxa! A Villarrenal domina tudo.
"#;

    let strip = parse_markdown_script(script).expect("Parse deve ter sucesso");
    let svg = ayvu::renderer::render_markdown_strip_to_svg(&strip);

    assert!(svg.starts_with("<svg"));
    assert!(svg.ends_with("</svg>"));
    assert!(svg.contains("A Chamada da Primeira Aula"));
    assert!(svg.contains("Lumen Pink"));
    assert!(svg.contains("Feito com"));
    assert!(svg.contains("https://ayvu.2lp.in"));
    assert!(svg.contains("Partiu treino da AAAMED"));
    assert!(svg.contains("Você viu o edital"));
}
