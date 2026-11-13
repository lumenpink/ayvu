# Especificação Técnica — Trio Antropomórfico & HU Exclusivo (#34)

- **Status:** Implementado / Homologado
- **Alinhamento:** GOST 1.4.0 / Ayvu Core v2.0 / Padrão Chiaroscuro Geométrico
- **Público:** Natasha

---

## 1. Contexto e Batismo Canônico do Trio

Durante a transição para Graphic Novel Noir, o elenco de mascotes antropomórficos universitários da UFSC foi batizado com uma temática integrada de natureza costeira e cultura sativa floripana:

1. **Maresia (`maresia`)**:
   - Espécie: Tubarão bípede antropomórfico.
   - Porte: Musculoso, atlético e imponente (1,85 m • 423 pt).
   - Identidade: Mascote da **AAAMED-UFSC** (Associação Atlética Acadêmica da Medicina da UFSC).
2. **Neblina (`neblina`)**:
   - Espécie: Jacaré-de-papo-amarelo (*Caiman latirostris*) bípede.
   - Porte: *Twink* (esguio, jovem e delicado, 1,35 m • 310 pt).
   - Identidade: Camiseta com a inscrição **CALIMED** (Centro Acadêmico da Medicina da UFSC) e cauda apoiada no solo.
3. **Brisa (`brisa`)**:
   - Espécie: Capivara bípede antropomórfica.
   - Porte: Silhueta humanoide proporcional e graciosa (~1:3 de largura/altura, 1,40 m • 320 pt).
   - Identidade: Blusão universitário da turma médica com a inscrição **Villarrenal** e saia plissada.

O cenário oficial exclusivo nesta fase é a fachada real do **Hospital Universitário da UFSC (`hu_fachada.svg`)**.

---

## 2. Preservação Integral no Histórico (Para a Natasha)

A redução do elenco na branch `main` é **temporária**, com o objetivo de manter a esteira enxuta enquanto os novos modelos anatômicos dos humanos não são finalizados.

Todos os assets, códigos, cenários e testes anteriores foram preservados intactos na branch permanente:
```bash
git checkout archive/human-roster-and-legacy-scenarios
```
Nessa branch de arquivo encontram-se:
- Os 6 humanos (`arti`, `billi`, `aly`, `lu`, `raio`, `sombra`) em todas as suas variações históricas (raster 1-bit Woodring, vetores orgânicos, procedurais e as matrizes Noir de alta resolução);
- Todos os 18 cenários do campus universitário da UFSC;
- A suíte integral de testes com todos os casos passando.

Para restaurar qualquer asset ou teste para a `main` no futuro, basta utilizar `git cherry-pick` ou `git checkout archive/human-roster-and-legacy-scenarios -- <caminho>`.

---

## 3. Estrutura Canônica no Repositório

```text
assets/
├── backdrops/
│   └── hu_fachada.svg
└── characters/
    ├── brisa/
    │   ├── manifest.json
    │   └── {neutral,happy,sad,thinking,shouting,angry,scared,laughing}.svg
    ├── maresia/
    │   ├── manifest.json
    │   └── {neutral,happy,sad,thinking,shouting,angry,scared,laughing}.svg
    └── neblina/
        ├── manifest.json
        └── {neutral,happy,sad,thinking,shouting,angry,scared,laughing}.svg
```

---

## 4. Testes e Quality Gate

Os testes específicos dos personagens humanos arquivados e dos cenários secundários foram anotados com `#[ignore = "Temporariamente pausado até conclusão dos novos humanos (#34)"]`.

O Quality Gate da Fase 8 do GOST é validado com:
```bash
RUSTC_WRAPPER="" cargo fmt --check
RUSTC_WRAPPER="" cargo clippy --all-targets -- -D warnings
RUSTC_WRAPPER="" cargo test
```
Resultado: **40 passed, 0 failed, 29 ignored**.
