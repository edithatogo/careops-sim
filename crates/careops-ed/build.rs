use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const PINNED_RUNTIME_REVISION: &str = "44261eb5cf8275f132f63a3396903d116d701dbe";
// Fingerprint of the runtime inputs at PINNED_RUNTIME_REVISION.
const PINNED_RUNTIME_SOURCE_SHA256: &str =
    "b64b85262d73b92ea3d8d6e63e7db0a15351a89e61825177bfa81071b0ad1d70";

fn files(path: &Path, found: &mut Vec<PathBuf>) {
    let metadata = fs::symlink_metadata(path).expect("model source metadata");
    assert!(
        !metadata.file_type().is_symlink(),
        "model source symlink is unsupported"
    );
    if metadata.is_dir() {
        for entry in fs::read_dir(path).expect("model source directory") {
            files(&entry.expect("model source entry").path(), found);
        }
    } else if path.extension().is_some_and(|e| e == "rs") {
        found.push(path.into());
    }
}
fn hash_source(digest: &mut Sha256, name: &str, content: &[u8]) {
    digest.update((name.len() as u64).to_le_bytes());
    digest.update(name.as_bytes());
    digest.update((content.len() as u64).to_le_bytes());
    digest.update(content);
}

fn hex_digest(digest: Sha256) -> String {
    digest
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.parent().unwrap().parent().unwrap();
    let kairos = root.join("libs/kairos");
    let mut paths = Vec::new();
    for crate_name in ["careops-core", "careops-ed", "careops-ed-cli"] {
        let source = root.join("crates").join(crate_name).join("src");
        println!("cargo:rerun-if-changed={}", source.display());
        files(&source, &mut paths);
        paths.push(root.join("crates").join(crate_name).join("Cargo.toml"));
    }
    // Bind the actual consumed path runtime, also in source-only packages without Git.
    for name in ["types", "rng", "core", "des", "state", "abm"] {
        let runtime = kairos.join("crates").join(format!("kairo-ecs-{name}"));
        println!("cargo:rerun-if-changed={}", runtime.display());
        files(&runtime.join("src"), &mut paths);
        paths.push(runtime.join("Cargo.toml"));
    }
    paths.extend([
        root.join("Cargo.toml"),
        root.join("Cargo.lock"),
        kairos.join("Cargo.toml"),
        manifest.join("build.rs"),
    ]);
    paths.sort();
    let mut digest = Sha256::new();
    digest.update(b"careops.ed.model-build.v1\0");
    let mut runtime_sources = Vec::new();
    for path in paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.strip_prefix(root).unwrap().to_str().unwrap();
        let runtime_name = path.strip_prefix(&kairos).ok();
        if runtime_name.is_some() {
            assert!(
                fs::symlink_metadata(&path)
                    .expect("runtime input metadata")
                    .is_file(),
                "runtime input must be a regular file"
            );
        }
        let content = fs::read(&path).expect("model input bytes");
        hash_source(&mut digest, name, &content);
        if let Some(name) = runtime_name {
            let name = name
                .to_str()
                .expect("UTF-8 runtime input path")
                .replace(std::path::MAIN_SEPARATOR, "/");
            runtime_sources.push((name, content));
        }
    }

    // Retain the runtime fingerprint's portable path order and reuse the bytes read above.
    runtime_sources.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    let mut runtime_digest = Sha256::new();
    runtime_digest.update(b"careops.kairos.runtime-source.v1\0");
    for (name, content) in runtime_sources {
        hash_source(&mut runtime_digest, &name, &content);
    }
    let source_sha256 = hex_digest(runtime_digest);
    let runtime_revision = if source_sha256 == PINNED_RUNTIME_SOURCE_SHA256 {
        PINNED_RUNTIME_REVISION.to_owned()
    } else {
        format!("source-sha256:{source_sha256}")
    };
    println!("cargo:rustc-env=CAREOPS_ED_KAIROS_RUNTIME_REVISION={runtime_revision}");
    println!("cargo:rustc-env=CAREOPS_ED_RUNTIME_SOURCE_SHA256={source_sha256}");
    println!("cargo:rustc-env=CAREOPS_ED_PINNED_RUNTIME_REVISION={PINNED_RUNTIME_REVISION}");

    let rustc = env::var_os("RUSTC").expect("actual Rust compiler");
    let version = Command::new(rustc)
        .arg("-vV")
        .output()
        .expect("Rust compiler readback");
    assert!(version.status.success(), "Rust compiler readback failed");
    digest.update((version.stdout.len() as u64).to_le_bytes());
    digest.update(version.stdout);
    for name in [
        "TARGET",
        "PROFILE",
        "OPT_LEVEL",
        "DEBUG",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_CFG_TARGET_FEATURE",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
        let value = env::var(name).unwrap_or_default();
        digest.update((name.len() as u64).to_le_bytes());
        digest.update(name.as_bytes());
        digest.update((value.len() as u64).to_le_bytes());
        digest.update(value.as_bytes());
    }
    let mut features: Vec<_> = env::vars()
        .filter(|(key, _)| key.starts_with("CARGO_FEATURE_"))
        .collect();
    features.sort();
    for (key, value) in features {
        digest.update((key.len() as u64).to_le_bytes());
        digest.update(key.as_bytes());
        digest.update((value.len() as u64).to_le_bytes());
        digest.update(value.as_bytes());
    }
    let value = hex_digest(digest);
    println!("cargo:rustc-env=CAREOPS_ED_MODEL_CONTRACT_SHA256={value}");
    let compiler = env::var("RUSTC").expect("actual compiler path");
    assert!(
        !compiler.contains(['\n', '\r']),
        "single-line compiler path"
    );
    let output = Command::new(&compiler)
        .arg("--version")
        .output()
        .expect("compiler identity");
    assert!(output.status.success(), "compiler identity command failed");
    let text = String::from_utf8(output.stdout).expect("compiler identity UTF8");
    let identity = text.trim();
    assert!(
        identity.starts_with("rustc ") && !identity.contains(['\n', '\r']),
        "single-line compiler identity"
    );
    println!("cargo:rustc-env=CAREOPS_ED_BUILD_RUSTC={identity}");
    println!("cargo:rustc-env=CAREOPS_ED_BUILD_COMPILER={compiler}");
}
