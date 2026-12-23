use std::env;
use std::path::{MAIN_SEPARATOR as SLASH, Path};

const MOST: usize = 48;

pub fn short(folder: &Path) -> String {
    match env::home_dir().map(|home| folder.strip_prefix(home).map(Path::to_owned)) {
        Some(Ok(rest)) => format!("~{SLASH}{}", rest.display()),
        _ => folder.display().to_string(),
    }
}

pub fn clipped(path: &Path) -> String {
    let whole = short(path);
    let fits = |text: &str| text.chars().count() <= MOST;
    let Some((root, rest)) = whole.split_once(SLASH).filter(|_| !fits(&whole)) else {
        return whole;
    };
    let tails = rest.match_indices(SLASH).map(|(index, _)| &rest[index..]);
    let mut cuts = tails.map(|tail| format!("{root}{SLASH}…{tail}"));
    let last = cuts.clone().next_back();
    cuts.find(|text| fits(text)).or(last).unwrap_or(whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_path_loses_its_middle_and_keeps_the_name() {
        let slash = SLASH.to_string();
        let clip = |path: &str| {
            let path = path.replace('/', &slash);
            clipped(Path::new(&path)).replace(&slash, "/")
        };
        assert_eq!(clip("/srv/notas/capa.png"), "/srv/notas/capa.png");
        let id = "01a2a306-aae1-757b-9340-8136c8411f98";
        let image = format!("/srv/about/sessions/{id}/images/imagem-7.png");
        assert_eq!(clip(&image), "/…/images/imagem-7.png");
        let name = "a".repeat(60);
        assert_eq!(clip(&format!("/srv/{name}")), format!("/…/{name}"));
        assert_eq!(clip(&format!("/{name}")), format!("/{name}"));
    }
}
