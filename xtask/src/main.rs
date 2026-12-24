use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

mod update;

const SCENES: [&str; 15] = [
    "keys",
    "live-test",
    "key-search",
    "fn-layer",
    "lighting",
    "per-key",
    "profile",
    "profile-menu",
    "settings",
    "update-ready",
    "unchecked",
    "searching",
    "lost",
    "unavailable",
    "not-allowed",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = root();
    let outcome = match args.first().map(String::as_str) {
        Some("verify") => verify(&root),
        Some("comments") => comments(&root),
        Some("setup") => setup(&root),
        Some("snap") => snap(&root),
        Some("bundle") => bundle(&root),
        Some("release") => release(&root),
        Some("update-key") => match args.get(1) {
            Some(out) => update::new_key(&root, Path::new(out)),
            None => Err("usage: cargo xtask update-key <file for the secret key>".to_owned()),
        },
        _ => Err(
            "usage: cargo xtask <verify | comments | setup | snap | bundle | release | update-key <file>>"
                .to_owned(),
        ),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("xtask: {problem}");
            ExitCode::FAILURE
        }
    }
}

fn root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().map_or(manifest.clone(), Path::to_path_buf)
}

const SECRET_ENV: [&str; 4] = [
    update::KEY_ENV,
    "ECLIPSE_NOTARY_KEY",
    "ECLIPSE_NOTARY_KEY_ID",
    "ECLIPSE_NOTARY_ISSUER",
];

fn cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    eprintln!("xtask: cargo {}", args.join(" "));
    let mut command = Command::new(env!("CARGO"));
    for secret in SECRET_ENV {
        command.env_remove(secret);
    }
    let status = command
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|e| format!("could not run cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo {} failed", args.join(" ")))
    }
}

fn verify(root: &Path) -> Result<(), String> {
    cargo(root, &["fmt", "--all", "--check"])?;
    comments(root)?;
    cargo(
        root,
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    cargo(root, &["test", "--workspace", "--locked"])
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() && name != "target" && name != ".git" && name != ".repos" {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn comment_problem(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("//") && !trimmed.starts_with("// VENDOR:") && !trimmed.starts_with("// SAFETY:")
}

fn comments(root: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    rust_files(root, &mut files);
    let mut problems = Vec::new();
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for (i, line) in text.lines().enumerate() {
            if comment_problem(line) {
                let shown = file.strip_prefix(root).unwrap_or(&file).display().to_string();
                problems.push(format!("{shown}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    Err(format!(
        "code keeps no prose comments, only `// VENDOR:` notes (docs/internals/system/adr/0004):\n{}",
        problems.join("\n")
    ))
}

fn setup(root: &Path) -> Result<(), String> {
    let git = output("git", &["-C", text(root)?, "rev-parse", "--git-common-dir"])?;
    let hooks = root.join(git.trim()).join("hooks");
    std::fs::create_dir_all(&hooks).map_err(|e| e.to_string())?;
    write_hook(
        &hooks.join("commit-msg"),
        "node scripts/conventional-commit.mjs \"$1\"\n",
    )?;
    write_hook(&hooks.join("pre-push"), "cargo xtask verify\n")?;
    eprintln!("xtask: installed the commit-msg and pre-push hooks");
    Ok(())
}

fn write_hook(path: &Path, body: &str) -> Result<(), String> {
    let script = format!("#!/bin/sh\nset -e\ncd \"$(git rev-parse --show-toplevel)\"\n{body}");
    std::fs::write(path, script).map_err(|e| format!("{}: {e}", path.display()))?;
    make_executable(path)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
fn make_executable(_: &Path) -> Result<(), String> {
    Ok(())
}

fn snap(root: &Path) -> Result<(), String> {
    let out = root.join("target").join("snaps");
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for scene in SCENES {
        let file = out.join(format!("{scene}.png"));
        let file = file.to_string_lossy();
        cargo(
            root,
            &[
                "run", "-q", "-p", "eclipse", "--", "--snap", &file, "--scene", scene,
            ],
        )?;
    }
    eprintln!("xtask: pictures in {}", out.display());
    Ok(())
}

const APP_ID: &str = "dev.eclipse-panel.app";

fn info_plist(version: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleIdentifier</key><string>{APP_ID}</string>
    <key>CFBundleName</key><string>Eclipse</string>
    <key>CFBundleDisplayName</key><string>Eclipse</string>
    <key>CFBundleExecutable</key><string>eclipse</string>
    <key>CFBundleIconFile</key><string>Eclipse</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>{version}</string>
    <key>CFBundleVersion</key><string>{version}</string>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
"#
    )
}

fn agent_plist() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>{APP_ID}.agent</string>
    <key>BundleProgram</key><string>Contents/MacOS/eclipse</string>
    <key>ProgramArguments</key>
    <array>
        <string>Contents/MacOS/eclipse</string>
        <string>--background</string>
    </array>
    <key>AssociatedBundleIdentifiers</key><string>{APP_ID}</string>
    <key>RunAtLoad</key><true/>
</dict>
</plist>
"#
    )
}

fn macos_only(task: &str) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        Ok(())
    } else {
        Err(format!(
            "{task} builds a macOS .app; on Windows run target/release/eclipse"
        ))
    }
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    eprintln!("xtask: {program} {}", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("could not run {program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} {} failed", args.join(" ")))
    }
}

fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("could not run {program}: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if out.status.success() {
        Ok(text)
    } else {
        Err(format!("{program} {} failed:\n{text}", args.join(" ")))
    }
}

fn text(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("{} is not valid UTF-8", path.display()))
}

fn assemble(root: &Path, binary: &Path) -> Result<PathBuf, String> {
    let app = root.join("target").join("bundle").join("Eclipse.app");
    let contents = app.join("Contents");
    if app.exists() {
        std::fs::remove_dir_all(&app).map_err(|e| e.to_string())?;
    }
    let write = |path: PathBuf, text: String| -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    };
    write(contents.join("Info.plist"), info_plist(env!("CARGO_PKG_VERSION")))?;
    write(
        contents
            .join("Library/LaunchAgents")
            .join(format!("{APP_ID}.agent.plist")),
        agent_plist(),
    )?;
    std::fs::create_dir_all(contents.join("MacOS")).map_err(|e| e.to_string())?;
    std::fs::copy(binary, contents.join("MacOS").join("eclipse")).map_err(|e| e.to_string())?;
    app_icon(root, &contents.join("Resources"))?;
    Ok(app)
}

const ICON_SIZES: [u32; 5] = [16, 32, 128, 256, 512];

fn app_icon(root: &Path, resources: &Path) -> Result<(), String> {
    let source = root.join("apps/eclipse/assets/icon.png");
    let iconset = root.join("target/bundle/Eclipse.iconset");
    if iconset.exists() {
        std::fs::remove_dir_all(&iconset).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&iconset).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(resources).map_err(|e| e.to_string())?;
    for size in ICON_SIZES {
        for (scale, suffix) in [(1, ""), (2, "@2x")] {
            let file = iconset.join(format!("icon_{size}x{size}{suffix}.png"));
            let px = (size * scale).to_string();
            output("sips", &["-z", &px, &px, text(&source)?, "--out", text(&file)?])?;
        }
    }
    run(
        "iconutil",
        &[
            "-c",
            "icns",
            text(&iconset)?,
            "-o",
            text(&resources.join("Eclipse.icns"))?,
        ],
    )
}

const LINUX_FILES: [(&str, &str); 6] = [
    (
        "apps/eclipse/linux/dev.eclipse-panel.app.desktop",
        "usr/share/applications/dev.eclipse-panel.app.desktop",
    ),
    (
        "apps/eclipse/linux/dev.eclipse-panel.app-symbolic.svg",
        "usr/share/icons/hicolor/symbolic/apps/dev.eclipse-panel.app-symbolic.svg",
    ),
    (
        "docs/user/icon.png",
        "usr/share/icons/hicolor/256x256/apps/dev.eclipse-panel.app.png",
    ),
    (
        "apps/eclipse/linux/70-eclipse.rules",
        "usr/lib/udev/rules.d/70-eclipse.rules",
    ),
    ("LICENSE", "usr/share/licenses/eclipse-panel/LICENSE"),
    (
        "apps/eclipse/assets/fonts/OFL.txt",
        "usr/share/licenses/eclipse-panel/OFL.txt",
    ),
];

fn linux_bundle(root: &Path) -> Result<(), String> {
    let bundle = root.join("target").join("bundle");
    let tree = bundle.join("eclipse-panel");
    if tree.exists() {
        std::fs::remove_dir_all(&tree).map_err(|e| format!("{}: {e}", tree.display()))?;
    }
    let program = ("target/release/eclipse", "usr/bin/eclipse-panel");
    for (from, to) in std::iter::once(program).chain(LINUX_FILES) {
        let (from, to) = (root.join(from), tree.join(to));
        if let Some(folder) = to.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        }
        std::fs::copy(&from, &to).map_err(|e| format!("{}: {e}", from.display()))?;
    }
    let archive = bundle.join(format!(
        "eclipse-panel-{}-linux-{}.tar.gz",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH
    ));
    run(
        "tar",
        &[
            "--owner=0",
            "--group=0",
            "-czf",
            text(&archive)?,
            "-C",
            text(&tree)?,
            "usr",
        ],
    )?;
    eprintln!("xtask: {} and {}", tree.display(), archive.display());
    Ok(())
}

fn bundle(root: &Path) -> Result<(), String> {
    if cfg!(target_os = "linux") {
        cargo(root, &["build", "--release", "--locked", "-p", "eclipse"])?;
        return linux_bundle(root);
    }
    macos_only("bundle")?;
    cargo(root, &["build", "--release", "--locked", "-p", "eclipse"])?;
    let app = assemble(root, &root.join("target/release/eclipse"))?;
    run("codesign", &["--force", "--sign", "-", text(&app)?])?;
    eprintln!(
        "xtask: {} (move it to /Applications before turning on Open at login)",
        app.display()
    );
    Ok(())
}

const MAC_TARGETS: [&str; 2] = ["aarch64-apple-darwin", "x86_64-apple-darwin"];

const NOTARY_PROFILE: &str = "eclipse-notary";

fn developer_ids(listing: &str) -> Vec<String> {
    let mut found: Vec<String> = listing
        .lines()
        .filter_map(|line| {
            let start = line.find("\"Developer ID Application: ")?;
            let name = &line[start + 1..];
            Some(name[..name.find('"')?].to_owned())
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

fn signing_identity() -> Result<String, String> {
    if let Ok(identity) = std::env::var("ECLIPSE_SIGN_IDENTITY") {
        return Ok(identity);
    }
    let listing = output("security", &["find-identity", "-v", "-p", "codesigning"])?;
    let mut found = developer_ids(&listing);
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => Err(
            "no \"Developer ID Application\" certificate in the keychain; docs/operations/release.md says how to get one"
                .to_owned(),
        ),
        _ => Err(format!(
            "several Developer ID certificates; pick one with ECLIPSE_SIGN_IDENTITY:\n{}",
            found.join("\n")
        )),
    }
}

fn notary_auth() -> Vec<String> {
    let key = [
        "ECLIPSE_NOTARY_KEY",
        "ECLIPSE_NOTARY_KEY_ID",
        "ECLIPSE_NOTARY_ISSUER",
    ]
    .map(|name| std::env::var(name).ok());
    if let [Some(key), Some(id), Some(issuer)] = key {
        return vec![
            "--key".into(),
            key,
            "--key-id".into(),
            id,
            "--issuer".into(),
            issuer,
        ];
    }
    let profile = std::env::var("ECLIPSE_NOTARY_PROFILE").unwrap_or_else(|_| NOTARY_PROFILE.to_owned());
    vec!["--keychain-profile".into(), profile]
}

fn json_field<'a>(json: &'a str, field: &str) -> Option<&'a str> {
    let key = format!("\"{field}\":\"");
    let rest = &json[json.find(&key)? + key.len()..];
    Some(&rest[..rest.find('"')?])
}

fn universal_binary(root: &Path) -> Result<PathBuf, String> {
    let installed = output("rustup", &["target", "list", "--installed"])?;
    for target in MAC_TARGETS {
        if !installed.lines().any(|line| line.trim() == target) {
            return Err(format!("missing Rust target; run `rustup target add {target}`"));
        }
        cargo(
            root,
            &[
                "build",
                "--release",
                "--locked",
                "-p",
                "eclipse",
                "--target",
                target,
            ],
        )?;
    }
    let universal = root.join("target").join("bundle").join("eclipse");
    std::fs::create_dir_all(root.join("target").join("bundle")).map_err(|e| e.to_string())?;
    let slices: Vec<PathBuf> = MAC_TARGETS
        .iter()
        .map(|target| root.join("target").join(target).join("release").join("eclipse"))
        .collect();
    let mut args = vec!["-create", "-output", text(&universal)?];
    for slice in &slices {
        args.push(text(slice)?);
    }
    run("lipo", &args)?;
    Ok(universal)
}

fn image_size(du: &str) -> Option<String> {
    let used: u64 = du.split_whitespace().next()?.parse().ok()?;
    Some(format!("{}k", used * 3 / 2 + 20 * 1024))
}

fn disk_image(root: &Path, app: &Path, version: &str) -> Result<PathBuf, String> {
    let bundle = root.join("target").join("bundle");
    let staging = bundle.join("dmg");
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    run("ditto", &[text(app)?, text(&staging.join("Eclipse.app"))?])?;
    run(
        "ln",
        &["-s", "/Applications", text(&staging.join("Applications"))?],
    )?;
    let dmg = bundle.join(format!("Eclipse-{version}.dmg"));
    let used = output("du", &["-sk", text(&staging)?])?;
    let size =
        image_size(&used).ok_or_else(|| format!("could not read the size of the image from du: {used}"))?;
    run(
        "hdiutil",
        &[
            "create",
            "-volname",
            "Eclipse",
            "-srcfolder",
            text(&staging)?,
            "-size",
            &size,
            "-ov",
            "-format",
            "UDZO",
            text(&dmg)?,
        ],
    )?;
    Ok(dmg)
}

fn notarize(dmg: &Path) -> Result<(), String> {
    let auth = notary_auth();
    let mut args = vec![
        "notarytool",
        "submit",
        text(dmg)?,
        "--wait",
        "--output-format",
        "json",
    ];
    args.extend(auth.iter().map(String::as_str));
    eprintln!(
        "xtask: xcrun notarytool submit {} --wait (takes a few minutes)",
        dmg.display()
    );
    let reply = output("xcrun", &args)?;
    if json_field(&reply, "status") == Some("Accepted") {
        return Ok(());
    }
    let id = json_field(&reply, "id").unwrap_or("<submission id>");
    Err(format!(
        "Apple did not accept the notarization:\n{reply}\nThe reasons: xcrun notarytool log {id} {}",
        auth.join(" ")
    ))
}

fn archive(app: &Path, version: &str) -> Result<PathBuf, String> {
    let zip = app.with_file_name(format!("Eclipse-{version}.zip"));
    if zip.exists() {
        std::fs::remove_file(&zip).map_err(|e| e.to_string())?;
    }
    run("ditto", &["-c", "-k", "--keepParent", text(app)?, text(&zip)?])?;
    Ok(zip)
}

fn release_url(version: &str, file: &Path) -> Result<String, String> {
    let name = file
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("{} has no file name", file.display()))?;
    Ok(format!(
        "{}/releases/download/v{version}/{name}",
        env!("CARGO_PKG_REPOSITORY")
    ))
}

fn release(root: &Path) -> Result<(), String> {
    macos_only("release")?;
    let identity = signing_identity()?;
    let update_key = update::signing_key(root)?;
    let version = env!("CARGO_PKG_VERSION");
    let binary = universal_binary(root)?;
    let app = assemble(root, &binary)?;
    run(
        "codesign",
        &[
            "--force",
            "--options",
            "runtime",
            "--timestamp",
            "--sign",
            &identity,
            text(&app)?,
        ],
    )?;
    run("codesign", &["--verify", "--strict", "--verbose=2", text(&app)?])?;
    notarize(&archive(&app, version)?)?;
    run("xcrun", &["stapler", "staple", text(&app)?])?;
    run(
        "spctl",
        &["--assess", "--type", "execute", "--verbose", text(&app)?],
    )?;
    let zip = archive(&app, version)?;
    let dmg = disk_image(root, &app, version)?;
    run(
        "codesign",
        &["--force", "--timestamp", "--sign", &identity, text(&dmg)?],
    )?;
    notarize(&dmg)?;
    run("xcrun", &["stapler", "staple", text(&dmg)?])?;
    run(
        "spctl",
        &[
            "--assess",
            "--type",
            "open",
            "--context",
            "context:primary-signature",
            "--verbose",
            text(&dmg)?,
        ],
    )?;
    let sum = output("shasum", &["-a", "256", text(&dmg)?])?;
    let hash = sum.split_whitespace().next().unwrap_or_default();
    let name = format!("Eclipse-{version}.dmg");
    let checksum = dmg.with_file_name(format!("{name}.sha256"));
    std::fs::write(&checksum, format!("{hash}  {name}\n")).map_err(|e| e.to_string())?;
    let manifest = update::manifest(
        version,
        &update::Asset {
            path: &zip,
            url: release_url(version, &zip)?,
        },
        &update::Asset {
            path: &dmg,
            url: release_url(version, &dmg)?,
        },
        &update_key,
    )?;
    let latest = dmg.with_file_name("latest.json");
    std::fs::write(&latest, manifest).map_err(|e| e.to_string())?;
    eprintln!(
        "xtask: {} and {} signed by {identity}, notarized and stapled; {} signed for the updater",
        dmg.display(),
        zip.display(),
        latest.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_vendor_and_safety_notes_pass_the_comment_check() {
        assert!(comment_problem("    // explains the loop"));
        assert!(comment_problem("/// doc comment"));
        assert!(!comment_problem(
            "    // VENDOR: hidapi on macOS returns the report id twice"
        ));
        assert!(!comment_problem("let url = \"https://example.com\";"));
    }

    #[test]
    fn only_developer_id_certificates_sign_a_release() {
        let listing = r#"  1) AD51 "Apple Development: someone@example.com (9DV786RAH2)"
  2) 0F3C "Developer ID Application: Patryk Sztuczka (6AH2X3Z6Q4)"
     2 valid identities found"#;
        assert_eq!(
            developer_ids(listing),
            ["Developer ID Application: Patryk Sztuczka (6AH2X3Z6Q4)"]
        );
        assert!(developer_ids("     0 valid identities found").is_empty());
    }

    #[test]
    fn a_disk_image_leaves_room_beyond_what_du_counts() {
        assert_eq!(image_size("10240\t/tmp/dmg\n").as_deref(), Some("35840k"));
        assert_eq!(image_size("du: /tmp/dmg: No such file"), None);
    }

    #[test]
    fn a_notarization_reply_gives_its_status_and_id() {
        let reply = r#"{"id":"2efe2717-52ef-43a5-96dc-0797e4ca1041","message":"Processing complete","status":"Invalid"}"#;
        assert_eq!(json_field(reply, "status"), Some("Invalid"));
        assert_eq!(
            json_field(reply, "id"),
            Some("2efe2717-52ef-43a5-96dc-0797e4ca1041")
        );
        assert_eq!(json_field(reply, "missing"), None);
    }
}
