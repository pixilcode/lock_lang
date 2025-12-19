default:
    just --list

clean:
    cargo clean
    rm -r pkg/

verify-tools:
    trunk --version

install-trunk:
    cargo install trunk

serve:
    cd lock_lang_web && trunk serve web
