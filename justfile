# List the available commands
default:
    @just --list

# Run the tests
test:
    cargo test

# Compile the Rust code for the browser
build:
    wasm-pack build --target web

# Build, then serve the page at http://localhost:8000
serve: build
    python3 -m http.server 8000 --bind 127.0.0.1