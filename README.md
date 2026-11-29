# WASMIDIP

Leitor e player de arquivos MIDI no navegador. O parsing é feito em Rust, compilado para WebAssembly, e o som é sintetizado com a Web Audio API.

Projeto desenvolvido para a disciplina de Linguagens de Programação (*Linguaggi di Programmazione*), durante intercâmbio na Università Roma Tre.

## Funcionalidades

- Carrega arquivos `.mid` / `.midi` direto do computador; o arquivo é processado no próprio navegador
- Exibe em JSON o formato, o número de tracks, o timing e as notas (nota, velocity, início, duração e canal)
- Toca as notas com osciladores de onda triangular, envelope de ataque/release e filtro passa-baixa
- Controles de tocar, parar, volume e limite de notas

## Tecnologias

- [Rust](https://www.rust-lang.org/) e [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen)
- [midly](https://crates.io/crates/midly) para o parsing de MIDI
- [serde](https://serde.rs/) e `serde-wasm-bindgen` para enviar os dados ao JavaScript
- HTML, JavaScript e Web Audio API, sem framework

## Como executar

### Pré-requisitos

- Rust instalado via [rustup](https://rustup.rs/)
- [wasm-pack](https://crates.io/crates/wasm-pack): `cargo install wasm-pack`
- Um servidor HTTP local (o exemplo abaixo usa Python)

### Passos

```bash
# Clonar o repositório
git clone https://github.com/Gabriella-gssp/WASMIDIP.git
cd WASMIDIP

# 1. Compilar o WebAssembly (gera a pasta pkg/)
wasm-pack build --target web

# 2. Servir a pasta do projeto
python -m http.server 8080
```

Abra <http://localhost:8080>, escolha um arquivo MIDI e clique em **Tocar**. Abrir o `index.html` direto do disco não funciona, porque o navegador precisa carregar o módulo WASM via HTTP.

O botão **Testar WASM** escreve uma mensagem no console do navegador para confirmar que o módulo carregou.

## Estrutura

```
├── src/lib.rs     # Parsing do MIDI (funções exportadas para o JavaScript)
├── index.html     # Interface e reprodução de áudio
└── Cargo.toml     # Dependências do projeto
```

## Limitações atuais

- Usa apenas o primeiro evento de tempo encontrado; mudanças de andamento no meio da música são ignoradas
- Arquivos com timing em SMPTE (timecode) não são suportados
- O canal 10 (percussão) é ignorado
- São retornadas no máximo 1500 notas, mesmo que o limite na interface seja maior
