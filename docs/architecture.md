# Arquitetura

O about é um processo só. O core guarda as regras e não conhece interface, disco nem Claude.

```mermaid
flowchart LR
  app[App<br/>GPUI] --> core[Core<br/>Rust]
  app --> claude[Claude<br/>infra]
  app --> disk[Disco<br/>infra]
  claude -->|implementa Agent| core
  disk -->|implementa Store| core
  claude <-->|JSON por linha| cli[claude<br/>Claude Code]
  disk -->|TOML, MD, JSONL| files[(~/.local/share/about)]
```

| Crate | O que guarda |
| --- | --- |
| `crates/core` | Perfil, thread, sessão, falas e os ports `Agent` e `Store` |
| `crates/infra` | `claude`: processo, protocolo e tradução. `disk`: arquivos |
| `crates/app` | `desk`: janela, lateral e quadro. `session`: a folha. `library`: o que está aberto do disco |

## Arquivos

```
~/.local/share/about/
├── current                   último perfil usado
├── profiles/<uuid>/
│   ├── profile.toml          nome, cor, ajuste do agente e regras globais
│   ├── profile.md            como o agente deve responder
│   └── threads/<uuid>/
│       ├── thread.toml       nome, pastas e anexos
│       └── sessions/<uuid>/
│           ├── session.toml  título, pasta, trecho, ajuste e id da conversa no agente
│           ├── log.jsonl     uma fala por linha, com o tópico dela
│           ├── draft.md      texto escrito e não enviado
│           └── drafts/       respostas não enviadas, uma por tópico
└── trash/<uuid>/             threads e sessões descartadas
```

`ABOUT_DIR` põe tudo em outra pasta. Uma linha estragada no `log.jsonl` custa só ela mesma, e um arquivo ilegível não esconde os outros.

## Do texto à resposta

1. A folha entrega o texto à `Session`. Se o agente trabalha, o texto entra na fila.
2. `Agent::open` abre a conversa na primeira mensagem, e `Talk::send` manda o texto.
3. Uma thread lê a saída do `claude` e a transforma em `Event`: texto, passo, pedido de permissão e fim.
4. A `Session` aplica o evento e a folha mostra o resultado. Quando o turno acaba, o próximo texto da fila sai.

Os comandos do agente viram um `Step`, que a interface conta em uma frase. O comando em si só aparece quando o agente pede permissão.

Uma sessão reaberta continua a conversa pelo id guardado em `session.toml`. Se o Claude já não tiver essa conversa, o about abre uma nova e conta de novo o que foi dito, a partir do `log.jsonl`.

## Ajuste do agente

Modelo, esforço e modo valem a partir da próxima mensagem: antes de mandar o texto, a folha compara o ajuste pedido com o do processo aberto (`Brief::suits`) e, se mudou, reabre a conversa pelo id. O jeito de responder do perfil só vale para sessões novas, porque o Claude grava as instruções no começo da conversa.

Aprovar um plano tira a sessão do modo "Só planeja", e o plano fica no texto.

## Anexos e sessões irmãs

Anexos da sessão vêm antes dos da thread. A primeira pasta é onde o agente roda, as outras entram no alcance dele, e a lista vai junto da mensagem só quando muda. Ler algo anexado não pede permissão, porque anexar já é permitir.

O about oferece ao agente uma ferramenta, `sessions`, que devolve as outras sessões da thread com estado e última fala. O pedido chega como `Event::Call`, e a janela responde com `Talk::tell`.

## Pausar

Pausar interrompe o turno e guarda onde parou; retomar pede para o agente continuar, e o texto segue na mesma resposta. Um comando interrompido no meio pode ter ficado pela metade. Fechar o app guarda a resposta parcial.

## Outra IA

Uma nova IA implementa `Agent` e `Talk` em `infra` e declara em `Offer` os modelos, esforços e modos que tem. O core e a folha não mudam.
