use std::time::{SystemTime, UNIX_EPOCH};

pub fn ago(at: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or_default();
    match now.saturating_sub(at) / 60 {
        0 => "agora".to_owned(),
        minutes @ 1..60 => format!("há {minutes} min"),
        minutes @ 60..1440 => format!("há {} h", minutes / 60),
        minutes @ 1440..2880 => format!("ontem, há {} h", minutes / 60),
        minutes => format!("há {} dias", minutes / 1440),
    }
}
