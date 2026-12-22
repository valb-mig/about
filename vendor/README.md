# vendor/gpui-base

Cópia da `gpui-base` 1.1.0 (Apache-2.0, <https://github.com/longbridge/gpui-kit>), sem os testes e benchmarks de fora do `src`.

Uma mudança: `src/selection_rects.rs`, novo, junta as medidas da seleção de texto em vez de pintar retângulos. `text/inline.rs`, `text/inline_object.rs`, `selectable_text.rs` e `lib.rs` chamam esse arquivo. O motivo está no ADR-014.

Para atualizar o kit: copiar a versão nova por cima e refazer essas quatro chamadas.
