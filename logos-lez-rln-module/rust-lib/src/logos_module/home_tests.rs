//! The configuration and the wallet home (DECISIONS G542). Files in the test's own temporary
//! directory.

use super::*;
use crate::wallet::{self, Binding, EnvView, Plan, Source};
use serde_json::{json, Value};
use std::os::unix::fs::symlink;

const URL: &str = "http://127.0.0.1:3040";

fn config(url: Option<&str>, network: Option<&str>) -> Configuration {
    Configuration {
        log: None,
        network: network.map(|n| BoundedText::new(n).unwrap()),
        sequencer_url: url.map(|u| BoundedText::new(u).unwrap()),
    }
}

fn settings(url: Option<&str>, network: Option<&str>) -> Settings {
    settings_of(&config(url, network)).unwrap()
}

/// A fresh state directory, removed on drop.
struct StateDir(PathBuf);

impl StateDir {
    fn new(name: &str) -> Self {
        let d = std::env::temp_dir().join(format!("lez-rln-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir(&d).unwrap();
        fs::set_permissions(&d, fs::Permissions::from_mode(0o700)).unwrap();
        StateDir(d)
    }

    fn home(&self) -> PathBuf {
        self.0.join("wallet-home")
    }

    fn prepare(&self, s: &Settings) -> Result<String, String> {
        prepare_home(self.0.to_str().unwrap(), s)
    }
}

impl Drop for StateDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().mode() & 0o777
}

fn json_in(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// The home's files, each with its bytes.
fn contents(home: &Path) -> BTreeMap<String, Vec<u8>> {
    let files = fs::read_dir(home).unwrap().map(|e| e.unwrap());
    files.map(|e| (e.file_name().into_string().unwrap(), fs::read(e.path()).unwrap())).collect()
}

#[test]
fn the_configuration_is_read_or_refused() {
    let s = settings(None, None);
    assert!(s.sequencer_url.is_none() && s.network.is_none() && s.log_level == LogLevel::Warn);
    let s = settings(Some("https://zone.example/rpc"), Some("lez-devnet_1"));
    assert_eq!(s.sequencer_url.as_deref(), Some("https://zone.example/rpc"));
    assert_eq!(s.network.as_deref(), Some("lez-devnet_1"));

    for url in ["ftp://x.example", "https://", "127.0.0.1:3040", "http://a b", "http://a\"b"] {
        assert!(settings_of(&config(Some(url), None)).is_err(), "{url}");
    }
    // A network names the network of a sequencer, as a lowercase CAIP-2 reference.
    assert!(settings_of(&config(None, Some("devnet"))).is_err());
    for network in ["Devnet", "dev net", "a/b"] {
        assert!(settings_of(&config(Some(URL), Some(network))).is_err(), "{network}");
    }
}

#[test]
fn every_log_level_maps_to_its_own() {
    let arms = [
        ConfigLogLevel::Arm0,
        ConfigLogLevel::Arm1,
        ConfigLogLevel::Arm2,
        ConfigLogLevel::Arm3,
        ConfigLogLevel::Arm4,
        ConfigLogLevel::Arm5,
        ConfigLogLevel::Arm6,
        ConfigLogLevel::Arm7,
    ];
    for arm in arms {
        let mut name = Vec::new();
        sdk::cbor::write_text(&mut name, LogLevel::from_config(&arm).as_str());
        assert_eq!(sdk::typed::to_cbor(&arm), name);
    }
}

/// [L11] The crate's five variables, each refused when it is not blank.
#[test]
fn a_crate_variable_in_the_environment_is_seen() {
    for name in CRATE_ENV {
        assert_eq!(crate_env_set(), None);
        std::env::set_var(name, "  ");
        assert_eq!(crate_env_set(), None);
        std::env::set_var(name, "x");
        assert_eq!(crate_env_set(), Some(name));
        std::env::remove_var(name);
    }
}

#[test]
fn a_fresh_home_is_private_and_names_its_sequencer_and_network() {
    let d = StateDir::new("fresh");
    let home = d.prepare(&settings(Some(URL), Some("devnet"))).unwrap();
    assert_eq!(Path::new(&home), d.home());
    let (cfg, marker) = (d.home().join("wallet_config.json"), d.home().join("network.json"));
    assert_eq!((mode(&d.home()), mode(&cfg), mode(&marker)), (0o700, 0o600, 0o600));
    assert_eq!(json_in(&cfg)["gas_limit"], 10_000_000);
    assert_eq!(sequencer_of(&json_in(&cfg)), URL);
    assert_eq!(json_in(&marker), json!({ "network": "devnet", "source": "env" }));
    assert_eq!(contents(&d.home()).len(), 2, "a temporary file is left");
}

/// [G542, amended 2026-11-27] Ours is JSON-equal to what the crate provisions for the same
/// settings.
#[test]
fn the_home_is_the_one_the_crate_provisions_itself() {
    for network in [Some("devnet"), None] {
        let ours = StateDir::new("our-home");
        ours.prepare(&settings(Some(URL), network)).unwrap();

        let theirs = StateDir::new("crate-home");
        let make_env = || EnvView {
            sequencer: URL.to_owned(),
            network: network.unwrap_or_default().to_owned(),
        };
        let Plan::Provision { sequencer, binding } = wallet::plan_home(&theirs.home(), make_env())
        else {
            panic!("the crate provisions no home");
        };
        wallet::provision_home(&theirs.home(), &sequencer, &binding).unwrap();

        let files = |d: &StateDir| -> BTreeMap<String, Value> {
            let parsed = |b: Vec<u8>| serde_json::from_slice(&b).unwrap();
            contents(&d.home()).into_iter().map(|(name, b)| (name, parsed(b))).collect()
        };
        assert_eq!(files(&ours), files(&theirs));

        // The crate adopts ours, under the same binding.
        let binding = match network {
            Some(n) => Binding::Recorded { network: n.to_owned(), source: Source::Env },
            None => Binding::Operator,
        };
        assert_eq!(wallet::plan_home(&ours.home(), make_env()), Plan::Adopt(binding));
    }
}

#[test]
fn a_second_start_adopts_the_home_and_writes_nothing() {
    let d = StateDir::new("again");
    let s = settings(Some(URL), Some("devnet"));
    let home = d.prepare(&s).unwrap();
    let before = contents(&d.home());
    assert_eq!(d.prepare(&s).unwrap(), home);
    assert_eq!(contents(&d.home()), before);
}

#[test]
fn a_home_is_never_re_pointed_and_is_left_as_it_was() {
    let d = StateDir::new("repoint");
    d.prepare(&settings(Some(URL), Some("devnet"))).unwrap();
    let before = contents(&d.home());
    for other in [
        settings(Some("http://127.0.0.1:9"), None),
        settings(Some("http://127.0.0.1:9"), Some("devnet")),
        settings(Some(URL), Some("testnet")),
    ] {
        assert!(d.prepare(&other).is_err());
        assert_eq!(contents(&d.home()), before);
    }
}

#[test]
fn an_operators_home_in_another_shape_is_read_for_its_sequencer() {
    for doc in [
        json!({ "sequencer_addr": URL }),
        json!({ "sequencers": [{ "sequencer_addr": URL }] }),
        json!({ "sequencer": { "sequencer_addr": URL }, "sequencer_addr": "http://old" }),
    ] {
        let d = StateDir::new("operator");
        fs::create_dir(d.home()).unwrap();
        fs::write(d.home().join("wallet_config.json"), doc.to_string()).unwrap();
        let before = contents(&d.home());
        d.prepare(&settings(Some(URL), None)).unwrap();
        assert!(d.prepare(&settings(Some("http://127.0.0.1:9"), None)).is_err());
        assert_eq!(contents(&d.home()), before);
    }
}

#[test]
fn nothing_configured_makes_the_home_and_no_file() {
    let d = StateDir::new("unconfigured");
    d.prepare(&settings(None, None)).unwrap();
    assert_eq!(mode(&d.home()), 0o700);
    assert!(contents(&d.home()).is_empty());
}

/// [L15] Loose modes are tightened at every start, a link is not followed, and the files the
/// wallet makes later are 0600.
#[test]
fn the_homes_modes_are_tightened_and_later_files_are_private() {
    let d = StateDir::new("modes");
    let (home, outside) = (d.home(), d.0.join("outside"));
    let sub = home.join("sub");
    let (storage, key) = (home.join("storage.json"), sub.join("key"));
    fs::create_dir_all(&sub).unwrap();
    for (file, loose) in [(&storage, 0o644), (&key, 0o640), (&outside, 0o644)] {
        fs::write(file, "{}").unwrap();
        fs::set_permissions(file, fs::Permissions::from_mode(loose)).unwrap();
    }
    for dir in [&home, &sub] {
        fs::set_permissions(dir, fs::Permissions::from_mode(0o755)).unwrap();
    }
    symlink(&outside, home.join("link")).unwrap();

    d.prepare(&settings(None, None)).unwrap();
    assert_eq!((mode(&home), mode(&sub)), (0o700, 0o700));
    assert_eq!((mode(&storage), mode(&key)), (0o600, 0o600));
    assert_eq!(mode(&outside), 0o644);

    let later = home.join("later.json");
    fs::write(&later, "{}").unwrap();
    assert_eq!(mode(&later), 0o600);
}
