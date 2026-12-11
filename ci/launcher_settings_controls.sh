#!/usr/bin/env bash
# These controls use scratch stubs. A hand run as root can bypass directory mode checks; the isolated entry has no such capability.
set -u

entry_script=$PWD/ci/check.sh
scratch=$(mktemp -d)
trap 'chmod 700 "$scratch/blocked-cargo" "$scratch/read-only-cargo" "$scratch/blocked-toolchain" "$scratch/blocked-rustup" 2>/dev/null || true; rm -rf "$scratch"' EXIT
mkdir -p "$scratch/cargo" "$scratch/toolchain" "$scratch/rustup" "$scratch/output" \
    "$scratch/blocked-cargo" "$scratch/read-only-cargo" "$scratch/blocked-toolchain" \
    "$scratch/blocked-rustup" "$scratch/containing-output/output" \
    "$scratch/containing-checkout/checkout/.git" "$scratch/fake-home" "$scratch/cargo/nested-home"
for program in cargo rustc rustdoc rustfmt cargo-fmt cargo-clippy; do
    printf '#!/bin/sh\nexit 0\n' > "$scratch/toolchain/$program"
    chmod 700 "$scratch/toolchain/$program"
done
printf '#!/bin/sh\nexit 0\n' > "$scratch/linter"
printf '#!/bin/sh\nexit 0\n' > "$scratch/outside-program"
chmod 700 "$scratch/linter" "$scratch/outside-program"
cp "$scratch/linter" "$scratch/blocked-linter"
chmod 600 "$scratch/blocked-linter"
chmod 600 "$scratch/blocked-cargo" "$scratch/blocked-toolchain" "$scratch/blocked-rustup"
chmod 500 "$scratch/read-only-cargo"
valid=("PN_COMMON_CARGO_HOME=$scratch/cargo" "PN_COMMON_TOOLCHAIN_BIN=$scratch/toolchain" \
    "PN_COMMON_RUSTUP_HOME=$scratch/rustup" "LINTER_BIN=$scratch/linter")
working_dir=$PWD
output_path=$scratch/output

check_refusal() {
    local name=$1 expected=$2 status output refusal
    shift 2
    if output=$(cd "$working_dir" && env "${valid[@]}" "$@" bash "$entry_script" --launch "$output_path" 2>&1); then
        printf 'CONTROL=%s unexpected success\n' "$name"
        return 1
    else
        status=$?
    fi
    refusal=${output%%$'\n'*}
    if [[ $status != 2 || $refusal != "$expected" ]]; then
        printf 'CONTROL=%s unexpected status=%s output=%s\n' "$name" "$status" "$output"
        return 1
    fi
    printf 'CONTROL=%s STATUS=%s REFUSAL=%s\n' "$name" "$status" "$refusal"
}

check_refusal cargo-empty 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME is empty or relative' PN_COMMON_CARGO_HOME= || exit 1
check_refusal cargo-relative 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME is empty or relative' PN_COMMON_CARGO_HOME=relative || exit 1
check_refusal cargo-missing 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME is absent' "PN_COMMON_CARGO_HOME=$scratch/missing-cargo" || exit 1
check_refusal cargo-not-searchable 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME is not searchable' "PN_COMMON_CARGO_HOME=$scratch/blocked-cargo" || exit 1
check_refusal cargo-not-writable 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME is not writable' "PN_COMMON_CARGO_HOME=$scratch/read-only-cargo" || exit 1
check_refusal cargo-root 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME is filesystem root' PN_COMMON_CARGO_HOME=/ || exit 1
check_refusal cargo-home 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME is HOME' "HOME=$scratch/fake-home" "PN_COMMON_CARGO_HOME=$scratch/fake-home" || exit 1
check_refusal cargo-contains-home 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME contains HOME' "HOME=$scratch/cargo/nested-home" || exit 1
working_dir=$scratch/containing-checkout/checkout
check_refusal cargo-contains-checkout 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME contains checkout' "HOME=$scratch/fake-home" "PN_COMMON_CARGO_HOME=$scratch/containing-checkout" || exit 1
working_dir=$PWD
output_path=$scratch/containing-output/output
check_refusal cargo-contains-output 'ENTRY-REFUSAL PN_COMMON_CARGO_HOME contains output root' "PN_COMMON_CARGO_HOME=$scratch/containing-output" || exit 1
output_path=$scratch/output

check_refusal toolchain-empty 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN is empty or relative' PN_COMMON_TOOLCHAIN_BIN= || exit 1
check_refusal toolchain-relative 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN is empty or relative' PN_COMMON_TOOLCHAIN_BIN=relative || exit 1
check_refusal toolchain-missing 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN is absent' "PN_COMMON_TOOLCHAIN_BIN=$scratch/missing-toolchain" || exit 1
check_refusal toolchain-not-searchable 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN is not searchable' "PN_COMMON_TOOLCHAIN_BIN=$scratch/blocked-toolchain" || exit 1
for program in cargo rustc rustdoc rustfmt cargo-fmt cargo-clippy; do
    cp -a "$scratch/toolchain" "$scratch/missing-$program"
    rm "$scratch/missing-$program/$program"
    check_refusal "$program-absent" "ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN $program is absent" "PN_COMMON_TOOLCHAIN_BIN=$scratch/missing-$program" || exit 1
    cp -a "$scratch/toolchain" "$scratch/not-exec-$program"
    chmod 600 "$scratch/not-exec-$program/$program"
    check_refusal "$program-non-executable" "ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN $program is not executable" "PN_COMMON_TOOLCHAIN_BIN=$scratch/not-exec-$program" || exit 1
done
cp -a "$scratch/toolchain" "$scratch/linked-toolchain"
rm "$scratch/linked-toolchain/cargo"
ln -s "$scratch/outside-program" "$scratch/linked-toolchain/cargo"
check_refusal toolchain-link-outside 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN cargo absolute link outside system binds' "PN_COMMON_TOOLCHAIN_BIN=$scratch/linked-toolchain" || exit 1
cp -a "$scratch/toolchain" "$scratch/own-host-toolchain"
rm "$scratch/own-host-toolchain/cargo"
ln -s "$scratch/own-host-toolchain/rustc" "$scratch/own-host-toolchain/cargo"
check_refusal toolchain-link-own-host 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN cargo absolute link outside system binds' "PN_COMMON_TOOLCHAIN_BIN=$scratch/own-host-toolchain" || exit 1
cp -a "$scratch/toolchain" "$scratch/relative-leak-toolchain"
rm "$scratch/relative-leak-toolchain/cargo"
ln -s "$(realpath --relative-to="$scratch/relative-leak-toolchain" /usr/bin/bash)" "$scratch/relative-leak-toolchain/cargo"
check_refusal toolchain-relative-climb 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN cargo relative link leaves selected directory' "PN_COMMON_TOOLCHAIN_BIN=$scratch/relative-leak-toolchain" || exit 1
cp -a "$scratch/toolchain" "$scratch/loop-toolchain"
rm "$scratch/loop-toolchain/cargo"
mkdir -p "$scratch/loop-toolchain/x/y"
cp "$scratch/toolchain/rustc" "$scratch/loop-toolchain/x/cargo"
ln -s x/y "$scratch/loop-toolchain/sub"
ln -s sub/../cargo "$scratch/loop-toolchain/cargo"
check_refusal toolchain-link-hop-limit 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN cargo link exceeds 40 hops' "PN_COMMON_TOOLCHAIN_BIN=$scratch/loop-toolchain" || exit 1
cp -a "$scratch/toolchain" "$scratch/final-outside-toolchain"
rm "$scratch/final-outside-toolchain/cargo"
ln -s "/usr/..$scratch/outside-program" "$scratch/final-outside-toolchain/cargo"
check_refusal toolchain-final-outside 'ENTRY-REFUSAL PN_COMMON_TOOLCHAIN_BIN cargo resolves outside sandbox binds' "PN_COMMON_TOOLCHAIN_BIN=$scratch/final-outside-toolchain" || exit 1

check_refusal rustup-empty 'ENTRY-REFUSAL PN_COMMON_RUSTUP_HOME is empty or relative' PN_COMMON_RUSTUP_HOME= || exit 1
check_refusal rustup-relative 'ENTRY-REFUSAL PN_COMMON_RUSTUP_HOME is empty or relative' PN_COMMON_RUSTUP_HOME=relative || exit 1
check_refusal rustup-missing 'ENTRY-REFUSAL PN_COMMON_RUSTUP_HOME is absent' "PN_COMMON_RUSTUP_HOME=$scratch/missing-rustup" || exit 1
check_refusal rustup-not-searchable 'ENTRY-REFUSAL PN_COMMON_RUSTUP_HOME is not searchable' "PN_COMMON_RUSTUP_HOME=$scratch/blocked-rustup" || exit 1
check_refusal linter-empty 'ENTRY-REFUSAL LINTER_BIN is empty or relative' LINTER_BIN= || exit 1
check_refusal linter-relative 'ENTRY-REFUSAL LINTER_BIN is empty or relative' LINTER_BIN=relative || exit 1
check_refusal linter-missing 'ENTRY-REFUSAL LINTER_BIN is absent' "LINTER_BIN=$scratch/missing-linter" || exit 1
check_refusal linter-non-executable 'ENTRY-REFUSAL LINTER_BIN is not executable' "LINTER_BIN=$scratch/blocked-linter" || exit 1
