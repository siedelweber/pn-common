#!/usr/bin/env bash
# The entry selects a declared checkout, cache and output root before isolating the gate.
set -u
TIMEFORMAT=$'OWN-TIME user=%3U sys=%3S'

if [[ ${1:-} == --launch || ${1:-} == --probe-env || ${1:-} == --probe-outside-path || ${1:-} == --probe-symlink-path || ${1:-} == --probe-read ]]; then
    root=$(pwd -P)
    output=${2:-}
    if [[ -z $output || $output != /* || ! -d $output || ! -d $root/.git ]]; then
        printf 'ENTRY-REFUSAL checkout or absolute output root absent\n' >&2
        exit 2
    fi
    if [[ ! -d $HOME/.cargo ]]; then
        printf 'ENTRY-REFUSAL declared Cargo home absent\n' >&2
        exit 2
    fi
    linter=${LINTER_BIN:-}
    if [[ $linter != /* || ! -x $linter ]]; then
        printf 'ENTRY-REFUSAL executable LINTER_BIN absent\n' >&2
        exit 2
    fi
    commit=$(git rev-parse HEAD) || exit 2
    if [[ -n $(git status --porcelain --untracked-files=no) ]]; then
        printf 'ENTRY-REFUSAL tracked checkout differs from %s\n' "$commit" >&2
        exit 2
    fi
    mkdir -p "$output/observations"
    extra=()
    inner=--inside
    case $1 in
        --probe-env) extra=(--setenv PN_UNDECLARED_PATH /cargo/private) ;;
        --probe-outside-path) extra=(--setenv PN_OBSERVE_ARTIFACT_DIR /cargo/private) ;;
        --probe-symlink-path) ln -sfn /cargo "$output/observations-link"; extra=(--setenv PN_OBSERVE_ARTIFACT_DIR /output/observations-link) ;;
        --probe-read) inner=--probe-read-inside; extra=(--setenv PN_PROBE_PATH "${3:-/var/home/unavailable}") ;;
    esac
    exec bwrap --die-with-parent --new-session --unshare-net --unshare-pid --unshare-uts --unshare-ipc \
        --clearenv --ro-bind /usr /usr --dir /var --ro-bind /var/usrlocal /var/usrlocal \
        --ro-bind /etc /etc --ro-bind /sys /sys \
        --ro-bind /bin /bin --ro-bind /lib /lib --ro-bind /lib64 /lib64 \
        --bind "$root" /work --bind "$HOME/.cargo" /cargo --bind "$output" /output \
        --proc /proc --dev /dev --tmpfs /tmp --setenv HOME /work --setenv CARGO_HOME /cargo \
        --setenv CARGO_TARGET_DIR /output/target --setenv TMPDIR /tmp \
        --setenv RUSTC /usr/local/bin/rustc --setenv RUSTDOC /usr/local/bin/rustdoc \
        --setenv LINTER_BIN "$linter" \
        --setenv PATH /usr/local/bin:/usr/bin:/bin --setenv LANG C.UTF-8 \
        --setenv PN_COMMON_ISOLATED yes --setenv PN_OBSERVE_ARTIFACT_DIR /output/observations \
        "${extra[@]}" --chdir /work /usr/bin/bash ci/check.sh "$inner"
fi

if [[ ${1:-} != --inside && ${1:-} != --probe-read-inside ]] || [[ ${PN_COMMON_ISOLATED:-} != yes || $PWD != /work || ! -d /output || ! -d /cargo ]]; then
    printf 'ENTRY-REFUSAL use the isolated launcher\n' >&2
    exit 2
fi
if [[ -e /var/home || -e /home || -e /run/user || ! -e /proc/self/mountinfo ]]; then
    printf 'ENTRY-REFUSAL external home visible or mount evidence absent\n' >&2
    exit 2
fi
if [[ ${1:-} == --probe-read-inside ]]; then
    python3 -B -c 'import os; from pathlib import Path; path=Path(*Path(os.environ["PN_PROBE_PATH"]).parts); path.read_bytes()'
    exit $?
fi
for name in ${!PN_@}; do
    case $name in PN_COMMON_ISOLATED|PN_OBSERVE_ARTIFACT_DIR) ;; *) printf 'ENTRY-REFUSAL undeclared runtime variable %s\n' "$name" >&2; exit 2 ;; esac
done
artifact=$(realpath -m "${PN_OBSERVE_ARTIFACT_DIR:-/missing}")
if [[ $artifact != /output/* || ! -d $artifact ]]; then
    printf 'ENTRY-REFUSAL artifact path outside declared output: %s\n' "$artifact" >&2
    exit 2
fi
if [[ ${LINTER_BIN:-} != /* || ! -x ${LINTER_BIN:-/missing} ]]; then
    printf 'ENTRY-REFUSAL executable LINTER_BIN absent\n' >&2
    exit 2
fi
set -o pipefail
source ci/gate_resources.sh
commit=$(git rev-parse HEAD) || exit 2
printf 'COMMIT=%s\n' "$commit"
printf 'ISOLATION=filesystem-allowlist,network-disabled checkout=/work cache=/cargo output=/output\n'
printf 'LINTER_BIN=%s\n' "$LINTER_BIN"
printf 'LINTER_VERSION=%s\n' "$("$LINTER_BIN" --version 2>&1)"
if [[ -f $LINTER_BIN.provenance ]]; then
    printf 'LINTER_PROVENANCE_BEGIN=%s\n' "$LINTER_BIN.provenance"
    cat "$LINTER_BIN.provenance"
    printf 'LINTER_PROVENANCE_END\n'
else
    printf 'LINTER_PROVENANCE=unavailable\n'
fi
mkdir -p /output/target
export CARGO_NET_OFFLINE=true
export PN_COMMON_METADATA=/output/resolution.json
export PN_TEST_WORKSPACE_METADATA=/output/metadata.json
root=$(gate_cgroup_root)
start=$(date -u +%s.%N)
gate_resource_sample /output/gate-resource-start.raw "$root"
times > /output/gate-cpu-start.raw
gate_resource_sample /output/gate-quiet-before-start.raw "$root"
sleep 1
gate_resource_sample /output/gate-quiet-before-end.raw "$root"
: > /output/gate-steps.tsv
failed=0

step() {
    local name=$1 status begun ended
    shift
    begun=$(date -u +%s.%N)
    gate_resource_sample "/output/gate-${name}-resource-start.raw" "$root"
    printf 'BATTERY=%s START=%s\n' "$name" "$begun"
    if { time nice -n 19 "$@"; } > "/output/gate-${name}.log" 2>&1; then status=0; else status=$?; failed=1; fi
    ended=$(date -u +%s.%N)
    gate_resource_sample "/output/gate-${name}-resource-end.raw" "$root"
    printf '%s\t%s\t%s\t%s\n' "$name" "$status" "$begun" "$ended" >> /output/gate-steps.tsv
    printf 'BATTERY=%s STATUS=%s WALL=%s LOG=/output/gate-%s.log\n' "$name" "$status" "$(awk -v a="$begun" -v b="$ended" 'BEGIN {printf "%.6f", b-a}')" "$name"
    if [[ $status != 0 ]]; then tail -n 30 "/output/gate-${name}.log"; fi
}

step metadata /usr/bin/bash -c 'cargo metadata --no-deps --locked --offline --format-version=1 > /output/metadata.json'
if [[ $failed == 0 ]]; then
    python3 -m json.tool /output/metadata.json > /dev/null || failed=1
fi
if [[ $failed == 0 ]]; then
    step resolution /usr/bin/bash -c 'cargo metadata --locked --offline --format-version=1 > /output/resolution.json'
fi
if [[ $failed == 0 ]]; then step discipline python3 -B ci/discipline.py; fi
if [[ $failed == 0 ]]; then step feature-guard python3 -B ci/testkit_guard.py /output/resolution.json; fi
if [[ $failed == 0 ]]; then step boundary-controls python3 -B ci/discipline.py --controls; fi
if [[ $failed == 0 ]]; then step network-control /usr/bin/bash -c 'route=$(python3 -B -c "import socket; connection=socket.socket(); print(connection.connect_ex((\"1.1.1.1\",443)))"); curl --noproxy "*" -kfsS --connect-timeout 2 --max-time 3 https://1.1.1.1/ > /output/network-probe.body 2> /output/network-probe.error; status=$?; if [[ $status == 7 && ( $route == 101 || $route == 113 ) ]]; then printf "NETWORK-PROBE refusal=network-unreachable socket-errno=%s curl-status=%s\n" "$route" "$status"; else cat /output/network-probe.error; printf "NETWORK-PROBE unexpected socket-errno=%s curl-status=%s\n" "$route" "$status"; exit 2; fi'; fi
# (´[PNCOMMON-rule:practice:linter-release]´) The caller supplies LINTER_BIN; the entry checks it and records its version and available provenance.
if [[ $failed == 0 ]]; then step linter "$LINTER_BIN" check --root .; fi
if [[ $failed == 0 ]]; then step markdown "$LINTER_BIN" fmt --check README.md CONTRIBUTING.md AGENTS.md adr/README.md adr/001-extraction.md adr/002-dependency-admission.md docs/design/extraction.md docs/extraction-guide.md packages/cli-common/README.md packages/environment-context/README.md packages/testkit/README.md; fi
if [[ $failed == 0 ]]; then step rustfmt cargo +nightly fmt --all -- --check; fi
if [[ $failed == 0 ]]; then step build cargo +nightly build --offline --locked --workspace --all-targets; fi
if [[ $failed == 0 ]]; then step gate-profile-build cargo +nightly build --offline --locked --workspace --all-targets --profile gate; fi
if [[ $failed == 0 ]]; then step release-check cargo +nightly check --offline --locked --workspace --release; fi
if [[ $failed == 0 ]]; then step release-build cargo +nightly build --offline --locked -p cli-common --release; fi
if [[ $failed == 0 ]]; then step clippy cargo +nightly clippy --offline --locked --workspace --all-targets -- -D warnings; fi
if [[ $failed == 0 ]]; then step tests cargo +nightly test --offline --locked --workspace --all-targets; fi
if [[ $failed == 0 ]]; then step gate-profile-tests cargo +nightly test --offline --locked --workspace --all-targets --profile gate; fi
if [[ $failed == 0 ]]; then step cli-tests cargo +nightly test --offline --locked -p cli-common --all-targets; fi
if [[ $failed == 0 ]]; then step environment-tests cargo +nightly test --offline --locked -p pn-environment-context --all-targets; fi
if [[ $failed == 0 ]]; then step testkit-tests cargo +nightly test --offline --locked -p pn-testkit --all-targets; fi
if [[ $failed == 0 ]]; then step runtime-controls /usr/bin/bash -c 'for mode in missing parent symlink; do if [[ $mode == missing ]]; then env -u PN_TEST_WORKSPACE_METADATA PN_TESTKIT_NEGATIVE_PROBE=$mode cargo +nightly test --offline --locked -p pn-testkit --lib paths::tests::runtime_refusals -- --exact --nocapture > /output/runtime-$mode.raw 2>&1; elif [[ $mode == symlink ]]; then PN_TESTKIT_CONTROL_FORCE_FAILURE=outside-symlink cargo +nightly test --offline --locked -p pn-testkit --lib paths::tests::runtime_context_controls -- --exact --nocapture > /output/runtime-$mode.raw 2>&1; else PN_TESTKIT_NEGATIVE_PROBE=$mode cargo +nightly test --offline --locked -p pn-testkit --lib paths::tests::runtime_refusals -- --exact --nocapture > /output/runtime-$mode.raw 2>&1; fi; result=$?; case $mode in missing) expected="PN_TEST_WORKSPACE_METADATA absent" ;; parent) expected="escapes its selected root" ;; symlink) expected="resolves outside" ;; esac; if [[ $result == 0 ]] || ! grep -Fq "$expected" /output/runtime-$mode.raw; then tail -n 20 /output/runtime-$mode.raw; exit 2; fi; printf "RUNTIME-PROBE=%s refusal=%s cargo-status=%s\n" "$mode" "$expected" "$result"; done'; fi
if [[ $failed == 0 ]]; then step doctests cargo +nightly test --offline --locked --workspace --doc; fi
if [[ $failed == 0 ]]; then step cli-doctests cargo +nightly test --offline --locked -p cli-common --doc; fi
if [[ $failed == 0 ]]; then step environment-doctests cargo +nightly test --offline --locked -p pn-environment-context --doc; fi
if [[ $failed == 0 ]]; then step testkit-doctests cargo +nightly test --offline --locked -p pn-testkit --doc; fi
if [[ $failed == 0 ]]; then step feature-cli cargo +nightly build --offline --locked -p cli-common --no-default-features --features debug-observation; fi
if [[ $failed == 0 ]]; then step feature-cli-clippy cargo +nightly clippy --offline --locked -p cli-common --all-targets --features debug-observation -- -D warnings; fi
if [[ $failed == 0 ]]; then step feature-cli-hook cargo +nightly test --offline --locked -p cli-common --all-targets --features observation-test-hook; fi
if [[ $failed == 0 ]]; then step feature-environment-bare cargo +nightly check --offline --locked -p pn-environment-context --no-default-features; fi
if [[ $failed == 0 ]]; then step feature-environment cargo +nightly check --offline --locked -p pn-environment-context --no-default-features --features parse; fi
if [[ $failed == 0 ]]; then step feature-environment-support cargo +nightly check --offline --locked -p pn-environment-context --no-default-features --features test-support; fi
if [[ $failed == 0 ]]; then step feature-testkit-bare cargo +nightly check --offline --locked -p pn-testkit --no-default-features; fi
gate_resource_sample /output/gate-quiet-after-start.raw "$root"
sleep 1
gate_resource_sample /output/gate-quiet-after-end.raw "$root"
gate_resource_sample /output/gate-resource-end.raw "$root"
times > /output/gate-cpu-end.raw
end=$(date -u +%s.%N)
wall=$(awk -v a="$start" -v b="$end" 'BEGIN {printf "%.6f", b-a}')
python3 -B ci/gate_resources.py /output "$wall"
printf 'GATE-END status=%s wall=%ss commit=%s\n' "$failed" "$wall" "$commit"
exit "$failed"
