"""Check selected dependency sources, local inputs and moved source discipline."""

import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib


ROOT = Path(__file__).resolve().parent.parent
PACKAGES = {"cli-common", "pn-environment-context", "pn-testkit"}
LOCAL_OWNERS = {"PNCOMMON", "CLICOMMON", "TESTKIT"}
SECRET_METHODS = {"expose_bytes", "expose_storage", "expose_field", "expose_text", "expose_port", "expose_auth", "expose_secret", "expose_secret_mut", "init_with_mut", "init_with", "try_init_with", "write_protected"}


def fail(message):
    raise ValueError(message)


def tracked():
    result = subprocess.run(["git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True)
    return [ROOT / os.fsdecode(name) for name in result.stdout.split(b"\0") if name]


def shown(path):
    return path.relative_to(ROOT) if path.is_relative_to(ROOT) else path


def local_authority(declaration):
    if set(declaration["owners"]) != LOCAL_OWNERS or declaration.get("imports"):
        fail("support owner declaration is not local-only")
    if any(edge["owner"] not in LOCAL_OWNERS or edge["target"] not in LOCAL_OWNERS for edge in declaration["may_cite"]):
        fail("support citation edge reaches outside local owners")


def admitted_registry():
    document = (ROOT / "adr/002-dependency-admission.md").read_text()
    section = document.partition("## Admitted registry lock set · `sec:common:admitted-registry`")[2]
    if not section:
        fail("registry admission table absent")
    rows = {}
    for line in section.splitlines():
        if not line.startswith("|") or line.startswith("|Registry package|") or re.fullmatch(r"\|[-|]+\|", line):
            continue
        fields = line.strip("|").split("|")
        if len(fields) != 3 or not re.fullmatch(r"[0-9a-f]{64}", fields[2]):
            fail(f"malformed registry admission row: {line}")
        identity = (fields[0], fields[1])
        if identity in rows:
            fail(f"duplicate registry admission: {identity}")
        rows[identity] = fields[2]
    if not rows:
        fail("registry admission table empty")
    return rows


def registry_lock(packages, admitted):
    for package in packages:
        if not package.get("source", "").startswith("registry+"):
            continue
        identity = (package["name"], package["version"])
        if admitted.get(identity) != package.get("checksum"):
            fail(f"unadmitted registry package or checksum: {package['name']} {package['version']}")


def manifest_inputs(paths, config_paths=None):
    for path in paths:
        if path.name != "Cargo.toml":
            continue
        data = tomllib.loads(path.read_text())
        if "patch" in data or "replace" in data:
            fail(f"Cargo source override in {shown(path)}")
        tables = [data.get("dependencies", {}), data.get("dev-dependencies", {}), data.get("build-dependencies", {})]
        tables.extend(table.get(kind, {}) for table in data.get("target", {}).values() for kind in ("dependencies", "dev-dependencies", "build-dependencies"))
        if path == ROOT / "Cargo.toml":
            tables.append(data.get("workspace", {}).get("dependencies", {}))
        for table in tables:
            for name, dependency in table.items():
                if not isinstance(dependency, dict):
                    continue
                if "git" in dependency or "registry" in dependency:
                    fail(f"unreviewed Cargo source for {name} in {shown(path)}")
                if "path" in dependency and not (path.parent / dependency["path"]).resolve().is_relative_to(ROOT):
                    fail(f"external Cargo path for {name} in {shown(path)}")
    configs = config_paths if config_paths is not None else [ROOT / ".cargo/config.toml", ROOT / ".cargo/config", Path(os.environ["CARGO_HOME"]) / "config.toml", Path(os.environ["CARGO_HOME"]) / "config"]
    for config in configs:
        if not config.exists():
            continue
        value = tomllib.loads(config.read_text())
        if "patch" in value or "source" in value or "paths" in value or "registries" in value:
            fail(f"Cargo configuration override: {config}")
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())
    for package in lock["package"]:
        source = package.get("source", "")
        if source and not source.startswith("registry+https://github.com/rust-lang/crates.io-index"):
            fail(f"unreviewed lock source: {package['name']} {source}")
    registry_lock(lock["package"], admitted_registry())


def resolved_graph(metadata):
    root = Path(metadata["workspace_root"]).resolve()
    if root != ROOT:
        fail("metadata workspace differs from checked checkout")
    packages = {package["id"]: package for package in metadata["packages"]}
    members = set(metadata["workspace_members"])
    if {packages[member]["name"] for member in members} != PACKAGES:
        fail("support workspace members differ")
    for package in packages.values():
        source = package.get("source")
        if source is not None and not source.startswith("registry+https://github.com/rust-lang/crates.io-index"):
            fail(f"dependency source is not reviewed registry: {package['name']} {source}")
        manifest = Path(package["manifest_path"]).resolve()
        if source is None and not manifest.is_relative_to(root):
            fail(f"external local package: {package['name']}")
        if source is None and package["name"] not in PACKAGES:
            fail(f"unexpected local package: {package['name']}")
    for node in metadata["resolve"]["nodes"]:
        if node["id"] not in packages:
            fail(f"unmapped resolved package: {node['id']}")
        for edge in node["deps"]:
            if edge["pkg"] not in packages:
                fail(f"unmapped resolved edge: {edge['pkg']}")
            if packages[node["id"]]["source"] is not None and edge["pkg"] in members:
                fail(f"reverse dependency from {packages[node['id']]['name']} to {packages[edge['pkg']]['name']}")


def rust_code(source):
    """Mask comments and literals while preserving byte offsets and newlines."""
    pattern = re.compile(r'//[^\n]*|/\*|(?:br|cr|r)(\#*)"|(?:b|c)?"|\'(?:\\.|[^\'\\\n])\'')
    chars = list(source)
    offset = 0
    while match := pattern.search(source, offset):
        start, end = match.span()
        token = match.group()
        if token == "/*":
            depth = 1
            while depth and end < len(source):
                if source.startswith("/*", end):
                    depth += 1
                    end += 2
                elif source.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        elif match.group(1) is not None:
            terminator = '"' + match.group(1)
            closing = source.find(terminator, end)
            end = len(source) if closing < 0 else closing + len(terminator)
        elif token.endswith('"'):
            while end < len(source):
                if source[end] == "\\":
                    end += 2
                elif source[end] == '"':
                    end += 1
                    break
                else:
                    end += 1
        for index in range(start, min(end, len(source))):
            if chars[index] != "\n":
                chars[index] = " "
        offset = end
    return "".join(chars)


def item_end(code, start):
    brackets = parentheses = 0
    for index in range(start, len(code)):
        token = code[index]
        brackets += (token == "[") - (token == "]")
        parentheses += (token == "(") - (token == ")")
        if brackets == parentheses == 0 and token == "{":
            depth = 1
            end = index + 1
            while depth and end < len(code):
                depth += (code[end] == "{") - (code[end] == "}")
                end += 1
            return end
    return len(code)


def redirected_streams(code):
    """Keep explicit child sinks while leaving parent-stream access visible."""
    for match in reversed(list(re.finditer(r"\.(stdout|stderr)\s*\(", code))):
        depth = 1
        end = match.end()
        while end < len(code) and depth:
            depth += (code[end] == "(") - (code[end] == ")")
            end += 1
        argument = code[match.end():end - 1].strip()
        pipe = r"(?:std\s*::\s*process\s*::\s*)?Stdio\s*::\s*(?:piped|null)\s*\(\s*\)"
        file = r"(?:std\s*::\s*fs\s*::\s*)?File\s*::\s*(?:create|open)\s*\(.*\)\s*(?:\.\s*unwrap\s*\(\s*\)|\?)"
        if depth == 0 and re.fullmatch(pipe + "|" + file, argument, re.S):
            start, stop = match.span(1)
            code = code[:start] + " " * (stop - start) + code[stop:]
    return code


def printing_findings(path, source):
    code = redirected_streams(rust_code(source))
    boundaries = {
        "packages/cli-common/src/lib.rs": {
            "exit_with": r"std\s*::\s*process\s*::\s*exit",
            "stdout_tty_refusal_record": r"io\s*::\s*stdout",
            "emit": r"io\s*::\s*stdout",
            "locked_stderr": r"io\s*::\s*stderr",
            "try_locked_stderr": r"io\s*::\s*stderr",
        },
    }
    for match in reversed(list(re.finditer(r"\bfn\s+(\w+)\b", code))):
        allowed = boundaries.get(path.as_posix(), {}).get(match.group(1))
        if allowed:
            end = item_end(code, match.end())
            item = re.sub(allowed + r"(?=\s*\()", lambda found: " " * len(found.group()), code[match.end():end])
            code = code[:match.end()] + item + code[end:]
    pattern = r"\b(?:print|println|eprint|eprintln|dbg)\s*!|\b(?:exit|stdout|stderr|inherit)\s*(?:\(|\bas\b)|\b(?:process|io)\s*::\s*(?:exit|stdout|stderr)\b"
    imports = re.finditer(r"\buse\s+[^;]+;", code)
    bad_import = any(re.search(r"\b(?:exit|stdout|stderr|print|println|eprint|eprintln|dbg)\b|\b(?:process|io)\s*::\s*\*", item.group()) for item in imports)
    bad_call = any(not (match.group().startswith("exit") and re.search(r"\bfn\s+$", code[:match.start()])) for match in re.finditer(pattern, code))
    if bad_import or bad_call:
        fail(f"uncontrolled printing, stream handle or exit: {path}")


def source_inputs(paths):
    forbidden = ("<" + "char" + ">").encode()
    for path in paths:
        if forbidden in path.read_bytes():
            fail(f"prohibited token: {shown(path)}")
        if path.suffix not in {".rs", ".py", ".sh"}:
            continue
        source = path.read_text()
        relative = shown(path)
        if path.suffix == ".rs":
            printing_findings(relative, source)
            for match in re.finditer(r"\b(?:include|include_str|include_bytes)\s*!\s*\(\s*\"([^\"]+)\"", source):
                literal = match.group(1)
                if not (path.parent / literal).resolve().is_relative_to(ROOT):
                    fail(f"external compile-time input: {relative}:{source[:match.start()].count(chr(10))+1}")
            for match in re.finditer(r"#\s*\[\s*(?:allow|expect)\s*\([^]]+\)\s*\]", source):
                before = source[:match.start()].rstrip().splitlines()
                if not before or not re.fullmatch(r"\s*// Justified: .+\.\s*", before[-1]):
                    fail(f"unjustified suppression: {relative}:{source[:match.start()].count(chr(10))+1}")


def secret_exits():
    rows = tomllib.loads((ROOT / "ci/secret-exposures.toml").read_text())["rows"]
    local = set(re.findall(r"\*\*Caveat [^\n]+\*\* · `(cav:cli:fixture-secret-[a-z0-9-]+)`", (ROOT / "packages/cli-common/README.md").read_text()))
    if len(rows) != 6 or len({row["label"] for row in rows}) != 6:
        fail("fixture-exit registration differs from six unique entries")
    by_path = {}
    for row in rows:
        if set(row) != {"label", "path", "function", "method", "fixture"} or row["fixture"] is not True:
            fail("fixture-exit row shape or fixture flag differs")
        if row["label"] not in local or not row["label"].startswith("cav:cli:fixture-secret-"):
            fail(f"fixture-exit label unresolved: {row['label']}")
        path = ROOT / row["path"]
        if not path.resolve().is_relative_to(ROOT):
            fail("fixture-exit path escapes checkout")
        by_path.setdefault(path, []).append(row)
    for path, declarations in by_path.items():
        source = path.read_text()
        code = rust_code(source)
        found = set()
        for match in re.finditer(r"\bfn\s+(\w+)\b", code):
            name = match.group(1)
            end = item_end(code, match.end())
            start = source.rfind("\n", 0, match.start()) + 1
            header = source[max(0, start - 3000):start]
            body = source[match.end():end]
            for row in declarations:
                label = row["label"]
                if row["function"] != name or label not in header:
                    continue
                site = re.escape(row["method"]) + r"\s*\(\s*/\*\s*\(" + re.escape(label) + r"\)\s*\*/"
                if len(re.findall(site, body)) != 1:
                    fail(f"fixture-exit site differs: {label}")
                if "Fixture-only secret boundary:" not in header or not re.search(r"// Justified: [^\n]+\.\s*\n\s*#\[allow\(clippy::disallowed_methods\)\]", header):
                    fail(f"fixture-exit justification missing: {label}")
                found.add(label)
        if found != {row["label"] for row in declarations}:
            fail(f"fixture-exit function or citation missing: {path.relative_to(ROOT)}")
        actual = re.findall(r"\b(?:" + "|".join(sorted(SECRET_METHODS)) + r")\s*\(\s*/\*\s*\((cav:cli:fixture-secret-[a-z0-9-]+)\)", source)
        if set(actual) != found or len(actual) != len(found):
            fail(f"unregistered fixture exit: {path.relative_to(ROOT)}")


def main():
    if sys.argv[1:] == ["--controls"]:
        return negative_controls()
    try:
        paths = tracked()
        metadata = json.loads(Path(os.environ["PN_COMMON_METADATA"]).read_text())
        local_authority(tomllib.loads((ROOT / ".linter/owners.toml").read_text()))
        manifest_inputs(paths)
        resolved_graph(metadata)
        source_inputs(paths)
        secret_exits()
    except (OSError, ValueError, KeyError, IndexError, subprocess.CalledProcessError) as error:
        print(f"DISCIPLINE-REFUSAL {error}", file=sys.stderr)
        return 2
    print("DISCIPLINE selected sources, inputs, suppressions and six local fixture exits accepted")
    return 0


def negative_controls():
    probe = Path("/output/discipline-probes")
    probe.mkdir(parents=True, exist_ok=True)
    manifest = probe / "Cargo.toml"
    config = probe / "config.toml"
    cases = {
        "consumer-git-https": ("manifest", '[dependencies]\nreverse = { package = "pn", git = "https://example.invalid/synthetic-source.git" }\n', "Cargo source"),
        "consumer-git-ssh": ("manifest", '[dependencies]\nrenamed = { package = "pn", git = "ssh://git@example.invalid/synthetic-source" }\n', "Cargo source"),
        "reverse-target-only": ("manifest", '[target.\'cfg(unix)\'.dependencies]\nrenamed = { package = "pn", git = "https://example.invalid/synthetic-relay" }\n', "Cargo source"),
        "reverse-target-dev": ("manifest", '[target.\'cfg(unix)\'.dev-dependencies]\nrenamed = { package = "pn", git = "https://example.invalid/synthetic-relay" }\n', "Cargo source"),
        "reverse-target-build": ("manifest", '[target.\'cfg(unix)\'.build-dependencies]\nrenamed = { package = "pn", git = "https://example.invalid/synthetic-relay" }\n', "Cargo source"),
        "external-path": ("manifest", '[dependencies]\nforeign = { path = "/var/home/consumer" }\n', "external Cargo path"),
        "patch-override": ("manifest", '[patch.crates-io]\nserde = { path = "/var/home/consumer" }\n', "Cargo source override"),
        "replace-override": ("manifest", '[replace]\n"serde:1.0.0" = { path = "/var/home/consumer" }\n', "Cargo source override"),
        "source-replacement": ("config", '[source.crates-io]\nreplace-with = "foreign"\n', "configuration override"),
        "paths-override": ("config", 'paths = ["/var/home/consumer"]\n', "configuration override"),
        "static-consumer-read": ("rust", 'const CONTENT: &str = include_str!("/var/home/consumer/Cargo.toml");\n', "external compile-time input"),
        "uncontrolled-output": ("rust", 'fn report() { println!("outside emitter"); }\n', "uncontrolled printing"),
    }
    failures = []
    try:
        for name, (kind, content, expected) in cases.items():
            target = manifest if kind == "manifest" else config if kind == "config" else probe / "probe.rs"
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content)
            try:
                if kind == "manifest":
                    manifest_inputs([target])
                elif kind == "config":
                    manifest_inputs([], [target])
                else:
                    source_inputs([target])
            except ValueError as error:
                if expected not in str(error):
                    failures.append(f"{name}: wrong refusal: {error}")
                else:
                    print(f"PROBE={name} REFUSED={error}")
            else:
                failures.append(f"{name}: accepted")
            target.unlink()
        symlink = probe / "escape"
        symlink.symlink_to("/cargo")
        manifest.write_text('[dependencies]\nforeign = { path = "escape" }\n')
        try:
            manifest_inputs([manifest])
        except ValueError as error:
            if "external Cargo path" in str(error):
                print(f"PROBE=symlink-path REFUSED={error}")
            else:
                failures.append(f"symlink-path: wrong refusal: {error}")
        else:
            failures.append("symlink-path: accepted")
        registry = tomllib.loads((ROOT / "Cargo.lock").read_text())["package"]
        admitted = admitted_registry()
        try:
            registry_lock(registry, admitted)
            print("PROBE=registry-admitted ACCEPTED=selected lock and checksums")
        except ValueError as error:
            failures.append(f"registry-admitted: wrong refusal: {error}")
        unreviewed = [{"name": "unreviewed-consumer", "version": "0.1.0", "source": "registry+https://github.com/rust-lang/crates.io-index", "checksum": "0" * 64}]
        try:
            registry_lock([*registry, *unreviewed], admitted)
        except ValueError as error:
            if "unadmitted registry package or checksum" in str(error):
                print(f"PROBE=registry-unadmitted REFUSED={error}")
            else:
                failures.append(f"registry-unadmitted: wrong refusal: {error}")
        else:
            failures.append("registry-unadmitted: accepted")
        local_declaration = tomllib.loads((ROOT / ".linter/owners.toml").read_text())
        try:
            local_authority(local_declaration)
            print("PROBE=local-owners ACCEPTED=local declaration")
        except ValueError as error:
            failures.append(f"local-owners: wrong refusal: {error}")
        foreign_declaration = {**local_declaration, "owners": [*local_declaration["owners"], "SYNTHETIC"]}
        try:
            local_authority(foreign_declaration)
        except ValueError as error:
            if "not local-only" in str(error):
                print(f"PROBE=foreign-owner REFUSED={error}")
            else:
                failures.append(f"foreign-owner: wrong refusal: {error}")
        else:
            failures.append("foreign-owner: accepted")
        local = [
            {"id": name, "name": name, "source": None, "manifest_path": str(ROOT / "packages" / directory / "Cargo.toml")}
            for name, directory in (("cli-common", "cli-common"), ("pn-environment-context", "environment-context"), ("pn-testkit", "testkit"))
        ]
        registry = "registry+https://github.com/rust-lang/crates.io-index"
        consumer = {"id": "third-party", "name": "unrelated-consumer", "source": registry, "manifest_path": "/cargo/registry/unrelated-consumer/Cargo.toml"}
        relay = {"id": "relay", "name": "relay", "source": registry, "manifest_path": "/cargo/registry/relay/Cargo.toml"}
        for name, chain, kind in (
            ("other-consumer-direct", False, "normal"),
            ("other-consumer-transitive", True, "normal"),
            ("other-consumer-development", False, "dev"),
            ("other-consumer-build", False, "build"),
        ):
            next_id = "relay" if chain else "cli-common"
            nodes = [{"id": package["id"], "deps": []} for package in local]
            nodes.append({"id": consumer["id"], "deps": [{"pkg": next_id, "dep_kinds": [{"kind": kind, "target": None}]}]})
            packages = local + [consumer]
            if chain:
                packages.append(relay)
                nodes.append({"id": relay["id"], "deps": [{"pkg": "cli-common", "dep_kinds": [{"kind": "normal", "target": None}]}]})
            synthetic = {"workspace_root": str(ROOT), "workspace_members": [package["id"] for package in local], "packages": packages, "resolve": {"nodes": nodes}}
            try:
                resolved_graph(synthetic)
            except ValueError as error:
                if "reverse dependency" in str(error):
                    print(f"PROBE={name} REFUSED={error}")
                else:
                    failures.append(f"{name}: wrong refusal: {error}")
            else:
                failures.append(f"{name}: accepted")
    finally:
        shutil.rmtree(probe, ignore_errors=True)
    for finding in failures:
        print(f"PROBE-FAILURE {finding}", file=sys.stderr)
    return bool(failures)


if __name__ == "__main__":
    sys.exit(main())
