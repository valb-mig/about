use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub id: Uuid,
    pub name: String,
    pub text: String,
    pub proposal: Option<Proposal>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub text: String,
    pub session: Uuid,
    pub topic: Uuid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub id: Uuid,
    pub mark: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denied {
    Blank,
    Off,
    Taken,
}

impl Context {
    pub fn new(name: &str) -> Self {
        Self {
            id: Uuid::now_v7(),
            name: name.trim().to_owned(),
            text: String::new(),
            proposal: None,
        }
    }

    pub fn settled(&self) -> bool {
        !self.text.is_empty()
    }

    pub fn named(&self, name: &str) -> bool {
        self.name.to_lowercase() == name.trim().to_lowercase()
    }

    pub fn accept(&mut self, text: Option<String>) {
        if let Some(proposal) = self.proposal.take() {
            self.write(&text.unwrap_or(proposal.text));
        }
    }

    pub fn write(&mut self, text: &str) {
        if !text.trim().is_empty() {
            text.trim().clone_into(&mut self.text);
        }
    }

    pub fn known(&self) -> Known {
        Known {
            id: self.id,
            mark: mark(&self.text),
        }
    }
}

pub fn propose(
    contexts: &[Context],
    on: &[Uuid],
    name: &str,
    proposal: Proposal,
) -> Result<Context, Denied> {
    if name.trim().is_empty() || proposal.text.trim().is_empty() {
        return Err(Denied::Blank);
    }
    let known = contexts.iter().find(|context| context.named(name));
    let mut context = known.cloned().unwrap_or_else(|| Context::new(name));
    if context.settled() && !on.contains(&context.id) {
        return Err(Denied::Off);
    }
    let waiting = context.proposal.as_ref();
    if waiting.is_some_and(|waiting| waiting.session != proposal.session) {
        return Err(Denied::Taken);
    }
    context.proposal = Some(proposal);
    Ok(context)
}

pub fn brief(contexts: &[Context], on: &[Uuid], known: &[Known]) -> (Vec<String>, Vec<Known>) {
    let active = contexts
        .iter()
        .filter(|context| context.settled() && on.contains(&context.id))
        .collect::<Vec<_>>();
    let mut notes = active
        .iter()
        .filter(|context| !known.contains(&context.known()))
        .map(|context| format!("[about] Contexto \"{}\":\n{}", context.name, context.text))
        .collect::<Vec<_>>();
    let gone = known
        .iter()
        .filter(|known| !active.iter().any(|context| context.id == known.id));
    notes.extend(gone.map(|known| {
        let name = contexts.iter().find(|context| context.id == known.id);
        let name = name.map_or("que foi apagado", |context| &context.name);
        format!("[about] O contexto \"{name}\" foi desligado nesta sessão. Não o considere mais.")
    }));
    (
        notes,
        active.iter().map(|context| context.known()).collect(),
    )
}

fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |mark, byte| {
        (mark ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}
