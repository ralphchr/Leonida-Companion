//! The rollback script must work on its own, for the day the app does not start.
use leonida_core::{
    backup::{apply, env_get, Change},
    storage, Env,
};
use std::{fs, process::Command};

#[test]
fn the_script_undoes_settings_variables_and_moved_folders() {
    let d = tempfile::tempdir().unwrap();
    let env = Env::sandbox(d.path());
    let cfg = d.path().join("it's a [config].json");
    let made = d.path().join("new.ini");
    let old = "{\n  \"launch\": { \"cardBudget\": 4500 }\n}";
    fs::write(&cfg, old).unwrap();

    let run = |id: &str| {
        let dir = env.home.join("backups").join(id);
        let out = Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(dir.join("rollback.ps1"))
            .args(["-EnvKey", &env.env_key, "-Yes"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    };

    let set = |value: i32| Change::Json { file: cfg.clone(), path: vec!["launch".into(), "cardBudget".into()], value: value.into() };
    let m = apply(
        &env,
        "test",
        &[
            set(0),
            Change::Ini { file: made.clone(), section: "picture".into(), key: "reflex".into(), value: Some("on".into()) },
            Change::Env { name: "LARP_TEST".into(), value: Some("1".into()) },
        ],
    )
    .unwrap()
    .unwrap();
    assert!(fs::read_to_string(&cfg).unwrap() != old && made.exists());
    assert_eq!(env_get(&env, "LARP_TEST").as_deref(), Some("1"));
    run(&m.id);
    assert_eq!(fs::read_to_string(&cfg).unwrap(), old);
    assert!(!made.exists() && env_get(&env, "LARP_TEST").is_none());

    let (from, to) = (d.path().join("cache"), d.path().join("moved"));
    fs::create_dir(&from).unwrap();
    fs::write(from.join("shader.bin"), "abc").unwrap();
    storage::relocate(&env, "cache", &from, &to, &[], &[set(1)], &|_, _| {}).unwrap();
    assert!(!from.exists() && to.join("shader.bin").exists());
    run(&leonida_core::backup::list(&env)[0].id);
    assert_eq!(fs::read_to_string(from.join("shader.bin")).unwrap(), "abc");
    assert_eq!(fs::read_to_string(&cfg).unwrap(), old);
    // The script never deletes the moved copy.
    assert!(to.exists());
}
