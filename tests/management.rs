use std::{fs, net::TcpListener, process::Command, sync::mpsc, time::Duration};

fn invoke(home: &tempfile::TempDir, args: &[&str], capture: bool, ok: bool) -> String {
    // Exercise std::process::Command::output itself. Its pipe reads must reach
    // EOF while serve is still running, not just when the launcher exits.
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kestrel"));
    cmd.arg("--home").arg(home.path()).args(args);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = if capture {
            cmd.output().map(|o| (o.status, o.stdout, o.stderr))
        } else {
            cmd.status().map(|status| (status, Vec::new(), Vec::new()))
        };
        let _ = tx.send(result);
    });
    let (status, stdout, stderr) = rx
        .recv_timeout(Duration::from_secs(10))
        .unwrap_or_else(|e| panic!("{args:?} (capture={capture}) waiting for exit and EOF: {e}"))
        .unwrap();
    assert_eq!(
        status.success(),
        ok,
        "{args:?}: {}",
        String::from_utf8_lossy(&stderr)
    );
    String::from_utf8(stdout).unwrap()
}

fn run(home: &tempfile::TempDir, args: &[&str], ok: bool) -> String {
    invoke(home, args, true, ok)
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
    let pid_file = home.path().join(".config/kestrel/kestrel.pid");
    assert_eq!(
        fs::read_to_string(&pid_file).unwrap(),
        data["pid"].as_u64().unwrap().to_string()
    );
    run(&home, &["down"], true);
    assert_eq!(status()["running"], false);
    assert!(!pid_file.exists());
    assert!(run(&home, &["down"], true).contains("No managed"));
    // A quick restart must be able to acquire the lifetime lock and port.
    for command in ["up", "status", "down"] {
        invoke(&home, &[command], false, true);
    }
    assert!(!pid_file.exists());
}
