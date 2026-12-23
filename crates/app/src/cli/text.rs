use std::collections::HashSet;

use about_core::agent::Crew;
use about_core::session::{Head, Turn, Voice, topics};

use super::roster::Row;
use crate::desk::{BRANCH, NEW};
use crate::ui::ago;

pub fn threads(rows: &[Row]) -> String {
    let profiles = rows.iter().map(|row| row.profile.id);
    let several = profiles.collect::<HashSet<_>>().len() > 1;
    let rows = rows.iter().map(|row| {
        let count = match row.heads.len() {
            1 => "1 sessão".to_owned(),
            count => format!("{count} sessões"),
        };
        let mut cells = vec![row.code.to_string(), row.thread.name.clone(), count];
        cells.push(when(row.updated()));
        if several {
            cells.push(row.profile.name.clone());
        }
        cells
    });
    table(rows.collect(), "Nenhuma thread ainda.")
}

pub fn sessions(heads: &[(usize, Head)]) -> String {
    let rows = heads
        .iter()
        .map(|(code, head)| vec![code.to_string(), title(head), when(head.updated)]);
    table(rows.collect(), "Nenhuma sessão nesta thread.")
}

pub fn talk(head: &Head, turns: &[Turn], crew: &Crew) -> String {
    let mut page = format!("# {}\n", title(head));
    for (index, topic) in topics(turns).iter().rev().enumerate() {
        if index > 0 {
            page.push_str("\n---\n");
        }
        for turn in topic.turns.iter().map(|index| &turns[*index]) {
            let who = match turn.voice {
                Voice::User => "Você",
                Voice::Agent => {
                    crew.named(turn.agent.as_deref().unwrap_or_default())
                        .face()
                        .name
                }
            };
            let text = turn.text.trim();
            page.push_str(&format!("\n## {who}, {}\n\n{text}\n", ago(turn.at)));
        }
    }
    page
}

fn title(head: &Head) -> String {
    match (head.title.is_empty(), head.origin.is_some()) {
        (true, true) => BRANCH.to_owned(),
        (true, false) => NEW.to_owned(),
        (false, true) => format!("↳ {}", head.title),
        (false, false) => head.title.clone(),
    }
}

fn when(updated: u64) -> String {
    match updated {
        0 => "-".to_owned(),
        at => ago(at),
    }
}

fn table(rows: Vec<Vec<String>>, none: &str) -> String {
    if rows.is_empty() {
        return format!("{none}\n");
    }
    let wide = |column: usize| {
        let cells = rows.iter().filter_map(|row| row.get(column));
        cells.map(|cell| cell.chars().count()).max().unwrap_or(0)
    };
    let widths = (0..rows[0].len()).map(wide).collect::<Vec<_>>();
    let lines = rows.iter().map(|row| {
        let cells = row.iter().zip(&widths).enumerate();
        let cells = cells.map(|(column, (cell, width))| match column {
            0 => format!("{cell:>width$}"),
            _ => format!("{cell:<width$}"),
        });
        let line = cells.collect::<Vec<_>>().join("  ");
        format!("{}\n", line.trim_end())
    });
    lines.collect()
}
