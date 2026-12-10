build:
    clear
    cargo build --target wasm32-unknown-unknown --features wasm

test:
    clear
    cargo test
