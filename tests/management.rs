use std::{fs, net::TcpListener, process::Command};
fn run(home: &tempfile::TempDir, args: &[&str], ok: bool) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_kestrel"))
        .arg("--home")
        .arg(home.path())
        .args(args)
        .output()
        .unwrap();
    assert_eq!(output.status.success(), ok, "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}
#[test]
fn custom_profile_roundtrip() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join(".codex/config.toml");
    fs::create_dir(path.parent().unwrap()).unwrap();
    let original = "# my settings\r\nmodel_provider = 'magpie' # default\r\n[model_providers.magpie]\nname='Magpie'\n[mcp_servers.tools]\ncommand='demo'\n[[hooks.stop]]\ncommand='true'";
    fs::write(&path, original).unwrap();
    for _ in 0..2 {
        assert!(run(&home, &["connect", "codex"], true).contains("codex --profile kestrel"))
    }
    let installed = fs::read_to_string(&path).unwrap();
    assert!(installed.starts_with(original));
    assert!(installed.contains("[profiles.kestrel]"));
    fs::write(&path, format!("{installed}# edit")).unwrap();
    run(&home, &["disconnect", "codex"], false);
    fs::write(&path, installed).unwrap();
    run(&home, &["disconnect", "codex"], true);
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    let conflict = format!("{original}\n[profiles.kestrel]\nmodel='other'");
    fs::write(&path, &conflict).unwrap();
    run(&home, &["connect", "codex"], false);
    assert_eq!(fs::read_to_string(path).unwrap(), conflict);
}
#[test]
fn managed_lifecycle() {
    let home = tempfile::tempdir().unwrap();
    let addr = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    run(
        &home,
        &[
            "init",
            "--upstream",
            "http://127.0.0.1:1",
            "--listen",
            &addr,
        ],
        true,
    );
    run(&home, &["up"], true);
    assert!(run(&home, &["up"], true).contains("Already"));
    let status = || {
        serde_json::from_str::<serde_json::Value>(&run(&home, &["status", "--json"], true)).unwrap()
    };
    let data = status();
    assert_eq!(data["running"], true);
    assert_eq!(data["listen"], addr);
    assert!(data["pid"].is_number());
    run(&home, &["down"], true);
    assert_eq!(status()["running"], false);
    assert!(!home.path().join(".config/kestrel/kestrel.pid").exists());
}
