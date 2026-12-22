use uuid::Uuid;

use super::Turn;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Topic {
    pub id: Uuid,
    pub turns: Vec<usize>,
}

pub fn topics(turns: &[Turn]) -> Vec<Topic> {
    let mut topics: Vec<Topic> = Vec::new();
    for (index, turn) in turns.iter().enumerate() {
        let known = topics.iter().position(|topic| topic.id == turn.topic);
        let mut topic = known.map_or_else(
            || Topic {
                id: turn.topic,
                turns: Vec::new(),
            },
            |known| topics.remove(known),
        );
        topic.turns.push(index);
        topics.push(topic);
    }
    topics.reverse();
    topics
}
