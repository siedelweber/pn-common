"""Check selected support features and the development-only runner boundary."""

import json
from pathlib import Path
import sys


FEATURE_CLASSES = {
    "cli-common": {"debug-observation": "production", "observation-test-hook": "development-only"},
    "pn-environment-context": {"default": "production", "parse": "production", "test-support": "development-only"},
    "pn-testkit": {},
}


def fail(message):
    raise ValueError(message)


def expanded(features, requested):
    reached = set()
    pending = list(requested)
    while pending:
        feature = pending.pop()
        if feature in reached:
            continue
        reached.add(feature)
        pending.extend(features.get(feature, ()))
    return reached


def validate(metadata):
    root = Path(metadata["workspace_root"]).resolve()
    members = set(metadata["workspace_members"])
    packages = {package["name"]: package for package in metadata["packages"] if package["id"] in members}
    if set(packages) != set(FEATURE_CLASSES):
        fail("support package inventory differs")
    for name, package in packages.items():
        declared = FEATURE_CLASSES[name]
        if set(package.get("features", {})) != set(declared):
            fail(f"feature declaration differs: {name}")
        if not Path(package["manifest_path"]).resolve().is_relative_to(root / "packages"):
            fail(f"workspace package escapes support root: {name}")
    development = {name: {feature for feature, kind in rows.items() if kind == "development-only"} for name, rows in FEATURE_CLASSES.items()}
    for package in metadata["packages"]:
        for dependency in package["dependencies"]:
            target = dependency["name"]
            if target == "pn-testkit" and dependency.get("kind") != "dev":
                fail(f"{package['name']}: pn-testkit normal/build edge")
            if target not in packages or dependency.get("kind") == "dev":
                continue
            requested = set(dependency.get("features", ()))
            if dependency.get("uses_default_features", True):
                requested.add("default")
            alias = dependency.get("rename") or target
            for name, features in package.get("features", {}).items():
                if name in development.get(package["name"], set()):
                    continue
                for feature in expanded(package["features"], features):
                    for prefix in (alias + "/", alias + "?/"):
                        if feature.startswith(prefix):
                            requested.add(feature[len(prefix):])
            forbidden = development[target] & expanded(packages[target].get("features", {}), requested)
            if forbidden:
                fail(f"{package['name']}: normal/build {target} development feature {sorted(forbidden)}")


def main():
    try:
        metadata = json.loads(Path(sys.argv[1]).read_text())
        validate(metadata)
    except (OSError, ValueError, KeyError, IndexError) as error:
        print(f"TESTKIT-STRUCTURAL-ERROR {error}", file=sys.stderr)
        return 2
    print("TESTKIT-GUARD selected support features and normal/build edges accepted")
    return 0


if __name__ == "__main__":
    sys.exit(main())
