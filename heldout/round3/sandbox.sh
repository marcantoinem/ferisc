#!/usr/bin/env bash
# Builds an author's folder: the documentation, the frontend crates and a
# `handin` crate with one module per task. Nothing else of the repository.
#     heldout/round3/sandbox.sh <folder> <task>...
set -euo pipefail
cd "$(dirname "$0")/../.."
dest=$1; shift
rm -rf "$dest"; mkdir -p "$dest/crates" "$dest/handin/src"
cp -r docs "$dest/docs"
for c in ferisc ferisc-core ferisc-macros; do
    cp -r "software/$c" "$dest/crates/$c"
done
cp software/Cargo.lock "$dest/Cargo.lock" 2>/dev/null || true
cat > "$dest/Cargo.toml" <<TOML
[workspace]
members = ["crates/ferisc", "crates/ferisc-core", "crates/ferisc-macros", "handin"]
resolver = "3"

# The #[program] macro checks timing contracts while compiling.
[profile.dev.build-override]
opt-level = 3
TOML
cat > "$dest/handin/Cargo.toml" <<TOML
[package]
name = "handin"
version = "0.1.0"
edition = "2024"

[dependencies]
ferisc = { path = "../crates/ferisc" }
TOML
: > "$dest/handin/src/lib.rs"
for t in "$@"; do
    echo "pub mod $t;" >> "$dest/handin/src/lib.rs"
    printf '//! %s: your hand-in (see TASKS.md).\n' "$t" > "$dest/handin/src/$t.rs"
done
# The task sheets: the common part, then this author's tasks only.
python3 - "$dest/TASKS.md" "$@" <<'PY'
import re, sys
text = open("heldout/round3/TASKS.md").read()
head, rest = text.split("\n### ", 1)
sections = {s.split(":", 1)[0]: "### " + s for s in ("\n### " + rest).split("\n### ")[1:]}
open(sys.argv[1], "w").write(head.rstrip() + "\n\n" + "\n".join(sections[t].rstrip() + "\n" for t in sys.argv[2:]))
PY
