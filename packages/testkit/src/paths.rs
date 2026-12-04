use std::io;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

/// A path selected from the running test's package and runner environment.
/// (´def:testkit:runtime-path´)
#[derive(Clone, Copy)]
pub enum RuntimePath<'a> {
    /// A relative path within the selected workspace.
    Workspace(&'a str),
    /// A relative path within the selected package.
    Package(&'a str),
    /// A binary target supplied by the runner, possibly outside the workspace.
    Executable(&'a str),
}

struct RuntimeContext {
    root: PathBuf,
    package: PathBuf,
}

fn refusal(found: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!(
        "expected selected Cargo workspace metadata and package; found {found}; set PN_TEST_WORKSPACE_METADATA to fresh cargo metadata JSON for this checkout"
    ))
}

fn absolute_canonical(name: &str) -> io::Result<PathBuf> {
    let value = std::env::var_os(name).ok_or_else(|| refusal(format!("{name} absent")))?;
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err(refusal(format!("{name} is not absolute: {}", path.display())));
    }
    path.canonicalize()
        .map_err(|error| refusal(format!("{name}={}: {error}", path.display())))
}

fn metadata_string<'a>(value: &'a Value, key: &str) -> io::Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| refusal(format!("metadata {key} absent or malformed")))
}

fn context() -> io::Result<RuntimeContext> {
    let selected = absolute_canonical("CARGO_MANIFEST_DIR")?;
    let name = std::env::var("CARGO_PKG_NAME").map_err(|error| refusal(format!("CARGO_PKG_NAME: {error}")))?;
    let metadata_path = absolute_canonical("PN_TEST_WORKSPACE_METADATA")?;
    if !metadata_path.is_file() {
        return Err(refusal("PN_TEST_WORKSPACE_METADATA is not a file"));
    }
    let bytes = std::fs::read(&metadata_path)
        .map_err(|error| refusal(format!("PN_TEST_WORKSPACE_METADATA={}: {error}", metadata_path.display())))?;
    let metadata: Value = serde_json::from_slice(&bytes).map_err(|error| refusal(format!("metadata JSON: {error}")))?;
    let root = Path::new(metadata_string(&metadata, "workspace_root")?)
        .canonicalize()
        .map_err(|error| refusal(format!("metadata workspace_root: {error}")))?;
    if !root.is_absolute() || !root.join("Cargo.toml").is_file() {
        return Err(refusal("metadata workspace_root is not a workspace directory"));
    }
    let members = metadata
        .get("workspace_members")
        .and_then(Value::as_array)
        .ok_or_else(|| refusal("metadata workspace_members absent or malformed"))?;
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| refusal("metadata packages absent or malformed"))?;
    let matches: Vec<_> = packages
        .iter()
        .filter(|package| package.get("name").and_then(Value::as_str) == Some(name.as_str()))
        .filter(|package| {
            let Some(manifest) = package.get("manifest_path").and_then(Value::as_str) else {
                return false;
            };
            Path::new(manifest)
                .canonicalize()
                .ok()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .is_some_and(|parent| parent == selected)
        })
        .collect();
    if matches.len() != 1 {
        return Err(refusal(format!(
            "CARGO_PKG_NAME={name:?} and CARGO_MANIFEST_DIR do not select one metadata package"
        )));
    }
    let package = matches[0];
    let id = metadata_string(package, "id")?;
    if !members.iter().any(|member| member.as_str() == Some(id)) {
        return Err(refusal(format!("selected package {id} is not a workspace member")));
    }
    if !selected.starts_with(&root) || !selected.join("Cargo.toml").is_file() {
        return Err(refusal(
            "selected package is outside the metadata workspace or lacks its manifest",
        ));
    }
    Ok(RuntimeContext { root, package: selected })
}

/// Resolve a test path from the running package and runner-provided Cargo metadata.
/// (´def:testkit:runtime-path´)
///
/// # Errors
/// Refuses missing, malformed or mismatched runtime metadata, escaping paths and absent executable targets.
pub fn runtime_path(request: RuntimePath<'_>) -> io::Result<PathBuf> {
    let context = context()?;
    let (base, relative) = match request {
        RuntimePath::Workspace(relative) => (context.root.as_path(), relative),
        RuntimePath::Package(relative) => (context.package.as_path(), relative),
        RuntimePath::Executable(name) => {
            if name.is_empty()
                || !Path::new(name).components().all(|part| matches!(part, Component::Normal(_)))
                || Path::new(name).components().count() != 1
            {
                return Err(refusal(format!("invalid binary target name {name:?}")));
            }
            let variable = format!("CARGO_BIN_EXE_{name}");
            let path = PathBuf::from(std::env::var_os(&variable).ok_or_else(|| refusal(format!("{variable} absent")))?);
            if !path.is_absolute() || !path.is_file() {
                return Err(refusal(format!(
                    "{variable} is not an absolute existing file: {}",
                    path.display()
                )));
            }
            return Ok(path);
        }
    };
    if !Path::new(relative)
        .components()
        .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
    {
        return Err(refusal(format!("relative path {relative:?} escapes its selected root")));
    }
    let result = base.join(relative);
    let existing = result
        .ancestors()
        .find(|path| path.symlink_metadata().is_ok())
        .ok_or_else(|| refusal(format!("{}, no existing ancestor", result.display())))?;
    let actual = existing
        .canonicalize()
        .map_err(|error| refusal(format!("{}: {error}", existing.display())))?;
    if !actual.starts_with(base) {
        return Err(refusal(format!(
            "{} resolves outside {} through {}",
            result.display(),
            base.display(),
            actual.display()
        )));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch_dir(name: &str) -> PathBuf {
        let parent = std::env::var_os("PN_OBSERVE_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
        parent.join(format!("pn-testkit-{name}-{}", std::process::id()))
    }

    /// Claim: The selected runtime workspace supplies the path, while an escaping relative path refuses.
    /// ´claim:testkit:runtime-workspace-controls-paths´
    /// ´test:unit:workspace-relocation´
    #[test]
    fn workspace_relocation() -> io::Result<()> {
        let root = runtime_path(RuntimePath::Workspace(""))?;
        let package = runtime_path(RuntimePath::Package(""))?;
        assert!(package.starts_with(&root));
        assert!(runtime_path(RuntimePath::Workspace("../outside")).is_err());
        assert!(runtime_path(RuntimePath::Executable("../outside")).is_err());
        Ok(())
    }

    /// Claim: Missing metadata and a parent component refuse at their own boundary; the separate context controls cover symlink refusal.
    /// ´claim:testkit:runtime-refusals´
    /// ´test:unit:runtime-refusals´
    #[test]
    fn runtime_refusals() -> io::Result<()> {
        let probe = std::env::var("PN_TESTKIT_NEGATIVE_PROBE").unwrap_or_default();
        if probe == "missing" {
            return runtime_path(RuntimePath::Workspace("")).map(|_| ());
        }
        runtime_path(RuntimePath::Workspace(""))?;
        let error = runtime_path(RuntimePath::Workspace("../outside"))
            .err()
            .ok_or_else(|| refusal("parent escape accepted"))?;
        assert!(error.to_string().contains("escapes its selected root"));
        if probe == "parent" {
            return Err(error);
        }
        Ok(())
    }

    /// Claim: A nested consumer member resolves its own workspace marker without a pn-testkit member.
    /// ´claim:testkit:external-consumer-context´
    /// ´test:unit:external-consumer-context´
    #[test]
    fn external_consumer_context() -> io::Result<()> {
        if std::env::var_os("PN_TEST_EXTERNAL_CHILD").is_some() {
            let marker = runtime_path(RuntimePath::Workspace("marker"))?;
            assert_eq!(std::fs::read_to_string(marker)?, "external consumer marker");
            return Ok(());
        }
        let root = scratch_dir("external");
        let package = root.join("members/nested/consumer");
        std::fs::create_dir_all(&package)?;
        let result = (|| {
            std::fs::write(
                root.join("Cargo.toml"),
                "[workspace]\nmembers = [\"members/nested/consumer\"]\n",
            )?;
            std::fs::write(
                package.join("Cargo.toml"),
                "[package]\nname = \"consumer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            )?;
            std::fs::write(root.join("marker"), "external consumer marker")?;
            let metadata = serde_json::json!({
                "workspace_root": root,
                "workspace_members": ["consumer 0.1.0"],
                "packages": [{"id": "consumer 0.1.0", "name": "consumer", "manifest_path": package.join("Cargo.toml")}],
            });
            let metadata_path = root.join("metadata.json");
            std::fs::write(&metadata_path, serde_json::to_vec(&metadata).map_err(io::Error::other)?)?;
            let output = std::process::Command::new(std::env::current_exe()?)
                .args(["--exact", "paths::tests::external_consumer_context", "--nocapture"])
                .env("PN_TEST_EXTERNAL_CHILD", "1")
                .env("PN_TEST_WORKSPACE_METADATA", metadata_path)
                .env("CARGO_MANIFEST_DIR", package)
                .env("CARGO_PKG_NAME", "consumer")
                .output()?;
            if !output.status.success() {
                return Err(io::Error::other(format!(
                    "external consumer context: {}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                )));
            }
            Ok(())
        })();
        std::fs::remove_dir_all(root)?;
        result
    }

    fn runtime_control_child(case: &str) -> io::Result<()> {
        let request = match case {
            "absolute-request" => RuntimePath::Workspace("/outside"),
            "nonexistent-suffix" => RuntimePath::Workspace("missing/leaf"),
            "contained-symlink" => RuntimePath::Workspace("alias/leaf"),
            "outside-symlink" => RuntimePath::Workspace("escape/leaf"),
            "empty-target" => RuntimePath::Executable(""),
            "absent-target" | "relative-target" | "missing-target" | "valid-external-target" => RuntimePath::Executable("helper"),
            _ => RuntimePath::Workspace(""),
        };
        let result = runtime_path(request);
        if matches!(case, "nonexistent-suffix" | "contained-symlink" | "valid-external-target") {
            let path = result?;
            if case == "valid-external-target" {
                assert_eq!(
                    path,
                    PathBuf::from(std::env::var("CARGO_BIN_EXE_helper").map_err(io::Error::other)?)
                );
            } else {
                assert!(path.starts_with(std::env::var("PN_TESTKIT_CONTROL_ROOT").map_err(io::Error::other)?));
            }
            return Ok(());
        }
        let expected = match case {
            "package-absent" => "CARGO_MANIFEST_DIR absent",
            "package-relative" => "CARGO_MANIFEST_DIR is not absolute",
            "metadata-relative" => "PN_TEST_WORKSPACE_METADATA is not absolute",
            "metadata-malformed" => "metadata JSON",
            "package-name" | "package-dir" => "do not select one metadata package",
            "nonmember" => "is not a workspace member",
            "outside-member" => "outside the metadata workspace",
            "absolute-request" => "escapes its selected root",
            "outside-symlink" => "resolves outside",
            "empty-target" => "invalid binary target name",
            "absent-target" => "CARGO_BIN_EXE_helper absent",
            "relative-target" | "missing-target" => "not an absolute existing file",
            _ => return Err(refusal(format!("unknown runtime control {case}"))),
        };
        let error = result.err().ok_or_else(|| refusal(format!("{case} accepted")))?;
        assert!(error.to_string().contains(expected), "{case}: {error}");
        Ok(())
    }

    fn run_context_case(case: &str, scratch: &Path, root: &Path, package: &Path, outside: &Path) -> io::Result<()> {
        let chosen = if case == "outside-member" { outside } else { package };
        let metadata = serde_json::json!({
            "workspace_root": root,
            "workspace_members": if case == "nonmember" { Vec::<&str>::new() } else { vec!["consumer 0.1.0"] },
            "packages": [{"id": "consumer 0.1.0", "name": "consumer", "manifest_path": chosen.join("Cargo.toml")}],
        });
        let metadata_path = scratch.join("metadata.json");
        std::fs::write(
            &metadata_path,
            if case == "metadata-malformed" {
                b"{".to_vec()
            } else {
                serde_json::to_vec(&metadata).map_err(io::Error::other)?
            },
        )?;
        let selected = if case == "package-dir" { root } else { chosen };
        let mut command = std::process::Command::new(std::env::current_exe()?);
        command
            .args(["--exact", "paths::tests::runtime_context_controls", "--nocapture"])
            .env("PN_TESTKIT_CONTEXT_CHILD", case)
            .env("PN_TESTKIT_CONTROL_ROOT", root)
            .env(
                "PN_TEST_WORKSPACE_METADATA",
                if case == "metadata-relative" {
                    PathBuf::from("metadata.json")
                } else {
                    metadata_path
                },
            )
            .env("CARGO_MANIFEST_DIR", selected)
            .env("CARGO_PKG_NAME", if case == "package-name" { "unknown" } else { "consumer" })
            .env_remove("CARGO_BIN_EXE_helper");
        match case {
            "package-absent" => {
                command.env_remove("CARGO_MANIFEST_DIR");
            }
            "package-relative" => {
                command.env("CARGO_MANIFEST_DIR", "members/consumer");
            }
            "relative-target" => {
                command.env("CARGO_BIN_EXE_helper", "tool");
            }
            "missing-target" => {
                command.env("CARGO_BIN_EXE_helper", "/output/missing-executable");
            }
            "valid-external-target" => {
                command.env("CARGO_BIN_EXE_helper", scratch.join("external-tool"));
            }
            _ => {}
        }
        let output = command.output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "runtime control {case}: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )));
        }
        Ok(())
    }

    /// Claim: Runner metadata, member selection, contained paths and binary targets either resolve within their stated bounds or refuse with a specific cause.
    /// ´claim:testkit:runtime-context-controls´
    /// ´test:unit:runtime-context-controls´
    #[test]
    fn runtime_context_controls() -> io::Result<()> {
        if let Ok(case) = std::env::var("PN_TESTKIT_CONTEXT_CHILD") {
            return runtime_control_child(&case);
        }
        let scratch = scratch_dir("context-controls");
        let root = scratch.join("workspace");
        let package = root.join("members/consumer");
        let outside = scratch.join("outside-member");
        std::fs::create_dir_all(&package)?;
        std::fs::create_dir_all(&outside)?;
        std::fs::create_dir_all(root.join("inside"))?;
        let result = (|| {
            for directory in [&root, &package, &outside] {
                std::fs::write(directory.join("Cargo.toml"), "[workspace]\n")?;
            }
            std::fs::write(scratch.join("external-tool"), "tool")?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(root.join("inside"), root.join("alias"))?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(&outside, root.join("escape"))?;
            let forced = std::env::var("PN_TESTKIT_CONTROL_FORCE_FAILURE").ok();
            for case in [
                "package-absent",
                "package-relative",
                "metadata-relative",
                "metadata-malformed",
                "package-name",
                "package-dir",
                "nonmember",
                "outside-member",
                "absolute-request",
                "nonexistent-suffix",
                "contained-symlink",
                "outside-symlink",
                "empty-target",
                "absent-target",
                "relative-target",
                "missing-target",
                "valid-external-target",
            ] {
                if forced.as_deref().is_some_and(|wanted| wanted != case) {
                    continue;
                }
                run_context_case(case, &scratch, &root, &package, &outside)?;
                if forced.as_deref() == Some(case) {
                    return Err(refusal(format!("{case} resolves outside as expected")));
                }
            }
            Ok(())
        })();
        std::fs::remove_dir_all(scratch)?;
        result
    }
}
