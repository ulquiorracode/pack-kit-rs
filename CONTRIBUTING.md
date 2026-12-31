# Contributing to pack-kit

Target all Pull Requests to `dev` using Conventional Commits. Every `unsafe` block must include a `// SAFETY:` explanation, and procedural macro attributes must remain strictly type-safe (zero string literals).

```bash
cargo fmt --all -- --check
cargo check -p pack-kit --no-default-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features
cargo test --workspace --all-features
```
