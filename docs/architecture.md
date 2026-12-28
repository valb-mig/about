# Arquitetura

O about é um processo só. O core guarda as regras e não conhece interface, disco nem agente.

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

| Crate | O que guarda |
| --- | --- |
| `crates/core` | Perfil, thread, contexto, sessão, falas e os ports `Agent` e `Store` |
| `crates/infra` | `claude`: comando, protocolo e tradução. `acp`: o mesmo para quem fala Agent Client Protocol. `opencode`: comando e permissões dele, sobre o `acp`. `pipe`: o processo do agente. `tools`: as ferramentas que o about oferece aos agentes dele. `mcp`: o servidor MCP, para quem chega de fora. `disk`: arquivos. `git`: o que mudou numa pasta anexada |
| `crates/app` | `desk`: janela, lateral e quadro. `session`: a folha. `library`: o que está aberto do disco. `cli`: o comando no terminal e as ferramentas do `about mcp` |

## Arquivos

```
~/.local/share/about/
├── current                   último perfil usado
├── zoom                      tamanho do texto, em porcentagem
├── rooms.toml                tamanho da janela de contexto de cada modelo, por agente
├── lock, socket              dizem que há um about aberto e recebem a pasta ou a mensagem de quem chega depois
├── codes                     número das threads: a linha 10 tem o id da thread 10
├── profiles/<uuid>/
│   ├── profile.toml          nome, cor, ajuste do agente e regras globais
│   ├── profile.md            como o agente deve responder
│   └── threads/<uuid>/
│       ├── thread.toml       nome, pastas, anexos e o terminal de onde veio
│       ├── codes             número das sessões, do mesmo jeito
│       ├── contexts/<uuid>/
│       │   ├── context.md    nome no título e o texto que vale
│       │   └── proposal.toml mudança que espera aprovação e a sessão que propôs
│       └── sessions/<uuid>/
│           ├── session.toml  título, pasta, trecho, ajuste, contextos ligados, fila, tópicos interrompidos, origem da subsessão ou da branch e id da conversa no agente
│           ├── log.jsonl     uma fala por linha, com o tópico, as ferramentas usadas e o id da resposta no agente
│           ├── draft.md      texto escrito e não enviado
│           ├── images/       imagens coladas e enviadas
│           ├── pasted/       imagens coladas num texto ainda não enviado
│           └── drafts/       respostas não enviadas, uma por tópico
└── trash/<uuid>/             threads, sessões e contextos descartados
```

`ABOUT_DIR` põe tudo em outra pasta. Uma linha estragada no `log.jsonl` custa só ela mesma, e um arquivo ilegível não esconde os outros.

## Do texto à resposta

1. A folha entrega o texto à `Session`. Se o agente trabalha, o texto entra na fila.
2. `Agent::open` abre a conversa na primeira mensagem, e `Talk::send` manda o texto.
3. Uma thread lê a saída do `claude` e a transforma em `Event`: texto, passo, pedido de permissão e fim.
4. A `Session` aplica o evento e a folha mostra o resultado. Quando o turno acaba, o próximo texto da fila sai.

Os comandos do agente viram um `Step`, que a interface conta em uma frase. O comando em si só aparece quando o agente pede permissão.

Uma sessão reaberta continua a conversa pelo id guardado em `session.toml`. Se o Claude já não tiver essa conversa, o about abre uma nova e conta de novo o que foi dito, a partir do `log.jsonl`.

## Importar conversas

Um agente que guarda conversas fora do about oferece um `Archive`, que lista (`Past`) e lê cada uma já como falas. Listar e ler rodam fora da thread da interface. A lista deixa de fora o que o about já conhece, em qualquer perfil, e o que nunca teve resposta.

No Claude, `infra/claude/archive.rs` varre `~/.claude/projects` (ou `CLAUDE_CONFIG_DIR`) e `transcript.rs` traduz o arquivo: cada mensagem do usuário abre um tópico, os comandos viram `Step`, e raciocínio, avisos internos, resumos e caminhos abandonados ficam de fora. Imagem vira `[imagem]`.

A sessão importada guarda a conversa original em `seed` e anexa a pasta onde ela começou. A primeira mensagem abre um fork dela, e daí em diante vale o `Link` próprio. Se a original sumiu ou o agente mudou, vale o mesmo caminho da conversa perdida: o about conta de novo o que foi dito.

## Ajuste do agente

Agente, modelo, esforço e modo valem a partir da próxima mensagem: antes de mandar o texto, a folha compara o ajuste pedido com o do processo aberto (`Brief::suits`) e, se mudou, reabre a conversa pelo id. O jeito de responder do perfil só vale para sessões novas, porque o Claude grava as instruções no começo da conversa.

O perfil guarda o agente padrão das sessões novas, e cada sessão pode trocar. A conversa guardada diz de qual agente é (`Link`): quando a mensagem vai para outro, ele começa uma conversa nova e recebe o que já foi dito, como numa conversa perdida. Cada resposta guarda quem a escreveu. Trocar e voltar sem mandar nada não perde a conversa.

Aprovar um plano tira a sessão do modo "Só planeja", e o plano fica no texto.

## Anexos e sessões irmãs

Anexos da sessão vêm antes dos da thread. A primeira pasta é onde o agente roda, as outras entram no alcance dele, e a lista vai junto da mensagem só quando muda. Ler algo anexado não pede permissão, porque anexar já é permitir. Dá para anexar pelo seletor do sistema, arrastando para a janela ou colando; o que é solto ou colado numa sessão também entra no texto pelo nome.

Imagem citada numa fala aparece embaixo dela, também enquanto o texto é escrito ou espera na fila. O core acha os nomes no texto (`image::mentions`), e a folha só mostra os que existem na pasta da sessão, nos anexos ou no caminho escrito. A coluna junta em "Sessão" o que o usuário anexou ali e o que o agente citou. As imagens da coluna ficam numa caixa baixa que rola e some nas bordas (`Shelf`, sobre o mesmo `fading` que segura o comando comprido de um pedido de permissão); o tamanho de cada uma vem do cabeçalho do arquivo, e só a que está à vista é carregada.

O about oferece ao agente uma ferramenta, `sessions`, que devolve as outras sessões da thread com estado e última fala. O pedido chega como `Event::Call`, e a janela responde com `Talk::tell`.

## Contextos

Um contexto é uma nota curta da thread. O agente escreve, o usuário aprova, e cada sessão liga os que quer.

1. O agente chama `propose_context` com o nome e o texto inteiro. O about grava a proposta e responde que nada mudou ainda.
2. O pedido aparece embaixo da resposta e no quadro da thread. Contexto novo mostra o texto; mudança mostra o que sai e o que entra.
3. Aprovar grava o texto e liga o contexto na sessão que propôs. Recusar descarta a proposta, e um contexto que nunca foi aprovado some junto.
4. O texto vai junto da próxima mensagem de cada sessão que tem o contexto ligado, e só volta a ir se mudar. Desligar também é avisado.

Uma sessão não muda um contexto desligado nela, nem passa por cima da proposta de outra sessão: o agente recebe o motivo e fala com o usuário. O usuário pode editar o texto direto no quadro, sem agente.

## Subsessões

A subsessão do usuário nasce de uma sessão, pelo botão no canto direito da barra do título ou de um trecho selecionado, e abre num painel ao lado dela. É uma sessão comum com `origin` no `session.toml`: a primeira mensagem bifurca a conversa do Claude (`Start::Fork`), então ela já sabe o que foi dito e a principal nunca vê o que acontece ali. Fechar o painel guarda a subsessão embaixo da sessão, na lateral, e descartar a sessão leva as subsessões junto.

A subsessão do agente é um agente de fundo dele, um `Errand`. Vive dentro da conversa que o abriu, e por isso aparece como uma linha no tópico: o que faz agora, o pedido de permissão, o botão de parar e, no fim, o relatório. Quando ele termina, o Claude volta a falar sozinho (`Event::Woke`), e a fala entra no mesmo tópico.

Um comando que o agente deixa rodando em segundo plano também é um `Errand`, do tipo `Process`: a linha diz o que é, tem o botão de parar e some quando ele termina, porque aí o agente volta e conta o resultado.

## Branches

Uma branch é uma sessão completa que nasce de uma resposta de outra, pelo ícone no cabeçalho da resposta ou pelo menu dela. `Head::fork` copia as falas até ali, os anexos, os contextos ligados e as imagens, e guarda a origem em `trunk`. No código, `branch` é a subsessão e `fork` é a branch.

Cada resposta grava o id que o agente deu a ela (`Event::Mark`, campo `mark`). A primeira mensagem abre a conversa cortada nesse id (`Start::Fork` com `mark`, `--resume-session-at` no Claude). O id continua valendo nas cópias, então dá para fazer branch de branch. Resposta gravada sem id é procurada pelo texto no `Archive` do agente. Se não aparece, ou se o agente não sabe cortar a conversa, o about conta de novo o que foi dito até ali.

A sessão original pode ser apagada: a branch fica, sem o link de volta. Na lateral e no quadro ela vem logo depois da original, no mesmo nível.

## Pausar

Pausar interrompe o turno e guarda onde parou; retomar pede para o agente continuar, e o texto segue na mesma resposta. Um comando interrompido no meio pode ter ficado pela metade. Fechar o app guarda a resposta parcial.

Fechar o app, ou o agente cair, no meio de um pedido deixa o tópico pendente: ele aparece como "interrompido", com os botões de retomar e dispensar. Pausar e escrever em outro tópico faz o mesmo. A mensagem seguinte em outro tópico avisa o agente para não misturar os dois. A fila também é guardada e volta parada. Parar é uma escolha do usuário e não deixa nada pendente.

Fechar a última janela, ou sair com Ctrl+Q, pede confirmação enquanto alguma sessão trabalha, espera permissão ou tem agente de fundo (`desk/closing.rs`). Fechar uma janela entre várias não pergunta: a sessão dela continua em outra.

Tópico pendente fica na lista de tópicos, com fundo âmbar e o motivo: "na fila" (vai sozinho), "pendente" (a fila está parada), "pausado" ou "interrompido". A mensagem que vai abrir um tópico já nasce com o id dele, então entra na lista antes de ser enviada: abrir mostra o texto, as imagens e, com o agente parado, "Enviar agora", que manda aquela primeiro.

## Janelas

"Abrir separado" põe uma thread ou uma sessão numa janela própria. Todas são um `Desk` com um `Scope`: tudo, uma thread ou uma sessão, e é ele que escolhe a lateral.

O `Fleet` é compartilhado e guarda as folhas abertas, com a janela dona de cada uma. Mudar de janela troca só os campos de texto: a conversa com o agente continua. Uma sessão aparece em uma janela por vez; nas outras, um aviso oferece ir até ela ou trazê-la. Quem fecha passa as sessões para outra janela, e só a última encerra os agentes.

Cada janela tem a sua `Library`. Quando uma grava, avisa as outras pelo `Fleet`, e elas leem aquela thread de novo do disco.

## Terminal

`cli/args.rs` transforma a linha de comando numa tarefa. Listar e mostrar a conversa leem o disco e funcionam com o app fechado; uma resposta em andamento só aparece depois de gravada.

Enviar passa sempre pelo app, para o agente não rodar em dobro. O comando troca os números por ids e manda um `Post` pelo `socket`; se não há about aberto, abre um antes. O app responde com linhas de `Echo`: enviado, esperando permissão, a resposta ou o motivo de não ter dado certo. Sem `--wait`, o comando sai no primeiro.

| Destino | O que o app faz |
| --- | --- |
| `Session` | Escreve no último tópico, ou num novo com `--new` |
| `Thread` | Abre uma sessão nova na thread |
| `Caller` | Abre uma sessão na thread daquele terminal e mostra na janela |

Os dois primeiros não trocam o que está na tela e chegam também em threads de outro perfil. `--agent` e `--model` ajustam a sessão como o seletor dela faria: valem dali em diante. A mensagem entra na fila se o agente trabalha. `Session::outcome` diz quando a resposta daquela mensagem terminou.

O app cumprimenta com um byte assim que alguém conecta. Uma versão antiga não faz isso, e o comando avisa em vez de mandar uma mensagem que ela leria como pasta.

## MCP

`about mcp` atende outra ferramenta de IA pela entrada e saída, uma linha de JSON-RPC por mensagem. `infra/mcp.rs` cuida do protocolo e não sabe o que as ferramentas fazem; `cli/mcp.rs` diz quais existem e usa as mesmas operações do terminal.

| Ferramenta | O que faz |
| --- | --- |
| `list_threads`, `list_sessions` | O mesmo que `-l` e `-t`, em JSON |
| `read_session` | As últimas falas da sessão, 20 se nada for dito, e quantas ficaram de fora |
| `send_message` | O mesmo que `-m`. Sem thread, abre uma sessão na thread com o nome de quem chamou |

Com `wait`, a resposta é esperada em outra thread do processo, e os outros pedidos seguem. Se o agente para e pede permissão, a espera termina com `asking`: quem chamou avisa o usuário, que responde no app. Quando a entrada fecha, o processo sai, e a mensagem já enviada continua no app.

O `--bridge` é outra coisa: leva aos agentes de dentro do app as ferramentas de `infra/tools.rs`.

## Instalação

`deploy/install.sh` instala tudo em `~/.local`, sem root: baixa a última release ou, dentro de um clone, compila com `just build`.

| Arquivo | O que é |
| --- | --- |
| `bin/about` | O comando (`deploy/app.sh`): solta o app do terminal quando é para abrir a janela |
| `lib/about/about` | O binário |
| `share/applications/about.desktop` | A entrada no menu do sistema |
| `share/icons/hicolor/scalable/apps/io.github.valb-mig.about.svg` | O ícone (`assets/logo/icon.svg`), com nome longo porque muitos temas já têm um `about` |

`about` abre onde você parou. `about ./` abre a thread que tem aquela pasta anexada, ou cria uma com o nome dela. Com o about já aberto, os dois usam a janela que existe (`disk/door.rs` e `desk/caller.rs`).

Um push na branch `release` publica a versão do `Cargo.toml` pelo `.github/workflows/release.yml`.

## ACP e opencode

`acp/` fala o [Agent Client Protocol](https://agentclientprotocol.com), JSON-RPC pela entrada e saída do processo. `Reader` é o estado da conversa, sem processo nem disco, e por isso é testado com linhas de exemplo; `pipe.rs` cuida do processo, igual para o Claude e para o ACP.

1. Ao abrir, combina a versão, cria, retoma ou bifurca a conversa e ajusta modelo e modo. O texto espera por isso. O id é do agente, e chega como `Event::Named`.
2. Só o que chega durante um pedido vira evento: ao bifurcar, o opencode repete a conversa antiga inteira.
3. O pedido de permissão pode chegar sem dizer do que se trata, antes da ferramenta que o causou. Ele espera por ela até meio segundo.
4. Parar é decisão do about: o opencode responde `end_turn` mesmo cancelado.
5. O ACP não tem instruções de sistema. O jeito de responder do perfil vai junto da primeira mensagem de uma conversa nova.

As ferramentas do about chegam ao agente por um servidor MCP: ele roda o próprio about com `--bridge`, que só liga a entrada e a saída a um soquete do app.

O opencode não conta pelo ACP por que falhou: uma chave errada termina calada, e um limite de uso fica tentando sem fim. O motivo sai do log do processo (`opencode/command.rs`), e na terceira falha seguida o about para e mostra. As permissões vão em `OPENCODE_PERMISSION` (`opencode/rules.rs`). Com as regras globais desligadas, ele não lê instruções, skills nem plugins de fora, mas o `opencode.json` do usuário continua valendo, porque é lá que ficam os provedores.

## Outra IA

Uma IA que fala ACP só precisa do comando, das permissões e de quem é, como `opencode/`. Outra implementa `Agent` e `Talk` em `infra` e declara quem é em `Face` (id, nome, ícone e cores) e o que tem em `Offer` (modelos, esforços, modos e se carrega regras globais). Depois entra na lista de `infra/src/crew.rs`, o único lugar que diz quais agentes existem: o perfil, a sessão e o `--agent` leem dela (`Crew`). O core, a interface e o comando não mudam.
