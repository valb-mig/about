use about_core::context::{Context, Denied, Proposal, brief, propose};
use uuid::Uuid;

fn context(name: &str, text: &str) -> Context {
    Context {
        text: text.into(),
        ..Context::new(name)
    }
}

#[test]
fn a_context_is_told_once_and_again_when_it_changes() {
    let mut contexts = vec![
        context("Pagamento", "Aceita Pix."),
        context("Visual", "Azul."),
    ];
    let on = [contexts[0].id];
    let (notes, known) = brief(&contexts, &on, &[]);
    assert_eq!(notes, ["[about] Contexto \"Pagamento\":\nAceita Pix."]);
    assert!(brief(&contexts, &on, &known).0.is_empty());
    contexts[0].text = "Aceita Pix e cartão.".into();
    assert!(brief(&contexts, &on, &known).0[0].contains("cartão"));
}

#[test]
fn turning_off_is_told_too() {
    let contexts = [context("Pagamento", "Aceita Pix.")];
    let (_, known) = brief(&contexts, &[contexts[0].id], &[]);
    let (notes, known) = brief(&contexts, &[], &known);
    assert!(notes[0].contains("desligado"));
    assert!(known.is_empty());
}

#[test]
fn a_proposal_changes_nothing_until_it_is_accepted() {
    let mut context = context("Pagamento", "Aceita Pix.");
    context.proposal = Some(Proposal {
        text: "Aceita tudo.\n".into(),
        session: Uuid::now_v7(),
        topic: Uuid::now_v7(),
    });
    let (notes, _) = brief(std::slice::from_ref(&context), &[context.id], &[]);
    assert!(notes[0].ends_with("Aceita Pix."));
    context.accept(None);
    assert_eq!(
        (context.text.as_str(), &context.proposal),
        ("Aceita tudo.", &None)
    );
}

#[test]
fn names_ignore_case_and_spaces() {
    assert!(context("Formato em disco", "").named(" formato EM disco "));
}

#[test]
fn a_proposal_respects_who_is_there_first() {
    let proposal = |text: &str, session| Proposal {
        text: text.into(),
        session,
        topic: Uuid::now_v7(),
    };
    let (mine, other) = (Uuid::now_v7(), Uuid::now_v7());
    let fresh = propose(&[], &[], " Frete ", proposal("Grátis.", mine)).unwrap();
    assert_eq!((fresh.name.as_str(), fresh.settled()), ("Frete", false));
    let contexts = [fresh, context("Pagamento", "Aceita Pix.")];
    let again = propose(&contexts, &[], "frete", proposal("Pago.", mine)).unwrap();
    assert_eq!(again.id, contexts[0].id);
    let denied =
        |on: &[Uuid], name, text| propose(&contexts, on, name, proposal(text, other)).unwrap_err();
    assert_eq!(denied(&[], "Frete", "Pago."), Denied::Taken);
    assert_eq!(denied(&[], "Pagamento", "Boleto."), Denied::Off);
    assert_eq!(denied(&[], "Frete", " "), Denied::Blank);
    let on = [contexts[1].id];
    assert!(propose(&contexts, &on, "Pagamento", proposal("Boleto.", other)).is_ok());
}

#[test]
fn an_empty_text_keeps_what_was_there() {
    let mut context = context("Pagamento", "Aceita Pix.");
    context.write("  ");
    assert_eq!(context.text, "Aceita Pix.");
}
