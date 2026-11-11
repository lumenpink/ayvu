# Especificação Técnica — Limpeza e Autonomia do Inspetor de Personagens (#31)

- **ID do Ticket:** #31
- **Status:** Em Implementação
- **Autora:** Lumen Pink
- **Alinhamento:** GOST 1.4.0 / Ayvu Core v2.0 / Identidade Visual Autônoma

## 1. Contexto & Motivação
Historicamente, o projeto Ayvu utilizou elementos de compatibilidade e testes do Microsoft Comic Chat (1996) e ilustrações atribuídas a Jim Woodring como trampolim conceitual inicial.
Com a consolidação do elenco nativo da UFSC e do ecossistema Ayvu (composto por Arti, Billi, Aly, Garoa, Brisa, Lu, Raio e Sombra), a interface do Inspetor de Personagens (`site/character.html`) manteve resquícios anacrônicos:
1. `<meta name="description">` mencionando "engine de tirinhas Ayvu (Microsoft Comic Chat)".
2. Rodapé da página exibindo "Traço Jim Woodring (Microsoft Comic Chat 1996)".
3. Função de carregamento do seletor dropdown (`charSelect`) injetando `(Jim Woodring)` como descrição de fallback e rotulando o Arti como "Novo Personagem", em vez de tratar todo o elenco sob a mesma arquitetura canônica e autônoma do Ayvu.

## 2. Árvore de Decisões para a Natasha
- **Por que purgar referências ao Comic Chat e Jim Woodring da interface do inspetor?**
  - O Ayvu não é um clone nem depende do Comic Chat da Microsoft. Trata-se de uma engine declarativa de tirinhas autônoma com seus próprios personagens e ambientações originais.
  - Manter rótulos de terceiros no inspetor cria confusão sobre licenciamento, autoria e escopo dos assets do Ayvu.
  - O elenco do Ayvu é autoral, desenhado para a comunidade da UFSC e com metadados próprios documentados em cada `manifest.json`.
- **Alternativas descartadas:**
  - *Manter menção como 'homenagem histórica':* Descartada porque poluía o seletor de opções com fallbacks genéricos de terceiros, gerando inconsistência visual e técnica quando os manifests já possuem autor e descrição próprios.

## 3. Modificações Estruturais no `site/character.html`
1. **Meta Description**:
   - De: `Inspetor visual de personagens, expressões e régua fixa de escala para a engine de tirinhas Ayvu (Microsoft Comic Chat).`
   - Para: `Inspetor visual de personagens, expressões e régua fixa de escala para a engine autônoma de tirinhas Ayvu.`
2. **Rodapé (`<footer>`)**:
   - De: `Ayvu Comic Strip Engine & Character Inspector • Traço Jim Woodring (Microsoft Comic Chat 1996) • Criado por <a href="https://lumen.pink">Lumen Pink</a>.`
   - Para: `Ayvu Engine & Inspetor de Personagens • Elenco Nativo • Desenvolvido por <a href="https://lumen.pink">Lumen Pink</a>.`
3. **Seletor de Personagens (`charSelect`)**:
   - Remover a regra especial que rotulava o Arti como `Novo Personagem` e o fallback `Jim Woodring`.
   - Utilizar o formato uniforme baseado nos metadados nativos (`c.name — c.height px (${c.description || 'Elenco Nativo'})`).

## 4. Critérios de Aceitação (Quality Gate)
- O arquivo `site/character.html` não deve conter nenhuma ocorrência de `Comic Chat` ou `Jim Woodring`.
- O dropdown deve listar uniformemente os personagens nativos sem rótulos anacrônicos.
- Testes automatizados em `tests/web_test.rs` devem validar que o conteúdo servido e em disco está livre de menções legadas ao Comic Chat e Jim Woodring.
