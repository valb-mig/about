use std::path::PathBuf;

use gpui_kit::{App, PathPromptOptions};

pub fn pick(cx: &App) -> impl Future<Output = Vec<PathBuf>> + use<> {
    let paths = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: true,
        multiple: true,
        prompt: Some("Anexar".into()),
    });
    async move {
        match paths.await {
            Ok(Ok(Some(paths))) => paths,
            _ => Vec::new(),
        }
    }
}
