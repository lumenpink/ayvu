# ADR-009: Encerramento do Suporte WASM e Extensão da API HTTP para o Sarau

- **Status:** Aceito
- **Data:** 2026-12-07
- **Contexto:** O Ayvu mantinha build condicional para `wasm32` (`wasm-bindgen`), mas o crescimento do motor (universos fechados, carregamento de `manifesto.toml`, resolução CSS/SVG e planos íntimos) tornou o alvo WebAssembly pesado demais sem ganho prático. Além disso, o **Sarau** consumirá o Ayvu exclusivamente como serviço autônomo via API HTTP (sem acoplamento como *crate* Rust).
- **Decisão:**
  1. **Abandonar o alvo `wasm32`:** Remover a feature `wasm` e restrições de navegador do `Cargo.toml` e `src/`, simplificando dependências (ex.: parser TOML e pré-processador CSS/SVG nativos).
  2. **Estender a API HTTP (`server.rs`):** Adicionar resposta estruturada (ex.: `POST /render?format=json` ou novo endpoint `POST /compose`) retornando o SVG achatado da cena junto com os metadados geométricos resolvidos (`personagens: [{ id, anchor_olhos_x, anchor_olhos_y }]` e caixas de balões) necessários para o Sarau calcular *panning* estéreo e composição `wgpu`.
- **Consequências:**
  - *Positivas:* Elimina restrições de `wasm32` no grafo de dependências; mantém o Ayvu desacoplado de consumidores externos como o Sarau.
  - *Negativas / Trade-offs:* O playground web estático deixa de rodar lógica Rust local no browser, passando a depender do daemon HTTP se mantido.
