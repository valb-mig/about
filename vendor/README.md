# vendor/gpui-base

Cópia da `gpui-base` 1.1.0 (Apache-2.0, <https://github.com/longbridge/gpui-kit>), sem os testes e benchmarks de fora do `src`.

Duas mudanças.

A primeira: `src/selection_rects.rs`, novo, junta as medidas da seleção de texto em vez de pintar retângulos. `text/inline.rs`, `text/inline_object.rs`, `selectable_text.rs` e `lib.rs` chamam esse arquivo. O motivo está no ADR-014.

A segunda: a seleção era pintada pela posição que o texto tinha no quadro anterior e, com a página rolando, marcava o texto errado. Agora cada texto diz onde está antes de qualquer um ser pintado (`place`), e os pontos são refeitos na hora de pintar (`settle`). Fica em `text_selection.rs`, com chamadas em `text/selection_adapter.rs`, `text/text_view.rs` e `selectable_text.rs`. O motivo está no ADR-033.

Para atualizar o kit: copiar a versão nova por cima, refazer as quatro chamadas da primeira e, se o teste `it_stays_on_its_text_when_the_page_moves` falhar, a segunda.
