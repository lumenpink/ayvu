# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **compose:** adicionar scene_svg no POST /compose, suporte a PNG e PoC skz (closes #39)
- **api:** estender API HTTP com endpoint POST /compose para o Sarau (closes #38)
- **cena:** adicionar expressoes estendidas, planos intimos e heuristica ships (closes #37)
- **paper-doll:** composicao modular SVG em 7 camadas e achatamento CSS (closes #36)
- **universos:** suportar universos fechados e manifesto.toml (closes #35)

### Fixed
- **core:** alinhar props nas maos dos personagens via ancoras anatomicas (closes #18)

### Changed
- **wasm:** remover suporte wasm32 e artefatos de browser (closes #34)
- **character:** recriar billi no pipeline de nanquim e hachuras do comic chat (closes #30)
- **backdrops:** recriar backdrop do hu no padrao comic chat a partir de fotos de referencia (closes #29)
- **character:** diferenciar 8 poses e expressoes do arti em nanquim autentico (closes #28)
- **character:** recriar jacare em nanquim autentico a partir de fotos de referencia (closes #27)
- **character:** recriar capivara em nanquim autentico a partir de fotos de referencia (closes #26)
- **character:** recriar personagem aly em nanquim autentico a partir de fotos de referencia (closes #25)
- **character:** recriar personagem billi em nanquim autentico a partir de fotos de referencia (closes #24)
- **core:** adotar elenco nativo (arti, sombra, billi, aly, lu, raio) em nanquim vetorial e purgar legados do comic chat (closes #22)
- **cli:** responder com versao canonica na flag --version (closes #17)
- **docs:** adequar README ao teto normativo de 50 linhas do GOST-20 (closes #21)
- **ci:** remover campo permissions incompativel com forgejo actions (closes #15)

### Added
- **assets:** desacoplar personagens e cenarios do binario via xdg (closes #23)
- **backdrops:** expandir catalogo de cenarios vetoriais com bosque, reitoria, pista e centro de eventos em nanquim (closes #20)
- **feat:** adicionar personagens tematicos capivara e jacare da ufsc (closes #19)
- **feat:** implementar suporte ao protocolo xdg e auto-updater da banca (closes #14)
- Inicialização do repositório em conformidade com o padrão GOST.
