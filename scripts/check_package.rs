//! Verify the Cargo archive against this checkout's current canonical core.
#![forbid(long_running_const_eval)]
mod check_common;
use check_common::{Result, fresh, run};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn check(root: &Path, target: &Path, evidence: &Path) -> Result<()> {
    let core = root
        .parent()
        .ok_or("missing sibling workspace")?
        .join("hibana")
        .canonicalize()?;
    let identity = run(
        Command::new("cargo")
            .args(["+stable", "pkgid", "--offline", "--locked", "-p", "hibana"])
            .current_dir(root),
        &evidence.join("core-source.log"),
    )?;
    let source = identity.trim();
    let canonical_identity = run(
        Command::new("cargo")
            .args([
                "+stable",
                "pkgid",
                "--offline",
                "--locked",
                "--manifest-path",
            ])
            .arg(core.join("Cargo.toml"))
            .current_dir(root),
        &evidence.join("canonical-core-source.log"),
    )?;
    if canonical_identity.trim() != source {
        return Err("package gate must use the current canonical sibling core".into());
    }
    run(
        Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&core),
        &evidence.join("core-git-base.txt"),
    )?;
    run(
        Command::new("git")
            .args(["diff", "--binary", "HEAD"])
            .current_dir(&core),
        &evidence.join("core-source.patch"),
    )?;
    let before = core_inputs(&core, &evidence.join("core-source-before.sha256"))?;
    let path = core.to_str().ok_or("core path is not UTF-8")?;
    if path.chars().any(char::is_control) {
        return Err("core path contains control characters".into());
    }
    let quoted = path.replace('\\', "\\\\").replace('"', "\\\"");
    // Cargo removes path dependencies from the publishable manifest. Its archive
    // verification must still compile the same source, rather than a registry copy.
    let runtime = root
        .parent()
        .ok_or("missing sibling workspace")?
        .join("hibana-runtime")
        .canonicalize()?;
    let macros = runtime.join("macros").canonicalize()?;
    let config = evidence.join("canonical-dependencies.toml");
    let quoted_runtime = runtime
        .to_str()
        .ok_or("non-UTF-8 runtime path")?
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let quoted_macros = macros
        .to_str()
        .ok_or("non-UTF-8 macro path")?
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    fs::write(
        &config,
        format!(
            "[patch.crates-io]\nhibana = {{ path = \"{quoted}\" }}\nhibana-runtime = {{ path = \"{quoted_runtime}\" }}\nhibana-runtime-macros = {{ path = \"{quoted_macros}\" }}\n"
        ),
    )?;
    let config = config.to_str().ok_or("non-UTF-8 package config")?;
    run(
        Command::new("cargo")
            .args([
                "+stable",
                "package",
                "--offline",
                "--locked",
                "--allow-dirty",
                "--config",
                config,
            ])
            .current_dir(root)
            .env("CARGO_BUILD_JOBS", "1")
            .env("CARGO_TARGET_DIR", target),
        &evidence.join("package.log"),
    )?;
    let mut archives = Vec::new();
    for item in fs::read_dir(target.join("package"))? {
        let path = item?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "crate")
        {
            archives.push(path);
        }
    }
    let [archive] = archives.as_slice() else {
        return Err("expected exactly one Cargo archive".into());
    };
    let manifest = target
        .join("package")
        .join(archive.file_stem().ok_or("missing package name")?)
        .join("Cargo.toml");
    let packaged_identity = run(
        Command::new("cargo")
            .args([
                "+stable",
                "pkgid",
                "--offline",
                "--locked",
                "-p",
                "hibana",
                "--manifest-path",
            ])
            .arg(&manifest)
            .args(["--config", config])
            .current_dir(root),
        &evidence.join("packaged-core-source.log"),
    )?;
    if packaged_identity.trim() != source {
        return Err("packaged source selected a different Hibana source".into());
    }
    for name in ["hibana-runtime", "hibana-runtime-macros"] {
        let selected = run(
            Command::new("cargo")
                .args(["+stable", "pkgid", "--offline", "--locked", "-p", name])
                .current_dir(root),
            &evidence.join(format!("{name}-source.log")),
        )?;
        let packed = run(
            Command::new("cargo")
                .args([
                    "+stable",
                    "pkgid",
                    "--offline",
                    "--locked",
                    "-p",
                    name,
                    "--manifest-path",
                ])
                .arg(&manifest)
                .args(["--config", config])
                .current_dir(root),
            &evidence.join(format!("{name}-packaged-source.log")),
        )?;
        if selected != packed {
            return Err(format!("package selected a different {name}").into());
        }
    }
    if core_inputs(&core, &evidence.join("core-source-after.sha256"))? != before {
        return Err("core source changed during package verification".into());
    }
    fs::copy(manifest, evidence.join("packaged-Cargo.toml"))?;
    println!("Cargo archive verified with the checkout's core: {source}");
    Ok(())
}

fn core_inputs(core: &Path, log: &Path) -> Result<String> {
    run(
        Command::new("bash")
            .args([
                "-euo",
                "pipefail",
                "-c",
                "source \"$1\"; hibana_protocol_population_inputs \"$2\"",
                "package-source",
            ])
            .arg(core.join(".github/scripts/lib/protocol_model_inputs.sh"))
            .arg(core),
        log,
    )
}

fn main() -> Result<()> {
    let root = env::current_dir()?.canonicalize()?;
    let mut args = env::args_os().skip(1);
    let evidence = match args.next() {
        Some(path) => {
            let path = PathBuf::from(path);
            fs::create_dir(&path)?;
            path.canonicalize()?
        }
        None => fresh("wasi-package-evidence")?,
    };
    if args.next().is_some() {
        return Err("usage: check-package [NEW_EVIDENCE_DIRECTORY]".into());
    }
    println!("Evidence: {}", evidence.display());
    let target = fresh("wasi-package-target")?;
    let result = check(&root, &target, &evidence);
    let cleanup = fs::remove_dir_all(&target);
    match (result, cleanup) {
        (Ok(()), Ok(())) => {
            println!("Temporary Cargo products removed");
            Ok(())
        }
        (Err(error), Ok(())) => Err(error),
        (Ok(()), Err(error)) => Err(error.into()),
        (Err(error), Err(cleanup)) => {
            Err(format!("{error}; target cleanup also failed: {cleanup}").into())
        }
    }
}
