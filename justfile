default:
    just --list

clean:
    cargo clean
    rm -r pkg/

verify:
    wasm-pack --version

install-wasm-pack:
    cargo install wasm-pack

build-web:
    wasm-pack build --target web
