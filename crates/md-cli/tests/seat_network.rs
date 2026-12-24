//! C8b rows: seating (`md address` / `md descriptor` with `--from-mk1`,
//! `--from-mk1-file`, `--emit md1`) must refuse an mk1 card whose xpub network
//! kind differs from `--network`. Every row runs the public CLI binary.
//! Cards: one keyless md1 policy card, two mk1 key cards minted from tpubs
//! (TEST), and the same two keys minted as mainnet xpubs (MAIN).
use std::process::Command;

const POLICY: &str = "md1pq2tvywztsqrqsuy9p0prnchdq4hp5gmug33dtcpnanndjx";
const TEST: &[&str] = &[
    "mk1qpw6lfzqqsq6458qupeutks2lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqgdv8e7avzjpe5atps4cfpcj6s2kca4q7gqqtqkhwt8yyclw5",
    "mk1qpw6lfzplesunlrnjptll5nqh65de99r8uezm0qrnv8x7mq3tu7rcgtc58kcfymtdkgfdkfztzyakqdlvrkhdmcg3gchvfk6vl67cxca96p3",
    "mk1qpw6lfzzh62zyyks8vy89nm5y6",
    "mk1qp7m9zzqqsq6458quzux3r03lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqgdv8eanas4md2c7u94j8ljjlpjz9mta0sacl8f8960vjj9qs",
    "mk1qp7m9zzp7cf8yshs9snlhuctudr5y66qhkuf27granw7r5vp9plqehm88gr537y0t6xx44ksmgnrccnuf49rvsvyfpmlvutzvfyg6q4w3xp9",
    "mk1qp7m9zzzegkhj7xxfljcfccg4u",
];
const MAIN: &[&str] = &[
    "mk1qpvxz5zqqsq6458qupeutks2lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqfz9jr6avzjpe5atps4cfpcj6s2kca4q7g74httk7yjq5jx9q",
    "mk1qpvxz5zplesunlrnjptll5nqh65de99r8uezm0qrnv8x7mq3tu7rcgtc58kcfymtdkgfdkfztzyakqdlvrkhdmcg3gckz48tht364ezmewxa",
    "mk1qpvxz5zzs49dwuzu0k30lvxtnz",
    "mk1qp9ydqzqqsq6458quzux3r03lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqfz9jrenas4md2c7u94j8ljjlpjz9mta0sej5fxwzd0vzywrp",
    "mk1qp9ydqzp7cf8yshs9snlhuctudr5y66qhkuf27granw7r5vp9plqehm88gr537y0t6xx44ksmgnrccnuf49rvsvyfpmjjjcutcflff0f3ky9",
    "mk1qp9ydqzzrgp3vszgqlatwzzzmc",
];
const KEYED_MD1: &[&str] = &[
    "md1phvarqcqypfds3cf2qqvzrss59uyw0za5zkux3r03zhqj2w4sc2uysufdg9tvw6s0ylesur0zv5snwdvvl3",
    "md1phvarqcx0uwwg90l7jvzl23hy55vlnytduqwdsummvz90nc0pp0zs7mpynddkep9keyfvg5p852294x4mn9",
    "md1phvarqc2wmqxlkpmtkauyg5vdtrmskkgl72tuxgghd0478kzfey9upvylalxzlrgapxks92g0pcqn4vg2xq",
    "md1phvarqc0kuf27granw7r5vp9plqehm88gr537y0t6xx44ksmgnrccnuf49rvsvyfpmsvyhr35d4t34k2",
];

#[derive(Clone, Copy, Debug)]
enum Verb {
    AddressCards,
    AddressFile,
    DescriptorCards,
    DescriptorFile,
    DescriptorEmitMd1,
}
const VERBS: [Verb; 5] = [
    Verb::AddressCards,
    Verb::AddressFile,
    Verb::DescriptorCards,
    Verb::DescriptorFile,
    Verb::DescriptorEmitMd1,
];

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

fn md(args: &[String]) -> Out {
    let o = Command::new(env!("CARGO_BIN_EXE_md"))
        .args(args)
        .output()
        .unwrap();
    Out {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn run(verb: Verb, cards: &[&str], net: Option<&str>, tag: &str) -> Out {
    run_with(verb, cards, net, tag, &[])
}

/// [`run`] with `--accept-coin-type-mismatch`.
fn run_accepting(verb: Verb, cards: &[&str], net: Option<&str>, tag: &str) -> Out {
    run_with(verb, cards, net, tag, &["--accept-coin-type-mismatch"])
}

fn run_with(verb: Verb, cards: &[&str], net: Option<&str>, tag: &str, extra: &[&str]) -> Out {
    run_policy(POLICY, verb, cards, net, tag, extra)
}

fn run_policy(
    policy: &str,
    verb: Verb,
    cards: &[&str],
    net: Option<&str>,
    tag: &str,
    extra: &[&str],
) -> Out {
    let mut a: Vec<String> = Vec::new();
    // A unique name per call: the tests of this file run in parallel in one
    // process, and several pass the same `tag`, so a shared name let one test
    // delete or overwrite another's card file. The verb is in the name (md
    // review r2 n-1) and a per-call sequence number makes it unique.
    static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!(
        "c8b-{}-{tag}-{verb:?}-{seq}.txt",
        std::process::id()
    ));
    match verb {
        Verb::AddressCards => {
            a.extend(["address".into(), policy.into(), "--from-mk1".into()]);
            a.extend(cards.iter().map(|s| s.to_string()));
        }
        Verb::DescriptorCards | Verb::DescriptorEmitMd1 => {
            a.extend(["descriptor".into(), policy.into(), "--from-mk1".into()]);
            a.extend(cards.iter().map(|s| s.to_string()));
            if matches!(verb, Verb::DescriptorEmitMd1) {
                a.extend(["--emit".into(), "md1".into()]);
            }
        }
        Verb::AddressFile | Verb::DescriptorFile => {
            std::fs::write(&file, cards.join("\n")).unwrap();
            let v = if matches!(verb, Verb::AddressFile) {
                "address"
            } else {
                "descriptor"
            };
            a.extend([
                v.into(),
                policy.into(),
                "--from-mk1-file".into(),
                file.display().to_string(),
            ]);
        }
    }
    if let Some(n) = net {
        a.extend(["--network".into(), n.into()]);
    }
    a.extend(extra.iter().map(|s| s.to_string()));
    let o = md(&a);
    let _ = std::fs::remove_file(&file);
    o
}

fn refused(o: &Out, what: &str, key_kind: &str, net: &str, remedy: &str) {
    assert_eq!(
        o.code, 8,
        "{what}: want exit 8, got {} / stdout {:?}",
        o.code, o.stdout
    );
    assert!(
        o.stdout.is_empty(),
        "{what}: stdout must be empty, got {:?}",
        o.stdout
    );
    let want =
        format!("its xpub is a {key_kind} key, but --network says {net}. Re-run with {remedy}");
    assert!(
        o.stderr.contains(&want),
        "{what}: stderr {:?} lacks {want:?}",
        o.stderr
    );
    assert!(
        o.stderr.contains("--from-mk1 card "),
        "{what}: {:?}",
        o.stderr
    );
}

const TESTNET_REMEDY: &str = "`--network testnet`, `--network signet` or `--network regtest`.";
const MAINNET_REMEDY: &str = "`--network mainnet`.";

fn t_no_network(v: Verb) {
    let o = run(v, TEST, None, "t-none");
    refused(
        &o,
        &format!("{v:?} no --network"),
        "testnet",
        "mainnet",
        TESTNET_REMEDY,
    );
}

fn t_network_mainnet(v: Verb) {
    let o = run(v, TEST, Some("mainnet"), "t-main");
    refused(
        &o,
        &format!("{v:?} --network mainnet"),
        "testnet",
        "mainnet",
        TESTNET_REMEDY,
    );
}

fn m_network(v: Verb, net: &str) {
    let o = run(v, MAIN, Some(net), "m-test");
    refused(
        &o,
        &format!("{v:?} --network {net}"),
        "mainnet",
        net,
        MAINNET_REMEDY,
    );
}

/// One row per verb spelling and per case, so each wrong case of the survey
/// is its own row.
macro_rules! per_verb {
    ($($name:ident => $verb:expr),* $(,)?) => {
        mod no_network { use super::*; $(#[test] fn $name() { t_no_network($verb); })* }
        mod testnet_cards_network_mainnet { use super::*; $(#[test] fn $name() { t_network_mainnet($verb); })* }
        mod mainnet_cards_network_testnet { use super::*; $(#[test] fn $name() { m_network($verb, "testnet"); })* }
        mod mainnet_cards_network_signet { use super::*; $(#[test] fn $name() { m_network($verb, "signet"); })* }
        mod mainnet_cards_network_regtest { use super::*; $(#[test] fn $name() { m_network($verb, "regtest"); })* }
    };
}
per_verb! {
    address_from_mk1 => Verb::AddressCards,
    address_from_mk1_file => Verb::AddressFile,
    descriptor_from_mk1 => Verb::DescriptorCards,
    descriptor_from_mk1_file => Verb::DescriptorFile,
    descriptor_emit_md1 => Verb::DescriptorEmitMd1,
}

/// The printed remedy runs: a refused testnet set seats under each network the
/// message names, and a refused mainnet set seats under `--network mainnet`.
#[test]
fn the_printed_remedies_seat() {
    for v in VERBS {
        for net in ["testnet", "signet", "regtest"] {
            let o = run(v, TEST, Some(net), "r-t");
            assert_eq!(
                o.code, 0,
                "{v:?} testnet cards --network {net}: {}",
                o.stderr
            );
        }
        // BIP84 public account X0 from coin_type_network.rs, m/84h/0h/0h.
        // The printed network change alone must suffice, without an override.
        let policy = "md1pqpm6jzzqqvqlqvrt6fr6t3wd";
        let cards = &[
            "mk1qpe9m4pqqsqsqqqqqpeutks2qvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qjt8k8r9fgxmzmht",
            "mk1qpe9m4pp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6n0yhwh6mr79jfqallmwff",
        ];
        let wrong = run_policy(policy, v, cards, Some("signet"), "wrong-net", &[]);
        assert_eq!(wrong.code, 8, "{}", wrong.stderr);
        assert!(wrong.stderr.contains(MAINNET_REMEDY));
        let fixed = run_policy(policy, v, cards, Some("mainnet"), "right-net", &[]);
        assert_eq!(fixed.code, 0, "{}", fixed.stderr);
        if matches!(v, Verb::AddressCards | Verb::AddressFile) {
            assert_eq!(
                fixed.stdout.trim(),
                "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu"
            );
        }
        // Separately retain the intentional mismatch control.
        // These mainnet cards stand at m/48h/1h: the coin-type flag.
        let o = run_accepting(v, MAIN, Some("mainnet"), "r-m");
        assert_eq!(
            o.code, 0,
            "{v:?} mainnet cards --network mainnet: {}",
            o.stderr
        );
    }
}

/// Control (passes both ways): matching kinds, and the mainnet default with
/// mainnet cards.
#[test]
fn control_matching_network_kinds_seat() {
    for v in VERBS {
        let o = run_accepting(v, MAIN, None, "c-m-none");
        assert_eq!(o.code, 0, "{v:?} mainnet cards, no --network: {}", o.stderr);
        for net in ["testnet", "signet", "regtest"] {
            let o = run(v, TEST, Some(net), "c-t");
            assert_eq!(o.code, 0, "{v:?}: {}", o.stderr);
        }
    }
}

/// Control (passes both ways): a keyed md1 card (no mk1 cards) takes no
/// network check (C8 ruled it not a defect).
#[test]
fn control_a_keyed_card_with_no_network_flag_still_renders() {
    let mut a = vec!["address".to_string()];
    a.extend(KEYED_MD1.iter().map(|s| s.to_string()));
    // This card stands at m/48h/1h, run on the mainnet default.
    a.push("--accept-coin-type-mismatch".to_string());
    let o = md(&a);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(o.stdout.starts_with("bc1"), "{}", o.stdout);
}

/// Control (the network surface the refusal must not disturb): each network
/// still renders its own address prefix for the matching card set.
#[test]
fn control_address_prefix_follows_the_network() {
    for (net, pfx) in [("testnet", "tb1"), ("signet", "tb1"), ("regtest", "bcrt1")] {
        let o = run(Verb::AddressCards, TEST, Some(net), "p");
        assert!(o.stdout.starts_with(pfx), "{net}: {}", o.stdout);
    }
    let o = run_accepting(Verb::AddressCards, MAIN, None, "p");
    assert!(o.stdout.starts_with("bc1"), "{}", o.stdout);
}

/// Mixed set (one testnet card, one mainnet card): refused under every
/// network with the mixed-set text, which names no `--network` (any one it
/// named would refuse the other card, a loop).
#[test]
fn mixed_kind_set_is_refused_under_every_network() {
    const MIX_LINE: &str = "md: seating refused: --from-mk1 card 76be9 (stub aad0e0e0) holds a \
testnet key but card 291a0 (stub aad0e0e0) holds a mainnet key, so no --network seats this set. \
Replace the card minted on the wrong network.\n";
    for mixed in [
        [TEST[0], TEST[1], TEST[2], MAIN[3], MAIN[4], MAIN[5]],
        [MAIN[3], MAIN[4], MAIN[5], TEST[0], TEST[1], TEST[2]],
    ] {
        for v in VERBS {
            for net in [
                None,
                Some("mainnet"),
                Some("testnet"),
                Some("signet"),
                Some("regtest"),
            ] {
                let o = run(v, &mixed, net, "mix");
                assert_eq!(o.code, 8, "{v:?} {net:?}: {}", o.stdout);
                assert!(o.stdout.is_empty(), "{v:?} {net:?}: {}", o.stdout);
                assert_eq!(o.stderr, MIX_LINE, "{v:?} {net:?}");
            }
        }
    }
}

/// The ruled texts, whole: `<id>` is the card's label (chunk-set id and
/// stub, the id `--seat` takes) and the file spelling prints the same text.
/// stderr is that one line and nothing else.
#[test]
fn the_refusal_lines_are_the_ruled_texts() {
    const T_LINE: &str = "md: seating refused: --from-mk1 card 76be9 (stub aad0e0e0): \
its xpub is a testnet key, but --network says mainnet. \
Re-run with `--network testnet`, `--network signet` or `--network regtest`.\n";
    const M_LINE: &str = "md: seating refused: --from-mk1 card 291a0 (stub aad0e0e0): \
its xpub is a mainnet key, but --network says regtest. Re-run with `--network mainnet`.\n";
    for v in [Verb::AddressCards, Verb::AddressFile] {
        assert_eq!(run(v, TEST, None, "x-t").stderr, T_LINE, "{v:?}");
    }
    assert_eq!(
        run(Verb::DescriptorFile, MAIN, Some("regtest"), "x-m").stderr,
        M_LINE
    );
}

#[test]
fn positional_stdin_matches_policy_argument() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("keys");
    std::fs::write(&file, TEST.join("\n")).unwrap();
    for (verb, mode) in [
        ("address", Verb::AddressFile),
        ("descriptor", Verb::DescriptorFile),
    ] {
        let expected = run(mode, TEST, Some("testnet"), "positional");
        assert_eq!(expected.code, 0, "{}", expected.stderr);
        let mut cmd = assert_cmd::Command::new(env!("CARGO_BIN_EXE_md"));
        cmd.args([verb, "-", "--from-mk1-file"])
            .arg(&file)
            .args(["--network", "testnet"]);
        cmd.write_stdin(format!("{POLICY}\n"))
            .assert()
            .success()
            .stdout(expected.stdout);
        let empty = cmd.write_stdin("").output().unwrap();
        assert!(
            String::from_utf8_lossy(&empty.stderr).contains("expected at least one md1 string")
        );
        assert!(!empty.status.success());
        assert_ne!(empty.status.code(), Some(101));
        for flag in ["--from-mk1-file", "--verify-against"] {
            if flag == "--verify-against" && verb == "address" {
                continue;
            }
            let both = md(&[verb.into(), "-".into(), flag.into(), "-".into()]);
            assert_eq!(both.code, 64);
            assert!(both.stderr.contains("stdin"));
        }
    }
}

/// `address` and `descriptor` have no `--in`, so the terminal hint must not
/// name it; the form it does name (`- < FILE`) is run by the test above.
#[cfg(target_os = "linux")]
#[test]
fn terminal_hint_names_a_form_the_verb_has() {
    for verb in ["address", "descriptor"] {
        let mut fds = [0; 2];
        let null = std::ptr::null_mut();
        // SAFETY: openpty fills `fds`; every other argument may be null.
        let rc = unsafe { libc::openpty(&mut fds[0], &mut fds[1], null, null.cast(), null.cast()) };
        assert_eq!(rc, 0);
        use std::os::fd::FromRawFd;
        // SAFETY: both descriptors are open and owned here only.
        let (mut master, slave) = unsafe {
            (
                std::fs::File::from_raw_fd(fds[0]),
                std::fs::File::from_raw_fd(fds[1]),
            )
        };
        // Ctrl-D at the start of a line ends the input.
        std::io::Write::write_all(&mut master, b"\x04").unwrap();
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_md"))
            .args([verb, "-"])
            .stdin(slave)
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(err.contains("Ctrl-D"), "{err}");
        assert!(!err.contains("--in"), "{err}");
        assert!(err.contains("- < FILE"), "{err}");
    }
}

#[test]
fn a_dash_beside_another_card_is_stdin_not_a_card() {
    for verb in ["address", "descriptor"] {
        let two = md(&[verb.into(), "-".into(), "-".into()]);
        assert_eq!(two.code, 64, "{}", two.stderr);
        let mut cmd = assert_cmd::Command::new(env!("CARGO_BIN_EXE_md"));
        let o = cmd
            .args([verb, POLICY, "-"])
            .write_stdin("")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(!err.contains("does not start with HRP"), "{err}");
    }
}

#[test]
fn uppercase_mk1_file_matches_inline() {
    let upper: Vec<_> = TEST.iter().map(|s| s.to_ascii_uppercase()).collect();
    let cards: Vec<_> = upper.iter().map(String::as_str).collect();
    let expected = run(
        Verb::DescriptorCards,
        &cards,
        Some("testnet"),
        "upper-direct",
    );
    assert_eq!(expected.code, 0, "{}", expected.stderr);
    let file = run(Verb::DescriptorFile, &cards, Some("testnet"), "upper-file");
    assert_eq!(file.code, 0, "{}", file.stderr);
    assert_eq!(file.stdout, expected.stdout);
    let mut mixed = upper;
    mixed[0].replace_range(..1, "m");
    let cards: Vec<_> = mixed.iter().map(String::as_str).collect();
    assert_ne!(
        run(Verb::DescriptorFile, &cards, Some("testnet"), "mixed").code,
        0
    );
}

#[test]
fn descriptor_names_the_network_it_rendered_for() {
    for net in ["testnet", "signet", "regtest"] {
        let out = run(Verb::DescriptorFile, TEST, Some(net), "note");
        assert_eq!(out.code, 0, "{}", out.stderr);
        assert_eq!(
            out.stderr
                .lines()
                .filter(|s| s.starts_with("note: network "))
                .collect::<Vec<_>>(),
            [format!(
                "note: network {net} (--network, default mainnet): an md1 card does not record its network"
            )]
        );
        assert!(!out.stdout.contains("note: network"));
    }
}
