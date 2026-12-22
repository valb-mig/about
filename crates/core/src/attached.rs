use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attached(Vec<PathBuf>);

impl Attached {
    pub fn gather(session: &[PathBuf], thread: &[PathBuf]) -> Self {
        let mut all = Vec::new();
        for path in session.iter().chain(thread) {
            add(&mut all, path.clone());
        }
        Self(all)
    }

    pub fn root(&self) -> Option<&Path> {
        self.folders().next()
    }

    pub fn reach(&self) -> Vec<PathBuf> {
        self.folders().skip(1).map(Path::to_owned).collect()
    }

    pub fn named(&self, name: &str) -> Option<&Path> {
        let mut paths = self.0.iter().map(PathBuf::as_path);
        paths.find(|path| path.file_name().is_some_and(|own| own == name))
    }

    pub fn covers(&self, path: &Path) -> bool {
        let plain = path.components().all(|part| part.as_os_str() != "..");
        plain && self.0.iter().any(|item| path.starts_with(item))
    }

    pub fn notice(&self, before: &Self, text: &str) -> String {
        if self == before {
            return text.to_owned();
        }
        let list = match &self.0[..] {
            [] => "Nenhum arquivo está mais anexado a esta conversa.".to_owned(),
            paths => {
                let lines = paths.iter().map(|path| format!("- {}", path.display()));
                format!(
                    "Arquivos e pastas anexados a esta conversa:\n{}",
                    lines.collect::<Vec<_>>().join("\n")
                )
            }
        };
        format!("[about] {list}\n\n{text}")
    }

    fn folders(&self) -> impl Iterator<Item = &Path> {
        self.0
            .iter()
            .map(PathBuf::as_path)
            .filter(|path| path.is_dir())
    }
}

pub fn add(list: &mut Vec<PathBuf>, path: PathBuf) {
    if !list.contains(&path) {
        list.push(path);
    }
}
