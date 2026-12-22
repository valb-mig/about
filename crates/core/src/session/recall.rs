use super::{Turn, Voice};

const LIMIT: usize = 60_000;

pub fn recall(past: &[Turn], text: &str) -> String {
    let mut kept = Vec::new();
    let mut size = 0;
    for turn in past.iter().rev() {
        size += turn.text.len();
        if size > LIMIT {
            break;
        }
        let voice = match turn.voice {
            Voice::User => "Usuário",
            Voice::Agent => "Você",
        };
        kept.push(format!("{voice}:\n{}", turn.text));
    }
    if kept.is_empty() {
        return text.to_owned();
    }
    kept.reverse();
    format!(
        "Esta conversa já vinha acontecendo. O que foi dito até aqui:\n\n{}\n\nContinue a partir desta mensagem:\n\n{text}",
        kept.join("\n\n")
    )
}
