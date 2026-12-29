# Decisões de arquitetura

## ADR-001: Interface com GPUI Kit

**Context.** O about é um app desktop em que escrever é a parte principal. Precisa de um campo de texto grande, markdown que cresce enquanto o agente responde e seleção de trechos.

**Decision.** Usar `gpui-kit`, que junta GPUI, componentes e ícones numa dependência só, com licença Apache-2.0. A versão fica fixa (`=1.1.0`), porque o kit lança versão quase toda semana.

**Consequences.** Campo de texto, markdown e seleção vêm prontos. Atualizar o kit é um passo consciente, com a folha testada de novo.

## ADR-002: Falar direto com o Claude Code

**Context.** Existem dois caminhos até o Claude: o Agent Client Protocol, cujo adaptador exige Node, e o próprio `claude`, com JSON por linha na entrada e na saída.

**Decision.** Abrir um processo `claude` por sessão ativa e conversar por `stream-json`. O core conhece só os ports `Agent` e `Talk`; o protocolo fica em `infra/claude`.

**Consequences.** Não há dependência de Node, e parar, pedir permissão e responder ao vivo usam o mesmo processo. Parte do protocolo de controle é pouco documentada e pode mudar entre versões do Claude Code: os testes de `infra` guardam linhas de exemplo, e um teste ignorado por padrão conversa com o Claude instalado.

## ADR-003: Sessões isoladas da configuração global

**Context.** O Claude Code carrega o `CLAUDE.md`, os hooks e os servidores MCP do usuário. Isso faria todos os perfis responderem do mesmo jeito.

**Decision.** Abrir o processo com `--setting-sources ""` e `--strict-mcp-config`. Na Home, onde o agente roda quando nada está anexado, ler, procurar e rodar comandos pedem permissão (o ADR-025 abre uma exceção).

A lista de sessões do próprio Claude Code (`ListAgents`) também fica escondida, porque mostraria conversas de fora do perfil, e a memória automática dele fica desligada: ela é por pasta, valeria para todos os perfis e concorreria com os contextos da thread.

**Consequences.** Cada perfil parte do zero. Quem quiser as regras globais liga "Usar as minhas regras globais" no perfil.

## ADR-004: Arquivos são a fonte da verdade

**Context.** Threads precisam ser fáceis de exportar e sincronizar no futuro.

**Decision.** Perfis, threads e sessões em TOML, contextos em Markdown e conversas em JSONL, uma mensagem por linha. SQLite só entra se a busca precisar, como índice que pode ser refeito.

**Consequences.** Copiar a pasta de uma thread já é exportar o texto dela. A sessão interna do Claude fica na máquina e não vai junto.

## ADR-005: Rust 1.100.1 fixado no projeto

**Context.** O GPUI 0.3, base do `gpui-kit` 1.x, usa funções que estabilizaram no Rust 1.100. O Rust do sistema pode ser mais velho.

**Decision.** Fixar a versão em `rust-toolchain.toml`. As tarefas do `justfile` põem `~/.cargo/bin` na frente do `PATH`, para o rustup escolher essa versão mesmo onde o sistema tem outro `cargo`.

**Consequences.** Todo mundo compila com o mesmo Rust, com rustup instalado. Um `cargo build` direto, com o `cargo` do sistema, só funciona a partir da 1.100.

## ADR-006: Campo de escrita sem estilo, com altura limitada à janela

**Context.** O `Textarea` com estilo do kit mede o texto com e sem a margem interna. A largura alterna a cada quadro e o editor quebra o texto inteiro de novo: 207 ms por tecla com 11.600 palavras.

**Decision.** Usar o `Textarea` de `gpui_kit::base`, sem margem, numa coluna de largura fixa. Ele cresce até metade da janela e depois rola por dentro.

**Consequences.** Cada tecla custa cerca de 9 ms, com mil ou com 11.600 palavras, numa compilação de desenvolvimento. O menu do botão direito do campo com estilo não vem junto.

## ADR-007: Fontes em pesos fixos

**Context.** O GPUI no Linux usa só o peso padrão de uma fonte variável, e o negrito sumia.

**Decision.** Embutir Schibsted Grotesk, Source Serif 4 e JetBrains Mono em arquivos de peso fixo, gerados das fontes variáveis do Google Fonts com o `instancer` do fontTools. As três têm licença OFL, guardada ao lado delas.

**Consequences.** Um peso novo pede um arquivo novo. Ao gerar a Source Serif 4, o tamanho óptico (`opsz`) na tabela `STAT` precisa ficar marcado como opcional no nome (`Flags` 2). Sem isso, o Windows chama a família de "Source Serif 4 17pt", não acha "Source Serif 4" e mostra as respostas na fonte do sistema.

## ADR-008: Escrita no topo, conversa de cima para baixo

**Context.** Com o campo no fim do texto, cada resposta empurrava o lugar de escrever.

**Decision.** O campo de um tópico novo fica no topo de uma página vazia. Numa sessão vazia ele já está aberto; depois, abre pelo + ao lado de "Tópicos", entra na lista como rascunho e some ao enviar. Dentro de uma troca a ordem é a da leitura: pergunta e depois resposta. O que o agente faz agora é uma linha discreta embaixo da resposta dele, só com a última coisa, com os botões de pausar e parar ao lado. A conversa mostra um tópico por vez, e o que está sendo lido não troca sozinho. Um tópico abre no fim, onde estão a última resposta e o campo de responder, e a página rola meia tela além dele, para escrever longe da borda. Os outros ficam numa coluna à esquerda; sem largura para ela, viram traços ao lado da conversa, que abrem a lista quando o mouse passa. A conversa usa a lista virtualizada do GPUI.

**Consequences.** Escrever nunca sai do lugar, e ler uma troca antiga não pula quando chega resposta nova. Conversas longas custam só o que está na tela.

## ADR-009: Tópicos dentro da sessão

**Context.** Cada mensagem virava uma linha do histórico, e a continuação de um assunto se misturava com assuntos novos.

**Decision.** O campo do topo abre um tópico, e cada tópico aberto tem o próprio campo de resposta. Cada fala guarda o `topic` dela, e a ordem dos tópicos vem da última fala. Todos usam a mesma conversa com o agente; quando o usuário muda de tópico, o about avisa numa linha antes da mensagem, que não aparece na folha.

**Consequences.** O histórico vira uma lista de assuntos. O agente lembra dos outros tópicos da sessão, então isolar um assunto de verdade continua sendo papel de outra sessão ou de uma subsessão. Falas gravadas antes dos tópicos abrem um tópico por pergunta, com id calculado da posição, sempre o mesmo.

## ADR-010: Contextos escritos pelo agente e aprovados pelo usuário

**Context.** Uma decisão tomada numa sessão precisava ser recontada nas outras, e a memória automática do Claude guarda por conta própria, sem o usuário ver.

**Decision.** O contexto é uma nota da thread, ligada por sessão. O agente só propõe, pela ferramenta `propose_context`, e nada vale antes da aprovação. O texto vai numa mensagem normal, e não nas instruções da conversa, porque o Claude só lê as instruções no começo; `session.toml` guarda o que cada sessão já recebeu. A comparação entre o texto atual e o proposto usa o `similar`, que o GPUI Kit já trazia.

**Consequences.** Ligar, desligar e mudar valem na próxima mensagem, sem reabrir a conversa. Desligar avisa o agente, mas não apaga o que ele já leu.

## ADR-011: Subsessão do usuário é um fork, a do agente é uma linha

**Context.** Uma dúvida lateral suja a conversa principal, e os agentes de fundo do Claude trabalhavam sem aparecer.

**Decision.** A subsessão do usuário usa `--fork-session`, que copia a conversa até ali, mesmo com a principal trabalhando. Nada volta para a principal: quem quiser levar algo copia o texto. O agente de fundo não vira sessão, porque vive no processo da principal e não recebe mensagens do usuário; o about só mostra o que ele faz, a partir das mensagens `task_*` do Claude Code.

**Consequences.** Abrir uma subsessão custa a releitura da conversa copiada. Fechar o app ou trocar o ajuste do agente encerra os agentes de fundo, e a linha deles não fica gravada; a resposta que o Claude dá sobre eles fica.

## ADR-012: Anexar pergunta se são arquivos ou pastas

**Context.** O portal de arquivos do Linux abre para arquivos ou para pastas, nunca para os dois, e o GPUI Kit não tem seletor. Um seletor próprio, com os dois na mesma lista, foi feito e descartado: destoava do sistema.

**Decision.** "Anexar" abre um menu com "Arquivos" e "Pastas", e cada item abre o seletor do sistema no modo certo. Arrastar para a janela aceita os dois juntos.

**Consequences.** Um clique a mais, em troca do seletor que o usuário já conhece.

## ADR-013: Várias janelas num processo só

**Context.** Abrir uma thread ou uma sessão à parte poderia ser outro processo do about, mas dois processos gravariam os mesmos arquivos e falariam com a mesma conversa do agente.

**Decision.** Um processo, várias janelas. As folhas abertas são compartilhadas e cada sessão tem uma janela dona. As bibliotecas se atualizam pelo disco, que já é a fonte da verdade.

**Consequences.** Um agente nunca roda em dobro, e fechar uma janela não para o trabalho enquanto houver outra. Trazer uma janela para a frente depende do compositor, então a interface sempre mostra o caminho também na janela atual. Rodar o about de novo não abre outro processo: a trava `lock` da pasta de dados diz que já há um, e o segundo manda a pasta pedida pelo `socket` e sai. A trava é do sistema e some junto com o processo, mesmo se ele cair. Se o primeiro não responder em alguns segundos, o segundo abre sozinho, como antes.

## ADR-014: Cópia alterada da `gpui-base` para desenhar a seleção

**Context.** A seleção de texto é uma citação em potencial, e o desenho escolhido é um bloco arredondado com aspas nas pontas. O kit pinta retângulos retos dentro da `gpui-base`, sem ponto de extensão.

**Decision.** Guardar a `gpui-base` 1.1.0 em `vendor/`, ligada por `[patch.crates-io]`, com uma mudança: ela entrega as medidas da seleção, e `ui/selection.rs` desenha o contorno por cima do texto, com transparência. O que mudou está em `vendor/README.md`.

**Consequences.** Atualizar o kit pede refazer quatro chamadas na versão nova, e a correção do ADR-033. O repositório ganha 7 MB de código de terceiros, com licença Apache-2.0. A seleção dentro dos campos de escrever continua a do kit.

## ADR-015: Movimento curto e só na entrada

**Context.** As trocas de tela eram secas, mas o about fica aberto o dia todo e não pode gastar com enfeite.

**Decision.** O que entra aparece em 200 ms, com um deslocamento de até 24 px: `ui/motion.rs` tem as animações usadas. O texto da resposta surge palavra por palavra, com o recurso do kit, e a rolagem que acompanha a escrita desliza. Só opacidade e posição mudam, e o que sai some na hora. Só o que está trabalhando se mexe sem parar: o ponto da lista, a 10 quadros por segundo, e uma onda de luz nas letras da linha de status, com o `ShimmerText` do kit, que não deixa limitar os quadros.

**Consequences.** Parado, o app não redesenha nada. Com um agente trabalhando à vista, a onda custa cerca de 9% de um núcleo, numa compilação de desenvolvimento. Os testes rodam com o movimento reduzido do GPUI, que mostra o estado final direto.

## ADR-016: Cursor de texto desenhado pelo about

**Context.** O cursor do kit tem 1 px, pula de letra em letra e pisca sem parar. A largura é fixa no código do kit, mas a posição dele é pública (`prepaint_caret_geometry`).

**Decision.** `ui/caret.rs` desenha o cursor por cima do campo, dentro de `ui::field`, sem mudar a cópia da `gpui-base`. Ele tem a forma do cursor de texto do macOS: haste de 1,5 px e pontas curvas em cima e embaixo, sem o traço do meio, que encostava nas letras vizinhas. Desliza por 80 ms na mesma linha e pula direto quando troca de linha ou vai longe. A letra aparece na hora, sem animação. Ele pisca com transição e para, aceso, depois de 9,6 s sem uso. É uma exceção ao ADR-015, e o movimento reduzido desliga tudo. O cursor do kit fica quase transparente (`theme::unseen`), porque transparência total é lida como cor não definida.

**Consequences.** Todo campo novo precisa passar por `ui::field`, senão fica sem cursor visível. Cada tecla pede alguns quadros a mais, então o que roda ao desenhar o campo precisa ser barato: a busca de imagens citadas passou a descartar cedo as palavras sem ponto. `prepaint_caret_geometry` não aparece na documentação do kit e pode mudar numa atualização.

## ADR-017: Comandos no terminal, com números próprios

**Context.** Scripts e outras ferramentas precisam ler e escrever nas sessões, e o app só aceitava uma pasta. Os ids são longos demais para digitar.

**Decision.** O mesmo binário atende o terminal, com o `clap` para ler os argumentos. Threads e sessões ganham um número, guardado em arquivos `codes` em que só se acrescenta: a linha é o número. O número da thread vale para todos os perfis. Ler vai direto ao disco; enviar passa pelo app aberto (ADR-013), que é aberto se for preciso. `-m` não espera a resposta, `--wait` espera. Um texto solto abre uma sessão na Home, na thread do terminal de onde veio, reconhecida por `caller` no `thread.toml` mesmo se mudar de nome.

**Consequences.** Um número nunca muda nem é dado de novo, mesmo depois de descartar, então um script pode guardá-lo. O das threads é da máquina e não vai junto numa cópia da pasta. Qualquer programa do usuário pode escrever numa sessão, mas aprovar permissões continua só no app. As mensagens de erro do `clap` são em inglês. Um servidor MCP pode usar as mesmas operações.

## ADR-018: O agente é uma escolha do perfil e da sessão

**Context.** O core já não conhecia o Claude, mas o app nascia com um agente só, e nem o perfil nem a sessão diziam qual.

**Decision.** O agente faz parte do ajuste (`Tuning`), junto de modelo, esforço e modo. `Crew` é a lista dos que existem, montada em `infra/src/crew.rs`. A conversa guarda de quem é, e trocar no meio da sessão abre uma conversa nova no outro agente com o que já foi dito.

**Consequences.** Um agente novo aparece no perfil, na sessão e no terminal sem mudar o app. Trocar no meio custa reler a conversa, e o novo agente recebe só o texto, limitado aos últimos 60 mil bytes, não o que o anterior leu ou rodou. O que foi gravado antes desta escolha é do Claude, o único que existia.

## ADR-019: ACP para os outros agentes, começando pelo opencode

**Context.** Escolher o agente só vale com mais de um. O Claude tem um protocolo próprio (ADR-002), e escrever um adaptador inteiro para cada agente não se paga.

**Decision.** `infra/acp` fala o Agent Client Protocol, e o opencode é o primeiro agente sobre ele, com só o que é dele: comando, permissões, modelos e o motivo das falhas. O Claude continua no protocolo dele, que dispensa Node e mostra os agentes de fundo. Um agente só aparece na escolha se estiver instalado. "Decide sozinho" não é oferecido no opencode, porque ele não tem quem julgue: seria liberar tudo.

**Consequences.** O próximo agente que falar ACP custa um arquivo de comando e um de permissões. Pelo ACP não há agentes de fundo como linha no tópico. `session/resume`, `session/fork` e `session/set_model` ainda não são estáveis no protocolo: sem os dois primeiros, o about conta de novo o que foi dito. A lista de modelos vem de `opencode models` ao abrir o app e muda com frequência, então um modelo só é conferido ao abrir a conversa.

## ADR-020: Servidor MCP com as operações do terminal

**Context.** Outras ferramentas de IA chegavam às sessões só rodando comandos, sem saber quais existem nem o que cada um devolve.

**Decision.** `about mcp` oferece listar, ler e enviar, sobre as mesmas funções do terminal (ADR-017). O protocolo é escrito à mão em `infra/mcp.rs`, sem dependência nova, porque só as ferramentas são usadas e o about já falava esse tanto. Ler traz as últimas 20 falas, para não encher o contexto de quem lê. Esperar a resposta termina também quando o agente pede permissão, em vez de prender quem chamou.

**Consequences.** Qualquer cliente MCP do usuário pode pôr um agente para trabalhar, com o modo que a sessão ou o perfil já tem. Aprovar permissões continua só no app. `mcp` deixa de servir como texto solto ou nome de pasta: use `about ./mcp`. O servidor não pode se chamar `about` no cliente, porque um perfil que carrega as regras globais teria dois com esse nome.

## ADR-021: Tema claro, escuro ou o do sistema

**Context.** As cores eram constantes usadas direto no desenho, e só existia o claro. Boa parte das funções que desenham não recebe o contexto do GPUI.

**Decision.** `theme.rs` tem duas paletas com os mesmos papéis, e `theme::palette()` devolve a que está em uso, guardada por thread, porque só a thread da interface desenha. A escolha (`Tone`) fica no arquivo `tone`, vale para o app todo e muda na hora, em Configurar perfil. Sem escolha, o app abre no claro. Cada agente declara as cores dele para os dois temas (`Skin`). O escuro usa cinzas neutros e mantém o azul do app: mais claro em texto, seleção e linha, e cheio no botão principal, com letra branca nos dois temas.

**Consequences.** Cor nova entra nas duas paletas, senão não compila. Uma cor lida fora do desenho e guardada não acompanha a troca. No escuro, `deepen` ajusta o que o kit traz pronto (menus, tabelas, faixas), e um componente novo do kit pode pedir mais um ajuste ali. O visualizador de imagens é escuro nos dois temas e usa sempre a paleta clara para o texto.

## ADR-022: Lateral de vidro

**Context.** O app era todo chapado, e a lateral é a única área que não é leitura longa. Ela não tem nada do app por baixo, então vidro ali só faz sentido mostrando o que está atrás da janela.

**Decision.** A janela abre com fundo transparente e pede ao sistema para borrar o que está atrás. Só a lateral deixa passar: o resto pinta a própria folha, opaca. Item ativo, passagem do mouse e divisória da lateral são translúcidos, para acompanhar o fundo. Os textos pequenos dela usam `graphite`, não `faded`. O quanto ela deixa passar é uma escolha do app, de 0 a 50%, gravada em `glass`; sem escolha, 7%.

**Consequences.** O borrão é do compositor: funciona no Hyprland com `blur` ligado e onde houver `ext-background-effect` ou o do KDE. Onde não houver, a lateral fica só translúcida, e por isso o padrão é bem fechado e dá para zerar. O app não controla a força do borrão. Uma tela nova precisa pintar o próprio fundo ou viver dentro da coluna do conteúdo. `shell.rs` monta o `Root` direto, porque `gpui_kit::open_window` pinta a janela inteira.

## ADR-023: Windows com a mesma base e dois executáveis

**Context.** O app só existia no Linux. O kit já roda no Windows, mas a comunicação entre processos, as pastas e o lançamento usavam o que é do Linux. No Windows, um executável também é de janela ou de terminal, nunca os dois: o de janela não escreve no terminal, e o de terminal abre um console atrás do app.

**Decision.** `infra/src/os` junta tudo o que muda entre os sistemas, com um arquivo para cada um e os mesmos nomes nos dois. Os sockets continuam, pela `uds_windows`, que já vinha com o kit. O pacote leva o mesmo binário duas vezes: `about.exe`, marcado como janela por `deploy/pack.ps1`, e `bin/about.exe`, de terminal, que chama o outro para abrir o app. A barra é a do about, com os botões no tamanho do Windows (`ui/controls.rs`). O instalador é em Inno Setup, desenhado no script, com as imagens da v5 do mocha. `about --quit` pede para o app fechar e recusa se houver agente trabalhando; o instalador e o desinstalador usam isso.

**Consequences.** Chamada direta ao sistema fora de `os` não compila no outro. O instalador e o zip carregam o binário duas vezes, e a compressão quase apaga a diferença. As imagens do instalador têm o fundo pintado, porque o Inno troca transparência por preto: mudar a cor do fundo pede gerar de novo. O lançamento só sai com Linux e Windows passando.

## ADR-024: Conversa importada é um fork

**Context.** O usuário tem conversas do Claude Code feitas fora do about e quer continuá-las numa thread. Usar o mesmo id faria o about e o terminal escreverem na mesma conversa.

**Decision.** Importar copia o histórico para o `log.jsonl` e guarda o id original só como origem (`seed`). O primeiro envio abre um fork. O histórico vem do arquivo que o Claude grava em `~/.claude/projects`, lido pelo port `Archive`, que cada agente oferece se tiver. A lista de conversas passa por cima do isolamento do ADR-003 porque é o usuário que escolhe, e o agente não a vê.

**Consequences.** A original fica intacta e as duas seguem separadas. O formato do arquivo não é documentado e pode mudar entre versões do Claude Code: uma linha que não dá para ler custa só ela mesma, e um teste ignorado por padrão lê todas as conversas da máquina. O opencode ainda não oferece as dele. A sessão importada segue as regras do perfil, então sem "Usar as minhas regras globais" ela continua sem o `CLAUDE.md` e os servidores MCP de antes.

## ADR-025: A Home avisa em vez de sempre perguntar

**Context.** Sem pasta anexada, a sessão roda na Home, e a regra do ADR-003 pedia permissão até em "Decide sozinho". Quem escolhia esse modo não entendia por que o agente continuava perguntando.

**Decision.** A sessão que está na Home mostra um aviso, com "Anexar pasta" e "Fechar". Fechar, ou enviar pela janela com o aviso à vista, aceita o risco, e isso fica gravado na sessão (`warned`). Depois disso, em "Decide sozinho" a regra da Home não vale mais. Nos outros modos ela continua.

**Consequences.** Em "Decide sozinho", o agente pode ler e rodar comandos em toda a Home, onde ficam senhas e chaves, só com o julgamento do próprio modo. Mensagem de fora, pelo terminal ou pelo MCP, não aceita o aviso: a sessão segue perguntando até alguém abri-la no app. Uma subsessão herda a escolha da sessão de onde saiu.

## ADR-026: O estado das sessões no ícone da barra de tarefas

**Context.** Com o about atrás de outra janela, não dava para saber se um agente ainda trabalhava, tinha terminado ou esperava uma permissão.

**Decision.** No Windows, o ícone mostra o conjunto das sessões abertas, igual em todas as janelas. A barra de progresso corre enquanto há alguém trabalhando e fica amarela se só resta sessão pausada. O selo mostra os pedidos de permissão ("?" para um, o número para mais) ou um ponto quando chegou resposta que o usuário não viu. O ícone pisca só com pedido novo. O `Fleet` calcula o estado (`flag`), e `infra/src/os/taskbar.rs` fala com a `ITaskbarList3` numa thread própria, para o Explorer nunca travar a janela. O selo é desenhado na hora, no tamanho que o DPI pede.

**Consequences.** É o primeiro `unsafe` do projeto, restrito a esse arquivo. Pergunta escrita no meio da resposta conta como resposta nova, porque o about só reconhece como pedido o que o agente manda como permissão. O Windows não mostra o selo com os ícones pequenos. No Linux nada muda. O estado é reenviado sempre que a janela ganha ou perde o foco, o que cobre a janela recém-aberta e o Explorer reiniciado.

## ADR-027: O que vem antes da resposta vira passo

**Context.** O agente comenta o que faz entre um comando e outro. Durante o trabalho isso ajuda, mas depois a resposta ficava no fim de uma fila de parágrafos com o mesmo peso dela.

**Decision.** Cada resposta grava onde um comando entrou no texto (`cuts`). Quando ela termina, o que veio antes do último comando vira uma linha só, com a primeira frase do último passo e a contagem, e abre com um clique (opção C da v6 do mocha). O texto continua inteiro no `log.jsonl`. Trecho com mais de 480 letras conta como resposta, com tudo que vem depois dele, para um plano ou uma explicação grande nunca ficar escondido. Ao dobrar, a página rola o que a resposta encolheu, para o que está sendo lido não sair do lugar.

**Consequences.** Resposta gravada antes disso não tem os cortes e aparece inteira. Conversa importada do Claude Code tem, porque o histórico dele guarda os comandos no meio do texto. Copiar a mensagem e ler pelo terminal ou pelo MCP trazem o texto inteiro, com os passos.

## ADR-028: A mensagem espera um segundo antes de sair

**Context.** Quem enviava cedo demais só podia parar o agente, com a mensagem já na conversa dele. Quem mudava de ideia sobre um texto na fila não tinha como tirá-lo de lá.

**Decision.** Toda mensagem escrita na janela entra na fila e fica retida por um segundo. Nesse tempo, Esc tira da fila e devolve o texto ao campo de onde ele saiu; depois, Esc volta a parar o agente. O botão de cancelar ao lado de cada texto na fila faz o mesmo, sem prazo. Se o campo já tem outro texto, o que volta entra antes dele.

**Consequences.** Todo envio pela janela demora um segundo a mais. Uma segunda mensagem dentro do prazo libera a primeira na hora. Se a resposta em curso termina durante o prazo, a fila espera ele acabar. Fechar o app nesse segundo deixa a mensagem pendente, com "Enviar agora". O que chega pelo terminal ou pelo MCP não passa pela espera. Imagem colada continua anexada à sessão mesmo que o envio seja cancelado.

## ADR-029: Conversa cheia continua em outra sessão

**Context.** Com a compactação automática do Claude Code desligada, a conversa dele cresce até o limite do modelo. Dali em diante toda mensagem volta com "Prompt is too long", e reabrir o app retoma a mesma conversa cheia.

**Decision.** O agente informa quanto do contexto usou e o tamanho da janela, e a barra de baixo mostra um anel com a porcentagem, que anda a cada passo dele. A partir de 80%, a barra oferece "Continuar em outra sessão". Quando o agente recusa por falta de espaço, o anel diz "Cheia" e um aviso com a mesma saída fica no lugar do "Responder". A porcentagem não vira 100% nesse caso, porque a recusa vem antes disso. A nova fica na mesma thread, com o mesmo agente, pastas e contextos, e a primeira mensagem leva o texto recente da anterior. Mensagem que ficou sem resposta vai para o campo da nova. O limite é 80% porque o Claude Code recusa antes de encher: numa janela de 200 mil, perto de 88%.

**Consequences.** Nada troca sozinho, e a sessão antiga fica como está. O agente da nova não tem os arquivos que leu nem os comandos que rodou. O tamanho da janela só chega no fim de uma resposta, então o about guarda o último de cada modelo em `rooms.toml`: só a primeira resposta de um modelo nunca usado fica sem porcentagem. Um rascunho no "Responder" mantém o campo à vista mesmo com a conversa cheia. Vale também para agente por ACP que envia `usage_update`.

## ADR-030: Pasta anexada mostra o que mudou no git

**Context.** A lista de pastas anexadas não dizia se a pasta era um repositório nem se o agente tinha mexido nela. Para saber, era preciso abrir um terminal.

**Decision.** Pasta com `.git` ganha um ícone próprio, e o caminho mostra quantos arquivos são novos (`+`), alterados (`~`) e apagados (`−`) desde o último commit (v8 do mocha). O about chama o `git` da máquina (`infra/src/git.rs`) em segundo plano, a cada três segundos, só enquanto a pasta está na tela. O intervalo cresce em repositório lento. A chamada usa `--no-optional-locks`, para nunca disputar o índice com o agente, e desliga o `core.fsmonitor`, que deixaria o repositório rodar um programa só por ter sido anexado.

**Consequences.** Sem `git` na máquina, a contagem não aparece. Pasta nova inteira conta como um item, porque listar o conteúdo dela pode ser caro. Pasta dentro de um repositório mostra o que mudou nela, com o ícone comum.

## ADR-031: Branch de qualquer resposta

**Context.** Quando o agente tomava um rumo errado, só dava para insistir na mesma conversa ou começar outra do zero. A subsessão já copia a conversa, mas é uma pergunta de lado: abre num painel, não continua o trabalho e some com a sessão.

**Decision.** Qualquer resposta pode virar uma branch: uma sessão completa, no mesmo nível da original, com a conversa até ali (v9 do mocha). O about grava o id de cada resposta e corta a conversa do Claude nele com `--resume-session-at`. Resposta antiga, sem id, é procurada pelo texto no arquivo que o Claude guarda. Sem id nenhum, o agente recebe o que foi dito como texto, como numa conversa perdida. A branch começa com o nome da original e troca pela primeira mensagem escrita nela.

**Consequences.** A branch volta a conversa, não os arquivos: as duas sessões mexem na mesma pasta, que fica como está. Git worktree por branch ficou de fora. Na sessão com vários tópicos vem tudo o que foi dito até aquele momento, porque a memória do agente é uma só. `--resume-session-at` não aparece na ajuda do Claude Code e pode mudar; se falhar, vale o caminho do texto. No opencode é sempre o texto. Uma subsessão não gera branch, e nada volta da branch para a original.

## ADR-032: A mensagem em foco fica acesa

**Context.** Numa conversa longa, todo o texto tem o mesmo peso, e quem rola perde de vista o que estava lendo. A roda do mouse pulava de três em três linhas.

**Decision.** Ao rolar, a mensagem que passa por uma linha a um terço da tela fica com a cor de sempre, e as outras caem para 60% (opção A da v10 do mocha). Perto do começo e do fim da página, a linha anda junto com a rolagem, para a primeira e a última também entrarem em foco. Enquanto o agente escreve e a página o acompanha, o foco é dele. A mensagem debaixo do mouse também acende, sem apagar a do foco; rolar esquece o mouse até ele se mexer, para não acender cada mensagem que passa por baixo. A roda do mouse usa o mesmo deslize das setas (`glide.rs`); o touchpad já manda o movimento contínuo e passa direto.

**Consequences.** O foco é por mensagem, não por parágrafo: uma resposta que enche a tela fica toda acesa. Página que cabe na tela não apaga nada, e "Responder", pedidos e avisos nunca apagam. Com as animações desligadas no sistema, o foco continua, mas troca sem transição, e a roda volta a pular. Não há opção para desligar o foco.

## ADR-033: A seleção acompanha o mouse com suavidade

**Context.** O bloco da seleção (ADR-014) pulava de letra em letra e de linha em linha, enquanto o cursor de texto, a página e as mensagens já deslizavam.

**Decision.** `ui/follow.rs` guarda a seleção do quadro anterior e leva cada borda até a nova em 120 ms. Uma linha nova cresce a partir do lado do texto que já estava selecionado, as aspas vão direto de um ponto ao outro, e uma seleção que começa surge com transparência. Limpar a seleção some na hora, e a linha que sai dela também, como no ADR-015. Só anima o que o mouse acabou de mudar, com clique ou arrasto: quando é a página que anda, o bloco vai junto sem atraso. O deslize é o mesmo do cursor de texto (`Slide`, em `ui/motion.rs`).

**Consequences.** Só o desenho atrasa: o texto selecionado e copiado é sempre o de debaixo do mouse. Arrastar pede quadros até 120 ms depois do último movimento, e parado não redesenha nada. O movimento reduzido desliga tudo. A seleção dentro dos campos de escrever continua a do kit, sem animação. A cópia da `gpui-base` ganhou uma segunda mudança: o kit media a seleção pela posição do quadro anterior e, com a página rolando, marcava o texto errado por instantes. O que mudou está em `vendor/README.md`.

## ADR-034: A janela abre dentro da área útil e volta para onde estava

**Context.** O about não dizia o tamanho da janela, e o GPUI abre com 1536×1095 cortado pelo monitor inteiro. No Windows, isso cobre a barra de tarefas. Nada era guardado entre uma abertura e outra.

**Decision.** A primeira janela tem 1280×860, ou 90% da área útil onde isso não cabe, e abre no centro. Tamanho, posição, maximizada e monitor ficam em `frame.toml`, gravados meio segundo depois da última mudança. Na abertura, `core/frame.rs` traz a janela para dentro da área útil do mesmo monitor; se ela não cabe mais ou o monitor sumiu, abre como a primeira. Só a janela principal grava. As que saem dela seguem a janela ativa, como antes.

**Consequences.** No Wayland o app não sabe nem escolhe a posição: só o tamanho volta, e a primeira abertura usa o menor monitor, porque não dá para saber em qual vai abrir. O Hyprland diz que toda janela está maximizada, então esse estado só vale onde o ambiente também minimiza. No X11, uma janela fechada maximizada volta maximizada, mas sem o tamanho de antes.

## ADR-035: O about se atualiza pelos releases do GitHub

**Context.** Quem instalava uma versão ficava nela até lembrar de olhar o GitHub e rodar a instalação de novo.

**Decision.** O app lê os releases ao abrir e a cada 4 horas, e a oferta aparece num cartão da lateral, igual ao dos pedidos. "Depois" guarda a oferta no menu do perfil. O jeito de atualizar vem de onde o app está instalado (`os::way`): pelo `install.sh` ou pelo instalador, ele troca os próprios arquivos; pelo Scoop, mostra o comando; em outro lugar, abre a página. O download usa o `curl` do sistema e só vale se o SHA-256 bater com o `digest` que o GitHub publica, conferido com `sha256sum` ou `certutil`. Assim nenhuma dependência nova entra. No Linux, `os/swap.rs` põe os arquivos novos ao lado dos antigos, troca todos por renomeação e desfaz se um falhar. No Windows, o instalador roda sem telas, com `/REOPEN`, depois que o app fecha. Com um agente trabalhando, a troca espera o usuário confirmar. O que já rodou e o que foi adiado ficam em `update.toml`.

**Consequences.** O app fala com `api.github.com` sem o usuário pedir, só para ler os releases. O `digest` protege de arquivo corrompido ou trocado no caminho, mas não de uma conta do GitHub invadida: para isso seria preciso assinar os pacotes. As notas do release precisam de `## Mudanças`, com `### Novo` e `### Corrigido`, que `deploy/pack.sh` monta dos commits `feat` e `fix`. Se o instalador do Windows falhar, a versão antiga abre de novo e a oferta volta, sem dizer o motivo.
