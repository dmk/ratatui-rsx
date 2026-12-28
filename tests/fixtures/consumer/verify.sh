#!/bin/sh
set -eu
cd "$(dirname "$0")"

cargo test --locked

check_rejection() {
    example=$1
    location=$2
    message=$3
    if output=$(cargo check --locked --color never --features diagnostics --example "$example" 2>&1); then
        printf '%s unexpectedly compiled\n' "$example" >&2
        return 1
    fi
    if ! printf '%s\n' "$output" | grep -Fqx -- "  --> examples/$example.rs:$location" ||
        ! printf '%s\n' "$output" | grep -Fq -- "$message"; then
        printf '%s\n' "$output" >&2
        return 1
    fi
}

check_rejection missing_props 14:27 'cannot find struct, variant or union type `TitleProps`'
check_rejection misspelled_prop 10:33 'has no field named `txet`'
check_rejection conflicting_borrows 12:20 'cannot borrow `bio` as mutable'
