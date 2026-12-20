# Balões Retangulares Orgânicos (Portado de `microsoft/comic-chat`, MIT — SIGGRAPH '96)

- **Ticket:** #40
- **Referência Técnica e Código-Fonte:** `microsoft/comic-chat` (`v1.0/client/panel.cpp` e `v1.0/client/balloon.cpp`, licença MIT), baseado em Kurlander, Skelly & Salesin (*"Comic Chat"*, SIGGRAPH '96).

## 1. Bordas dos Balões (Mapeadas para SVG)
No `v1.0/client/balloon.cpp` original, os 3 tipos base compartilham o mesmo contorno em degraus que abraça a largura de cada linha de texto (`GetFilters`/`PermuteFilters`) com lóbulos `AddWavies` (`11.5px`, `2.4px` para fora):
- **Fala (`Speech` / `CBWoodringNormal`):** contorno contínuo sólido (`stroke-width="1.8"`) em degraus com `AddWavies` + rabicho integrado em arco.
- **Sussurro (`Whisper` / `CBWoodringWhisper`):** mesma geometria em degraus com halo branco (`m_nimbusPen`, `stroke="#ffffff" stroke-width="4.2"`) sob o traço tracejado preto (`stroke-dasharray="4,3"`), garantindo contraste sobre fundos escuros.
- **Pensamento (`Thought` / `CBWoodringThink`):** mesma geometria em degraus (`v2.5-beta-1/balloon.cpp:1828`) + cadeia de `<ellipse>` achatadas (`rx` de `9.5px` até `2.6px`) distribuídas até a cabeça do falante.
- **Grito (`Shout`, extensão do Ayvu):** pontas assimétricas mais finas (`10` picos horizontais e `5` verticais, `3.5–8.5px`, `stroke-width="1.9"`, `font-weight="bold"`) integrando-se ao traço dos balões do Comic Chat.
- **Âncoras (`mouth_y_ratio = 0.04`):** apontam para o topo da cabeça (`m_bbox.Top`), de modo que após o *standoff* de `10px` do SIGGRAPH '96 a ponta do rabicho pare ~6px **acima** do cabelo/rosto sem invadir a face.

## 2. Âncoras de Sprites (`m_arrowX` em `src/embedded.rs`)
- Cada `CharacterAsset` declara a largura/altura exata do `viewBox` do SVG (`Aly` `115x343`, `Billi` `127x387`, `Arti` `205x396`, etc.) e razões explícitas `(mouth_x_ratio, mouth_y_ratio)` para que o rabicho aponte para o rosto real do sprite.
- Em `tail_crosses_any_balloon` (`src/layout.rs`), a colisão amostra os pontos reais da curva Bézier cúbica (`alt = 0.08 * tail_len`), evitando que rabichos curvos invadam balões vizinhos.

## 2. Alocação e Corredor de Rabicho (`QueryRouteRgn` / `SetRouteRgn`)
Portado diretamente de `CUnitPanel::LayoutBalloon`, `GetInterveningBBox`, `CBalloon::QueryRouteRgn` e `CBalloon::SetRouteRgn`:
1. Cada balão `i` nasce com seu intervalo horizontal de saída de rabicho na base: `route_rgn = [b.x + 8.0, b.x + b.w - 8.0]`.
2. Ao posicionar um balão posterior `k` (falante em `OtherToX`), para cada balão anterior `i < k` (falante em `toX_i`):
   - `QueryRouteRgn(OtherToX)` reserva uma faixa mínima (`MIN_ROUTE_WIDTH ≈ 18px` em coordenadas SVG do painel `380px`) para que `k` não invada o corredor do rabicho de `i`.
   - Após posicionar `k`, `SetRouteRgn` encolhe o `route_rgn` de `i` para o lado livre (`route_right_i = min(route_right_i, k.x)` ou `route_left_i = max(route_left_i, k.right)`).
3. **Ordem de leitura estrita:** igual a `GetInterveningBBox` — na mesma linha apenas estritamente à direita, ou abaixo da borda inferior dos balões que se sobrepõem horizontalmente.
4. **Quebra automática de quadro (*Panel Break* — `v1.0/client/panel.cpp:378`):** via `plan_panel_balloon_pages`, fechando o quadro quando o mesmo personagem já falou no quadro atual (`AvatarInPanel`), ao atingir 5 balões ou antes de invadir cabeças (`b.y + b.h > c.y - 10.0`).

## 3. Construção do Rabicho (`CBWoodringNormal::AddArrow`)
1. `xbreak` é escolhido no centro do `route_rgn` reservado (`(route_left + route_right) * 0.5`).
2. **Limite angular de 45°:** se o ângulo da vertical entre `(xbreak, base_y)` e `(tip_x, tip_y)` exceder `45°` (`|dx| > dy`), aproxima `xbreak` de `tip_x` dentro do `route_rgn` (ou limita a abertura) para evitar rabichos cortando o quadro na diagonal.
3. **Curvatura proporcional de 5% (`alt = 0.05 * tailLen`):** as duas bordas Bézier do rabicho curvam na mesma direção (`sign = tip_x > base_cx ? 1 : -1`), criando um lado côncavo e outro convexo afinando até a ponta — sem triângulos rígidos ou cruzamentos.
4. **Encadeamento do mesmo falante:** se dois balões consecutivos/empilhados pertencem ao mesmo falante, o superior conecta atravessando a borda compartilhada do acoplamento em degrau, com a ponta em `lower.y + 2.5` (ver §4).
5. **Standoff da ponta (SIGGRAPH '96):** a ponta para a `10px` do ponto-âncora ao longo do raio base→âncora (distância euclidiana) e nunca ultrapassa a âncora — é o que a mantém ~6px acima do cabelo/rosto, sem invadir a face. Invariante coberta por `test_tail_tip_reaches_mouth_destination` (raio vertical) e `test_tail_tip_stops_at_standoff_from_mouth_anchor` (raio diagonal) em `tests/comic_chat_solver_test.rs` (a asserção original do primeiro codificava o contrato pré-standoff — ponta a ≤6px da âncora — e foi corrigida no #46).

## 4. Acoplamento em Degrau (`docs/specs/35`, seção 3, regra 3 — #47)
Decisão da Lumen (2026-12-20): o acoplamento em degrau é **geral**, como manda a spec 35 — não restrito à continuação do mesmo falante, e a spec não é emendada ao comportamento do vão.
- **Regra:** quando um balão é empilhado diretamente abaixo de outro na pilha (sobreposição horizontal entre eles), ele encosta na base do anterior com **sobreposição de borda de 2px** (`y = anterior.bottom() - 2`), deslocado horizontalmente em direção ao eixo `X` do falante seguinte. É a relação vertical padrão entre balões empilhados no `find_non_overlapping_slot`: candidato em `anterior.bottom() - 2` e folga par-a-par de `-2px` nessa relação, em vez do `v_gap` uniforme.
- **Onde o degrau NÃO se aplica, o `v_gap = 9px` (`67686bc`, #40) continua valendo:** colocação na mesma linha (relação horizontal, governada pelo `h_gap`), o fallback de empilhamento extremo e qualquer relação que não seja o encoste direto na base do anterior.
- **Rabicho visível no degrau:** a visibilidade do rabicho do balão superior é protegida pelo deslocamento horizontal do degrau (parte da base do superior fica exposta) e pela penalidade de bloqueio de corredor de rabicho já existente no alocador (`tail_block_penalty`): se o balão de baixo cobrisse toda a base do superior de outro falante, o encoste perde para outra posição.
- **Ordem de leitura:** o balão acoplado continua estritamente posterior na ordem de leitura (topo na faixa `[anterior.bottom() - 2, anterior.bottom() + 1]` com sobreposição horizontal é lido como "abaixo acoplado", não como mesma linha).
- **Encadeamento de rabicho sob o degrau:** o encadeamento (§3.4) só liga balões **consecutivos** do mesmo falante — com o encoste, a busca ampla por "mesmo falante abaixo" passaria a capturar o caso A-B-A e a ponta perfuraria o balão posterior do mesmo falante; nesse caso o rabicho vai à boca pelo corredor livre (invariante de `test_aba_tail_never_crosses_subsequent_balloon`).

## Decisão para a Natasha
- Mantemos `calculate_cohesive_panel_layout` como entrada única para empacotamento de um quadro (usado pelos testes unitários existentes) e `plan_panel_balloon_pages` para o renderizador SVG com quebra automática de quadros.
