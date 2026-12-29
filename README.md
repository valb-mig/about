<p align="center"><img src="assets/logo/icon.svg" width="96" alt="Ícone do about: uma exclamação e uma interrogação que dividem o mesmo ponto"></p>

<h1 align="center">about</h1>

<p align="center"><a href="https://github.com/valb-mig/about/releases/latest"><img src="https://img.shields.io/github/v/release/valb-mig/about" alt="Última release"></a></p>

<p align="center">App desktop para Linux e Windows que organiza sessões de agentes de IA como documentos, não como chat. Para quem pensa em várias frentes ao mesmo tempo e quer achar depois o que foi decidido. Em construção.</p>

<p align="center"><img src="docs/images/session.png" width="820" alt="Uma sessão aberta: o pedido em cima, a resposta com uma tabela embaixo, e a lateral com threads, pastas e sessões"></p>

## O que faz

- **Threads e sessões.** Uma thread junta as sessões de um assunto, com pastas para agrupar. Pastas e arquivos anexados na thread valem para todas as sessões dela.
- **Tópicos.** Cada assunto dentro da sessão tem o próprio campo de resposta, e a tela mostra um por vez.
- **Contextos.** Notas curtas da thread, ligadas por sessão. O agente propõe o texto e nada vale antes de você aprovar.
- **Subsessões.** Uma dúvida lateral abre ao lado, já sabendo o que foi dito, sem sujar a conversa principal.
- **Branches.** De qualquer resposta sai outra sessão, com a conversa até ali, para tentar um caminho diferente. A original não muda.
- **Importar conversas.** O que você já conversou com o Claude Code fora do about vira sessão da thread, com o histórico, e segue numa cópia. A original não muda.
- **Perfis.** Cada um tem as próprias threads e o próprio jeito de o agente responder.
- **Controle.** Pausar, retomar, parar e aprovar permissões. O que ficou no meio continua de onde estava.
- **Arquivos seus.** Tudo fica em `~/.local/share/about` (no Windows, `%LOCALAPPDATA%\about`), em TOML, Markdown e JSONL.

<p align="center"><img src="docs/images/board.png" width="820" alt="O quadro de uma thread: sessões em cartões, uma pasta com mais duas, contextos e arquivos na lateral"></p>

## Instalar

Requisitos:

- Linux x86_64 com glibc 2.39 ou mais nova (Ubuntu 24.04, Fedora 40, Arch) e driver Vulkan, ou Windows 10 (1809) ou mais novo de 64 bits.
- Um agente instalado e logado: [Claude Code](https://code.claude.com/docs) ou [opencode](https://opencode.ai/docs). Com os dois, você escolhe no perfil e em cada sessão.

No Linux:

```sh
curl -fsSL https://github.com/valb-mig/about/releases/latest/download/install.sh | bash
```

Instala em `~/.local`, sem root, com a entrada no menu do sistema. Rodar de novo atualiza.

No Windows, baixe o [`about-setup.exe`](https://github.com/valb-mig/about/releases/latest/download/about-setup.exe) ou rode no PowerShell:

```powershell
irm https://raw.githubusercontent.com/valb-mig/about/main/deploy/install.ps1 | iex
```

Instala na sua pasta de usuário, sem administrador, e põe o comando `about` no PATH. O instalador ainda não é assinado, então o SmartScreen pode avisar: "Mais informações", "Executar assim mesmo". Também há `about-windows-x86_64.zip`, para usar sem instalar, e o Scoop:

```powershell
scoop bucket add about https://github.com/valb-mig/about
scoop install about/about
```

O about procura versão nova no GitHub ao abrir e a cada 4 horas. Quando sai uma, a lateral mostra o que mudou e o botão "Atualizar"; nada é instalado sem o seu clique.

```sh
about       # abre onde você parou
about ./    # abre a thread desta pasta, ou cria uma
```

Pelo terminal também dá para ler e escrever nas sessões:

```sh
about "Olá mundo"               # sessão nova na Home, na thread com o nome do terminal
about -l                        # threads, com o número de cada uma
about -t 10                     # sessões da thread 10
about -t 10 -s 1                # a conversa da sessão 1
about -t 10 -s 1 -m "Poggers"   # envia no último tópico (--new abre outro)
about -t 10 -m "Poggers"        # envia numa sessão nova da thread
```

`--agent` e `--model` escolhem quem responde e com que modelo; sem eles, vale o que a sessão já usa ou o padrão do perfil. `--wait` espera a resposta e mostra, `--json` responde em JSON e `--from nome` diz de onde vem o texto, no lugar do nome do terminal. Permissões continuam sendo aprovadas só no app.

Outras ferramentas de IA fazem o mesmo por MCP, com `about mcp`: listam threads e sessões, leem a conversa e enviam mensagens. No Claude Code:

```sh
claude mcp add --scope user about-mcp -- about mcp
```

Dê ao servidor um nome diferente de `about`, que é o das ferramentas que os agentes já recebem dentro do app.

No Windows, remova em Configurações, Aplicativos; o desinstalador pergunta se as conversas também saem. No Linux, apague `~/.local/bin/about`, `~/.local/lib/about`, `~/.local/share/applications/about.desktop` e `~/.local/share/icons/hicolor/scalable/apps/io.github.valb-mig.about.svg`. As suas sessões ficam em `~/.local/share/about`.

## Desenvolvimento

Precisa de [rustup](https://rustup.rs), que baixa a versão certa do Rust, de [just](https://just.systems) e, no Ubuntu, de `pkg-config libfontconfig-dev libfreetype-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev`.

```sh
just dev        # roda o app
just check      # formato e clippy
just test       # testes
just install    # compila e instala deste clone
```

`ABOUT_DIR=/tmp/about just dev` usa outra pasta de dados.

## Arquitetura

Um processo só. O core guarda as regras e não conhece interface, disco nem agente. Cada sessão ativa conversa com um processo do agente dela.

```mermaid
flowchart LR
  app[App<br/>GPUI] --> core[Core<br/>Rust]
  app --> claude[Claude<br/>infra]
  app --> acp[ACP<br/>infra]
  app --> disk[Disco<br/>infra]
  claude -->|implementa Agent| core
  acp -->|implementa Agent| core
  disk -->|implementa Store| core
  claude <-->|JSON por linha| cli[claude<br/>Claude Code]
  acp <-->|JSON-RPC| oc[opencode]
  disk -->|TOML, MD, JSONL| files[(~/.local/share/about)]
```

## Docs

- [Arquitetura](docs/architecture.md)
- [Decisões](ADR.md)

## License

[MIT](LICENSE). `vendor/gpui-base` é uma cópia alterada da [gpui-base](https://github.com/longbridge/gpui-kit), Apache-2.0. As fontes JetBrains Mono, Schibsted Grotesk e Source Serif 4 usam a SIL Open Font License, com o texto em `assets/fonts/`.
