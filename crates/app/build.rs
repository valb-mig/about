fn main() {
    println!("cargo::rerun-if-changed=about.rc");
    println!("cargo::rerun-if-changed=../../assets/logo/about.ico");
    #[cfg(windows)]
    embed_resource::compile("about.rc", embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
