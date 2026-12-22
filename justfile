export PATH := home_directory() / ".cargo/bin:" + env("PATH")

dev *args:
    cargo run -p about -- {{args}}

check:
    cargo fmt --check
    cargo clippy --workspace --all-targets -- -D warnings

test:
    cargo test --workspace

sweep:
    cargo sweep --time 14
