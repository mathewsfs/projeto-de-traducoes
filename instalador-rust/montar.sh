#!/usr/bin/env bash
# Monta o executável sem caminhos deste computador dentro dele. Uso: instalador-rust/montar.sh [opções do cargo build]
set -euo pipefail
cd "$(dirname "$0")"
here="$PWD" cargo_home="${CARGO_HOME:-$HOME/.cargo}"
if command -v cygpath >/dev/null; then # no Windows o rustc vê C:\..., não /c/...
    here="$(cygpath -w "$here")" cargo_home="$(cygpath -w "$cargo_home")"
fi
sep=$'\x1f' # RUSTFLAGS separaria os caminhos nos espaços
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$cargo_home=cargo${sep}--remap-path-prefix=$here=instalador"
case "$(rustc -vV | sed -n 's/^host: //p') $*" in
    *windows-msvc*) CARGO_ENCODED_RUSTFLAGS+="${sep}-Ctarget-feature=+crt-static" ;;
esac
cargo build --release --locked "$@"
