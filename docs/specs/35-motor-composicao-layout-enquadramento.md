# Especificação Arquitetural — Motor de Composição do Ayvu

> **Ticket:** #35, #36, #37, #38, #39, #40  
> **Status:** Em implementação (Fase 3 - Spec)  
> **Objetivo:** Documentar as decisões de layout, enquadramento, tipografia vetorial, manifestos de ativos e sintaxe de roteiro em Markdown para o núcleo determinístico em Rust/WebAssembly (WASM) do gerador de tirinhas Ayvu (estética 1-bit chiaroscuro puro `#000000` / `#FFFFFF`).

---

## 1. Gestão de Cenários (*Backdrops*) e Enquadramentos

Para manter o contraste 1-bit legível sem poluição visual atrás das cabeças e sem multiplicar arquivos vetoriais, cada cenário funciona como um par desacoplado:
1. **Ativo Vetorial Bruto (`cenario.svg`):** Gerado via pipeline raster $\rightarrow$ `potrace`, livre de metadados embutidos para que possa ser reprocessado a qualquer momento sem risco de sobrescrita.
2. **Manifesto Declarativo (`cenario.json`):** Guarda as câmeras virtuais (`viewBox` pré-aprovados) e as âncoras de posicionamento e slots horizontais.

### Os 4 Planos Canônicos (`camera`)

Em vez de aplicar zoom cego no centro da imagem, cada cenário declara recortes pré-definidos curados manualmente que garantem áreas de respiro (céu, paredes limpas ou blocos de sombra sólida) no terço superior do quadro:

| Nível | Identificador | Escala Aprox. | Regra de Uso e Enquadramento |
| :--- | :--- | :--- | :--- |
| **1. Plano Geral** | `establishing` | `1.0x` | Abertura de cena, entrada de elenco ou grupos (`3+` personagens). Exibe o cenário completo e personagens de corpo inteiro apoiados na linha do chão. |
| **2. Plano Duplo (Padrão)** | `two_shot` | `1.25x` – `1.35x` | **Padrão da tira** para bate-bola entre 2 personagens. Corte na altura da coxa/joelho (plano americano), deslocado lateralmente para enquadrar dois pontos limpos lado a lado. |
| **3. Plano Médio Individual** | `solo_medium` | `1.5x` – `1.65x` | Monólogos, desabafos ou entrada enfática de 1 único falante. Corte na cintura, buscando moldura arquitetônica limpa atrás do tronco e folga superior para balão largo. |
| **4. Close-up de Impacto** | `closeup` | `2.2x`+ | Reações extremas (gritos, choque, ironia seca). Corte nos ombros/busto, apontando **obrigatoriamente** para uma zona de baixo contraste do fundo (céu branco ou bloco preto sólido). |

### Árvore de Decisão — Ativos e Câmeras
* **Escolha:** Separar o `.svg` bruto de um manifesto externo `.json` contendo os 4 recortes pré-aprovados e slots de ancoragem (`left`, `center`, `right`).
* **Alternativas descartadas:**
  - *Zoom matemático centralizado automático:* Coloca cabeças sobre grades/folhagens poluídas, destruindo a leitura da silhueta 1-bit.
  - *Metadados `<view>` dentro do `.svg`:* Apagados sempre que o `potrace` sobrescreve o arquivo bruto.
  - *Formato TOML para o manifesto:* Descartado para evitar inflar o runtime WASM com múltiplos parsers; padronizado exclusivamente em JSON alinhado aos manifests de personagens.
* **Motivo:** Preserva a leitura das silhuetas 1-bit e garante regeneração segura dos vetores sem perda de configuração.

---

## 2. Posicionamento e Continuidade Espacial do Elenco

### Ancoragem Proporcional (Preservação de Estatura)
* Os sprites dos personagens **nunca** são alinhados pelo topo da cabeça.
* **Plano Geral (`establishing`):** Ancoragem pela **linha do chão** (base dos pés/sombra).
* **Planos Aproximados (`two_shot`, `solo_medium`, `closeup`):** Ancoragem pela **linha da cintura/quadril** (ou linha de base dos ombros no close-up), preservando a escala relativa real entre personagens de alturas diferentes (ex.: Maresia 1,85 m vs. Brisa 1,40 m e Neblina 1,35 m).

### Trava de Continuidade de Cena (*Scene Continuity Lock*)
* **Posição Fixa:** Enquanto os mesmos personagens permanecerem no mesmo cenário em quadros consecutivos, seus slots horizontais permanecem **travados** (ex.: Personagem A sempre à esquerda, Personagem B sempre à direita), respeitando a regra dos 180° e evitando que o elenco "pule" de lado entre quadros.
* **Quebra de Trava:** Os slots só são recalculados quando ocorre mudança explícita de cenário ou troca de elenco.

---

## 3. Geometria, Estilo e Empilhamento de Balões

### Formato Visual (*Organic Squircle* — Estilo Microsoft Comic Chat 96)
* **Contorno:** Retângulo de bordas levemente abauladas para fora (`3px` a `5px` de curvatura Bézier suave) com cantos suavizados (`4px`–`6px`), traçado em `<path>` SVG único com preenchimento `#FFFFFF` e contorno `#000000` (`stroke-width: 2.5px` a `3.5px`).
* **Eficiência de Área:** Ao contrário de balões ovais (que desperdiçam ~25% da área nos cantos), o retângulo abaulado aproveita quase 100% da largura útil em todas as linhas de texto.
* **Rabicho Unificado (*Continuous Wedge Tail*):** A cunha curva assimétrica é integrada diretamente à borda inferior do `<path>` do balão, em um único comando contínuo de caminho vetorial.
* **Invariante Geométrica do Rabicho:** O rabicho **DEVE SEMPRE** apontar para fora do balão em direção à âncora de boca do personagem (`tip_y > y + h`). É estritamente proibido que a cunha aponte para cima, crie dobras para dentro do corpo do balão ou sobreponha o texto interno.

### Variações Semânticas por Tom (Classificador Léxico WASM)
* **Fala Padrão (`neutra`, `feliz`, `ironica`, `triste`):** Contorno contínuo abaulado com rabicho curvo em cunha.
* **Grito / Pânico (`brava`, `assustada`, `CAPS LOCK`, `?!`):** Contorno serrilhado pontiagudo (*jagged squircle*) e traço reforçado (`stroke-width: 3.5px`).
* **Pensamento / Sussurro (`~:`):** Nuvem compacta de arcos suaves com cauda em 3 bolinhas decrescentes.

### Regras de Empilhamento (*Stepped Docking*) e Densidade
1. **Ancoragem no Topo:** O primeiro balão (ou etiqueta de narração) nasce colado na borda interna superior do quadro (`y = 0`), eliminando "céu morto".
2. **Proximidade e Clareza de Interlocução:** Em planos gerais ou de grupo (`establishing` / 3+ atores), o balão deve ser posicionado na mesma coluna ou adjacente ao falante, com rabicho direto apontando para a sua boca, garantindo identificação imediata de quem fala.
3. **Acoplamento em Degrau:** O segundo balão encosta diretamente na base do anterior (com leve sobreposição de borda de `2px`), deslocado horizontalmente em direção ao eixo `X` do segundo falante.
4. **Espelhamento por Falante Inicial:**
   * Se o falante da **esquerda** fala primeiro, a pilha nasce no **topo-esquerda** e desce em degrau para a direita.
   * Se o falante da **direita** fala primeiro, a pilha nasce no **topo-direita** e desce em degrau para a esquerda.
5. **Tetos de Densidade:**
   * Máximo de 1 balão por personagem por quadro (até 2 em bate-bola rápido `A -> B -> A`).
   * Máximo de 3 balões por quadro (ideal: 2). Falas excedentes são quebradas automaticamente em um novo quadro.

---

## 4. Tipografia Manual Aberta em WASM (Patrick Hand)

* **Fonte Canônica:** *Patrick Hand* (Google Fonts, Open Font License).
* **Embutimento:** WOFF2 gerado via `fonttools`, subsetted para caracteres ocidentais e embutido em Base64 diretamente no `<defs><style>` do SVG (`@font-face`).
* **Determinismo de Layout:** Tabela estática de avanço horizontal de glifos (`glyph advance widths`) compilada no Rust/WASM, garantindo que o cálculo de quebra de linhas do motor corresponda com precisão de 1:1 à renderização vetorial no navegador, proibindo hifenização ou quebra no meio de palavras.

---

## 5. Etiqueta de Narração/Ação e Moldura Editorial

### Etiqueta de Narração ou Ação (*Caption Box*)
* **Geometria:** Retângulo estrito de cantos retos (`90°`), sem rabicho.
* **Estilos:** Fundo branco `#FFFFFF` com borda preta dupla (padrão) ou fundo preto sólido `#000000` com texto branco `#FFFFFF` (modificador `[invertido]`).
* **Posição:** Ocupa o topo absoluto da pilha (`y = 0` interno do quadro).

### Moldura da Prancha
* **Cabeçalho Superior (Opcional):**
  * Título da história em caixa alta/negrito.
  * Autoria alinhada à direita contendo exclusivamente o nome (ex.: "Lumen Pink"), sem rótulos artificiais ou prefixos.
* **Rodapé Inferior:**
  * Assinatura padronizada alinhada à direita:
    `Feito com [svg_coracao_1bit] e [svg_novelo_1bit] no Ayvu - https://ayvu.2lp.in`
  * Os ícones de **coração** e **novelo de lã** são embutidos como `<path>` vetoriais 1-bit chiaroscuro puros.
  * O glifo do novelo de lã deve ter formato inconfundível de esfera de tricô/lã com laçadas curvas e ponta de linha solta saindo, sem qualquer aparência de ideograma ou kanji.

---

## 6. Especificação do Roteiro em Markdown (`.md`)

```markdown
---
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
Maresia: Então partiu comemorar logo com pastel na Trindade!

## Quadro 3 [cenario: hu_fachada, plano: solo_medium]
> [invertido] DIRETORIA DO CALIMED • DEFESA ESTUDANTIL
Neblina: Segundo o artigo 12 do estatuto do CALIMED, nenhuma rodada de preceptoria pode iniciar sem café coado fresco e pão de queijo quentinho para os estudantes da emergência!

## Quadro 4 [cenario: hu_fachada, plano: closeup]
Billi (scared): O PROFESSOR CHEGOU ANTES DO HORÁRIO E JÁ TÁ COM A LISTA DE CHAMADA NA MÃO?!

## Quadro 5 [cenario: hu_fachada, plano: two_shot]
Arti (neutral): Calma Billi... Ele nem achou a caneta ainda.
Brisa ~: Ainda bem que fingi que tava anotando os sinais vitais... Nem estudei pro quiz!
```
