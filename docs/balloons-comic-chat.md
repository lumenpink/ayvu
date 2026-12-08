# Balões Retangulares Orgânicos (Estilo Microsoft Comic Chat — SIGGRAPH '96)

- **Ticket:** #40
- **Referência Técnica:** Kurlander, Skelly & Salesin, *"Comic Chat"* (Microsoft Research, SIGGRAPH '96).

## Regras Arquiteturais (100% aderentes ao Comic Chat, com sprites próprios e saída SVG)

1. **Zona Exclusiva de Balões (Sem Oclusão Facial):**
   - A faixa superior do quadro (`y` acima do topo da cabeça dos personagens menos margem de respiro) é reservada exclusivamente para legendas e balões.
   - Nenhum corpo de balão pode cobrir rostos/cabeças do elenco nem sobrepor outro balão ou legenda.

2. **Posicionamento Guloso em Ordem de Leitura Estrita:**
   - Os balões são alocados sequencialmente na ordem das falas (`0..N`) e, uma vez posicionados, não se movem.
   - **Ordem de leitura:** o balão `i` só pode ficar na **mesma linha** estritamente à direita de `i - 1` (`x >= prev.right + h_gap`, `y >= prev.y`) ou em uma **linha inferior** (`y >= prev.bottom + v_gap`).
   - **Vínculo com o falante:** o balão busca alinhamento horizontal próximo ao `speaker_x` do falante para manter rabichos curtos e locais.

3. **Quebra Automática de Quadro (*Panel Break*):**
   - Se uma nova fala não couber dentro da zona superior livre sem invadir cabeças ou sobrepor balões, o motor fecha o quadro atual e abre um novo quadro de continuação com o mesmo cenário e elenco (`plan_panel_balloon_pages`).
   - **Decisão para a Natasha:** mantemos `calculate_cohesive_panel_layout` como empacotador de quadro único (para compatibilidade com testes unitários isolados) e expomos `plan_panel_balloon_pages` para o renderizador SVG aplicar *panel breaks* reais.

4. **Geometria SVG e Rabichos:**
   - **Fala (`Speech`):** retângulo compacto (`r = 5.0px`) com ondulação contínua de nanquim (`±1.5px`) em um único `<path>` (`stroke-width="1.8"`).
   - **Grito (`Shout`):** pontas assimétricas (`4.0px` a `11.0px`), `stroke-width="2.4"`.
   - **Rabicho:** base estreita (`7–9px`), parada de `10px` antes do ponto-alvo do rosto (SIGGRAPH '96 *standoff*), curvatura local ao balão (sem referência global fixa) e encadeamento vertical quando há dois balões do mesmo falante empilhados.
