#![allow(missing_docs)]
//! FIX_cc1205_md_render_seat TRACE rows (md#1 to md#5 of the Codex constellation
//! audit 2026-12-05). Every row runs the public `md` binary. Test data only:
//! the public signet tpub KA (bh1119_md_output_advisories.rs), the fixture keys
//! of fixtures/pathological/keys.txt and fixtures/seating, and testnet key
//! cards minted from two public BIP-39 test phrases (see TESTNET_MK1).
use std::io::Write;
use std::process::Command;

const KA: &str = "tpubDC8msFGeGuwnKG9Upg7DM2b4DaRqg3CUZa5g8v2SRQ6K4NSkxUgd7HsL2XVWbVm39yBA4LAxysQAm397zwQSQoQgewGiYZqrA9DsP4zbQ1M";
const V_B1_WALLET: &str = include_str!("fixtures/seating/v-b1-wallet.txt");
const V_ROW1: &str = include_str!("fixtures/seating/v-ap-row1-e2e.txt");
const KEYS_TXT: &str = include_str!("fixtures/pathological/keys.txt");
const H: &str = "6c60f404f8167a38fc70eaf8aa17ac351023bef86bcb9d1086a19afe95bd5333";
const WATCH_ONLY: &str = "note: stdout is watch-only — public keys only, cannot spend";
const S: &str = "SENTINELxprvNOTAREALKEY123";

/// The keyless signature-free policy card `md encode 'wsh(or_d(pk(@0/<0;1>/*),after(100)))'
/// --path "m/48'/0'/0'/2'" --experimental`, and its one key card:
/// `mk encode --xpub <KEY 1 of keys.txt> --origin-fingerprint 73c5da0a
/// --origin-path "m/48'/0'/0'/2'" --from-md1 <that card>` (mk 0.19.0; made
/// again untied as mk1 version 1 on 2026-12-24).
const NOKEY_POLICY: &str = "md1pqztvyyy4qqxpxpfkqqqqpjqn5r4xk525f2tk";
const NOKEY_MK1: &[&str] = &[
    "mk1ppayzlpqp3eutks2q5zg3vs7rnefw94m5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4l0mnw7umpyhs7pe52zxj",
    "mk1ppayzlpp6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl985stuz9nvqtknus5jzxy",
];

/// The default keyless card `md encode 'wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))'`
/// (no --path: the canonical origin is elided).
const DEFAULT_KEYLESS: &str = "md1pqggqpsgwzzsgjdamx9rutn2h";

/// Testnet key cards for DEFAULT_KEYLESS at m/48'/1'/0'/2'. Generated 2026-12-05:
///   echo '<phrase>' | mnemonic convert --from phrase=- --to xpub,fingerprint \
///     --path "m/48'/1'/0'/2'" --network testnet          (mnemonic 0.110.0)
///   mk encode --xpub <tpub> --origin-fingerprint <fp> --origin-path "m/48'/1'/0'/2'" \
///     --from-md1 md1pqggqpsgwzzsgjdamx9rutn2h   (mk 0.19.0; made again
///   untied as mk1 version 1 on 2026-12-24)
/// phrases: the BIP-39 test phrases "abandon x11 about" (fp 73c5da0a) and
/// "legal winner thank year wave sausage worth useful legal winner thank yellow" (fp b8688df1).
const TESTNET_MK1: &[&str] = &[
    "mk1ppuvmvpqp3eutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4dr4p7ds9zahurplhexyuxhvp",
    "mk1ppuvmvppj9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4t3ndjh7fw7g5uljvvc08",
    "mk1ppx5utpqpjux3r03z5zrtp70vlv9wmd8c2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pezm879rj8x2wgu2485wuxuq88",
    "mk1ppx5utppec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6s6n3vj360g452h2jj5f7",
];

struct Out {
    stdout: String,
    stderr: String,
    code: i32,
}

fn md<S: AsRef<str>>(args: &[S]) -> Out {
    let o = Command::new(env!("CARGO_BIN_EXE_md"))
        .args(args.iter().map(AsRef::as_ref))
        .output()
        .unwrap();
    Out {
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
        code: o.status.code().unwrap(),
    }
}

fn lines(t: &str, hrp: &str) -> Vec<String> {
    t.lines()
        .map(str::trim)
        .filter(|l| l.starts_with(hrp))
        .map(str::to_string)
        .collect()
}

fn key_record(n: usize) -> String {
    let r: Vec<&str> = KEYS_TXT
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with('['))
        .collect();
    let r = r[n - 1];
    r[r.find(']').unwrap() + 1..].to_string()
}

fn from_mk1(cards: &[String]) -> Vec<String> {
    cards
        .iter()
        .flat_map(|m| ["--from-mk1".to_string(), m.clone()])
        .collect()
}

fn mint_signet(tpl: &str) -> Vec<String> {
    let o = md(&[
        "encode",
        tpl,
        "--network",
        "signet",
        "--path",
        "m/84'/1'/0'",
        "--key",
        &format!("@0={KA}"),
        "--experimental",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    lines(&o.stdout, "md1")
}

fn no_key_templates() -> Vec<String> {
    vec![
        "wsh(or_d(pk(@0/<0;1>/*),after(100)))".to_string(),
        "wsh(or_d(pk(@0/<0;1>/*),1))".to_string(),
        format!("wsh(or_d(pk(@0/<0;1>/*),sha256({H})))"),
    ]
}

// ---- md#1 ----

#[test]
fn cc1205_md1_keyed_card_with_a_no_key_path_never_says_cannot_spend() {
    for tpl in no_key_templates() {
        let card = mint_signet(&tpl);
        for verb in [
            vec!["descriptor", "--network", "signet"],
            vec!["descriptor", "--json", "--network", "signet"],
            vec!["address", "--network", "signet"],
            vec!["address", "--network", "signet", "--json"],
            vec!["inspect"],
            vec!["inspect", "--json"],
            vec!["repair"],
        ] {
            let mut a: Vec<String> = verb.iter().map(|s| s.to_string()).collect();
            a.extend(card.iter().cloned());
            let o = md(&a);
            assert_eq!(o.code, 0, "{tpl} {verb:?}: {}", o.stderr);
            assert!(
                !o.stderr.contains("cannot spend"),
                "{tpl} {verb:?}: {}",
                o.stderr
            );
            assert!(
                o.stderr
                    .contains("warning: this card can be spent with NO key"),
                "{tpl} {verb:?}: {}",
                o.stderr
            );
        }
    }
}

#[test]
fn cc1205_md1_encode_keyed_card_with_a_no_key_path_never_says_cannot_spend() {
    for tpl in no_key_templates() {
        for json in [false, true] {
            let mut a = vec![
                "encode".to_string(),
                tpl.clone(),
                "--network".into(),
                "signet".into(),
                "--path".into(),
                "m/84'/1'/0'".into(),
                "--key".into(),
                format!("@0={KA}"),
                "--experimental".into(),
            ];
            if json {
                a.push("--json".into());
            }
            let o = md(&a);
            assert_eq!(o.code, 0, "{tpl} json={json}: {}", o.stderr);
            assert!(
                !o.stderr.contains("cannot spend"),
                "{tpl} json={json}: {}",
                o.stderr
            );
            assert!(
                o.stderr.contains(
                    "warning: --experimental relaxed the signature rule. This descriptor can be spent with NO key"
                ),
                "{tpl} json={json}: {}",
                o.stderr
            );
        }
    }
}

#[test]
fn cc1205_md1_seated_card_with_a_no_key_path_never_says_cannot_spend() {
    let mk: Vec<String> = NOKEY_MK1.iter().map(|s| s.to_string()).collect();
    for verb in [
        vec!["descriptor"],
        vec!["descriptor", "--json"],
        vec!["address"],
        vec!["descriptor", "--emit", "md1"],
    ] {
        let mut a: Vec<String> = verb.iter().map(|s| s.to_string()).collect();
        a.push(NOKEY_POLICY.into());
        a.extend(from_mk1(&mk));
        let o = md(&a);
        assert_eq!(o.code, 0, "{verb:?}: {}", o.stderr);
        assert!(!o.stderr.contains("cannot spend"), "{verb:?}: {}", o.stderr);
        assert!(
            o.stderr
                .contains("warning: this card can be spent with NO key when: after(100)."),
            "{verb:?}: {}",
            o.stderr
        );
    }
}

#[test]
fn cc1205_md1_control_signature_required_card_still_says_watch_only() {
    let card = mint_signet("wsh(pk(@0/<0;1>/*))");
    for verb in [
        vec!["descriptor", "--network", "signet"],
        vec!["descriptor", "--json", "--network", "signet"],
        vec!["address", "--network", "signet"],
        vec!["inspect"],
        vec!["repair"],
    ] {
        let mut a: Vec<String> = verb.iter().map(|s| s.to_string()).collect();
        a.extend(card.iter().cloned());
        let o = md(&a);
        assert_eq!(o.code, 0, "{verb:?}: {}", o.stderr);
        assert!(
            o.stderr.lines().any(|l| l == WATCH_ONLY),
            "{verb:?}: {}",
            o.stderr
        );
        assert!(
            !o.stderr.contains("can be spent with NO key"),
            "{verb:?}: {}",
            o.stderr
        );
    }
    let o = md(&[
        "encode",
        "wsh(pk(@0/<0;1>/*))",
        "--network",
        "signet",
        "--path",
        "m/84'/1'/0'",
        "--key",
        &format!("@0={KA}"),
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(o.stderr.lines().any(|l| l == WATCH_ONLY), "{}", o.stderr);
}

#[test]
fn cc1205_md1_template_render_with_a_no_key_path_says_experimental_not_minted() {
    let tpl = "wsh(or_d(pk(@0/<0;1>/*),after(100)))";
    for verb in [
        vec!["descriptor"],
        vec!["descriptor", "--json"],
        vec!["address"],
        vec!["address", "--json"],
    ] {
        let mut a: Vec<String> = verb.iter().map(|s| s.to_string()).collect();
        a.extend(
            [
                "--template",
                tpl,
                "--network",
                "signet",
                "--key",
                &format!("@0=[aabbccdd/84'/1'/0']{KA}"),
                "--experimental",
            ]
            .map(String::from),
        );
        let o = md(&a);
        assert_eq!(o.code, 0, "{verb:?}: {}", o.stderr);
        assert!(!o.stderr.contains("cannot spend"), "{verb:?}: {}", o.stderr);
        assert!(
            !o.stderr.contains("It was minted"),
            "{verb:?}: {}",
            o.stderr
        );
        assert!(
            o.stderr.contains(
                "warning: --experimental relaxed the signature rule. This descriptor can be spent with NO key when: after(100)."
            ),
            "{verb:?}: {}",
            o.stderr
        );
    }
}

// ---- md#2 ----

const MD2_REFUSAL: &str = "md: --key @0: the extended key states depth 3 and child number 0', but the origin this card declares for @0 is `m/84'/1'/5'`, whose step 3 is 5'. An md1 card does not carry a key's depth or child number: a restore rebuilds both from the declared origin, so this card would restore a different xpub under an origin this key was not derived at (`md decompose` and `mk encode` refuse the same record). Declare the origin this key was derived at, in the template.\n";

#[test]
fn cc1205_md2_template_render_refuses_an_origin_the_xpub_header_contradicts() {
    let bracket = format!("@0=[aabbccdd/84'/1'/5']{KA}");
    let bare = format!("@0={KA}");
    for verb in ["descriptor", "address"] {
        for (tpl, key) in [
            ("wpkh(@0/<0;1>/*)", bracket.as_str()),
            ("wpkh(@0/84'/1'/5'/<0;1>/*)", bare.as_str()),
        ] {
            let o = md(&[verb, "--template", tpl, "--network", "signet", "--key", key]);
            assert_eq!(
                o.code, 2,
                "{verb} {tpl}: stdout={} stderr={}",
                o.stdout, o.stderr
            );
            assert_eq!(o.stdout, "", "{verb} {tpl}");
            assert_eq!(o.stderr, MD2_REFUSAL, "{verb} {tpl}");
        }
    }
}

#[test]
fn cc1205_md2_control_consistent_origin_still_renders() {
    let key = format!("@0=[aabbccdd/84'/1'/0']{KA}");
    let o = md(&[
        "descriptor",
        "--template",
        "wpkh(@0/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(
        o.stdout,
        "wpkh([aabbccdd/84'/1'/0']tpubDC2Q4xK4XH72GXm29HWiRTpMjjpyjDXCHaCMPbJWDKBVTDfHEkbHNrLJYEZdmth48FDXeX3jwWQ5WTMh5sXUA8bWDn3xEj1GdqjLyBpXGSA/<0;1>/*)#cs0k7czd\n"
    );
    let o = md(&[
        "address",
        "--template",
        "wpkh(@0/<0;1>/*)",
        "--network",
        "signet",
        "--key",
        &key,
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert_eq!(o.stdout, "tb1q6rz28mcfaxtmd6v789l9rrlrusdprr9pqcpvkl\n");
}

// ---- md#3 ----

const MD3_MAINNET: &str = "wsh(sortedmulti(2,[73c5da0a/48'/0'/0'/2']xpub6DXuQW1Q2JpZxsEnFKrPvDuiRMmQgU4fzHU1wsvM5EqgGAWRJ3cmwbtS8u1HQjrEHg3YFb7XGnFovPydJ8qpaGNNd2hSEPoheWd27EABdGH/<0;1>/*,[b8688df1/48'/0'/0'/2']xpub6DXuQW1Q2JpZxfSWqC4Mt3brVA7zgxBsuuhnyTb5pQkAfr7DEMQLDryFy63hhhHCHT7CikTkHkphPTtav74CnBcqYNASXSj3Tbt4P5ect9r/<0;1>/*))#3e539h4h";
const MD3_TESTNET: &str = "wsh(sortedmulti(2,[b8688df1/48'/1'/0'/2']tpubDDuXvjq5jan2ETxCozkpMQJ356YTAWA9cwom3XpZ5eNYhPbTUCiDjVTbpPZSKkoHXVy8jSDKHQhbcpg9fKo3sq62vNxYheTNr99mh3rfrjH/<0;1>/*,[73c5da0a/48'/1'/0'/2']tpubDDuXvjq5jan2D61HJDa31HeizPJdArvkNnax3csWXAmrggizBTFT5opWe81xufQv33vJUbzYaCEtPA3qJQY9hvQrMFckTU7zKvB3wHAnLHe/<0;1>/*))#l4v923gg";

fn md3_seat(mk: &[String], network: &str, extra: &[&str]) -> Out {
    let mut a: Vec<String> = vec![
        "descriptor".into(),
        DEFAULT_KEYLESS.into(),
        "--network".into(),
        network.into(),
    ];
    a.extend(from_mk1(mk));
    a.extend(extra.iter().map(|s| s.to_string()));
    md(&a)
}

fn md3_row(mk: &[String], network: &str, pinned: &str) {
    let o = md3_seat(mk, network, &[]);
    assert_eq!(
        o.code, 0,
        "{network}: stdout={} stderr={}",
        o.stdout, o.stderr
    );
    assert_eq!(o.stdout, format!("{pinned}\n"), "{network}");
    assert!(
        !o.stderr.contains("is NOT on this card"),
        "{network}: {}",
        o.stderr
    );
    let e = md3_seat(mk, network, &["--emit", "md1"]);
    assert_eq!(e.code, 0, "{network} --emit md1: {}", e.stderr);
    let minted = lines(&e.stdout, "md1");
    let mut a: Vec<String> = vec!["descriptor".into(), "--network".into(), network.into()];
    a.extend(minted);
    let r = md(&a);
    assert_eq!(r.code, 0, "{network} re-render: {}", r.stderr);
    assert_eq!(
        r.stdout, o.stdout,
        "{network}: the minted card re-renders byte-identical"
    );
}

#[test]
fn cc1205_md3_default_keyless_card_seats_its_mainnet_mk1_cards() {
    md3_row(&lines(V_ROW1, "mk1"), "mainnet", MD3_MAINNET);
}

#[test]
fn cc1205_md3_default_keyless_card_seats_its_testnet_mk1_cards() {
    let mk: Vec<String> = TESTNET_MK1.iter().map(|s| s.to_string()).collect();
    md3_row(&mk, "testnet", MD3_TESTNET);
}

#[test]
fn cc1205_md3_unfilled_slot_names_its_canonical_origin() {
    let o = md3_seat(&lines(V_B1_WALLET, "mk1"), "mainnet", &[]);
    assert_eq!(o.code, 2, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert_eq!(
        o.stderr,
        "md: seating refused: this card set does not seat. Completeness is total: every slot must be filled and every supplied card must be seated. 1 slot(s) unfilled, 1 card(s) left over (2 slots, 2 cards supplied).\n\
         Unfilled slots — no supplied card satisfies the declared origin:\n\
         \x20 @1 [48'/0'/0'/2'] (no fingerprint declared)\n\
         Cards left over — which wallet do these belong to? Each is named by its full chunk-set id and the wallet it names:\n\
         \x20 9a541 (names e176a2cf) declaring origin [73c5da0a/48'/0'/1'/2']\n"
    );
}

// ---- md#4 ----

fn md4_run(out: &std::path::Path, against: &[String]) -> (Out, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let va = dir.path().join("va.txt");
    std::fs::write(&va, against.join("\n") + "\n").unwrap();
    let mut a: Vec<String> = vec!["descriptor".into()];
    a.extend(lines(V_B1_WALLET, "md1"));
    a.extend(from_mk1(&lines(V_B1_WALLET, "mk1")));
    for s in [
        "--emit",
        "md1",
        "--out",
        out.to_str().unwrap(),
        "--verify-against",
        va.to_str().unwrap(),
    ] {
        a.push(s.into());
    }
    (md(&a), dir)
}

fn md4_mint(a: &str, b: &str) -> Vec<String> {
    let o = md(&[
        "encode",
        "wsh(sortedmulti(2,@0/48'/0'/0'/2'/<0;1>/*,@1/48'/0'/1'/2'/<0;1>/*))",
        "--key",
        &format!("@0={a}"),
        "--key",
        &format!("@1={b}"),
        "--fingerprint",
        "@0=73c5da0a",
        "--fingerprint",
        "@1=73c5da0a",
    ]);
    assert_eq!(o.code, 0, "{}", o.stderr);
    lines(&o.stdout, "md1")
}

/// The --out file is named by its flag (MDE-W2); `_out` is the row's path.
fn md4_not_written(_out: &std::path::Path) -> String {
    "md: the --out file was not written: the composition is NOT spend-equal to --verify-against.\n"
        .to_string()
}

#[test]
fn cc1205_md4_not_spend_equal_verdict_leaves_an_existing_out_untouched() {
    let other = md4_mint(&key_record(1), &key_record(3));
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("backup.md1");
    let prior = "PRIOR-GOOD-BACKUP\n";
    std::fs::File::create(&out)
        .unwrap()
        .write_all(prior.as_bytes())
        .unwrap();
    let (o, _d) = md4_run(&out, &other);
    assert_eq!(o.code, 1, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert!(o.stderr.contains("NOT spend-equal"), "{}", o.stderr);
    assert!(o.stderr.ends_with(&md4_not_written(&out)), "{}", o.stderr);
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        prior,
        "the existing --out was overwritten"
    );
}

#[test]
fn cc1205_md4_not_spend_equal_verdict_creates_no_out_file() {
    let other = md4_mint(&key_record(1), &key_record(3));
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("new.md1");
    let (o, _d) = md4_run(&out, &other);
    assert_eq!(o.code, 1, "{}", o.stderr);
    assert_eq!(o.stdout, "");
    assert!(o.stderr.ends_with(&md4_not_written(&out)), "{}", o.stderr);
    assert!(
        !out.exists(),
        "--out was created on a NOT spend-equal verdict"
    );
}

#[test]
fn cc1205_md4_control_spend_equal_verdict_still_writes_out() {
    let same = md4_mint(&key_record(1), &key_record(2));
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("backup.md1");
    std::fs::write(&out, "PRIOR-GOOD-BACKUP\n").unwrap();
    let (o, _d) = md4_run(&out, &same);
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(o.stderr.contains("SPEND-EQUAL"), "{}", o.stderr);
    assert!(!o.stderr.contains("was not written"), "{}", o.stderr);
    let body = std::fs::read_to_string(&out).unwrap();
    assert!(body.starts_with("md1"), "{body}");
}

// ---- md#5 ----

#[test]
fn cc1205_md5_key_syntax_errors_never_echo_the_argument() {
    let t = "wpkh(@0/<0;1>/*)";
    let cases: Vec<(Vec<String>, &str)> = vec![
        (
            vec!["encode".into(), t.into(), "--key".into(), S.into()],
            "md: --key expects @i=XPUB (argument not shown: it may be secret)\n",
        ),
        (
            vec![
                "descriptor".into(),
                "--template".into(),
                t.into(),
                "--key".into(),
                S.into(),
            ],
            "md: --key expects @i=XPUB or @i=[fp/path]XPUB (argument not shown: it may be secret)\n",
        ),
        (
            vec![
                "address".into(),
                "--template".into(),
                t.into(),
                "--key".into(),
                S.into(),
            ],
            "md: --key expects @i=XPUB or @i=[fp/path]XPUB (argument not shown: it may be secret)\n",
        ),
        (
            vec![
                "descriptor".into(),
                "--template".into(),
                t.into(),
                "--key".into(),
                format!("@0=[aabbccdd/84'/0'/0'{S}"),
            ],
            "md: --key @0: origin notation the `[` origin is missing its closing `]`\n",
        ),
        (
            vec!["encode".into(), t.into(), "--key".into(), format!("{S}=x")],
            "md: --key index must be 0..255 (argument not shown: it may be secret)\n",
        ),
        (
            vec!["encode".into(), t.into(), "--fingerprint".into(), S.into()],
            "md: --fingerprint expects @i=HEX (argument not shown: it may be secret)\n",
        ),
        (
            vec![
                "descriptor".into(),
                "--template".into(),
                t.into(),
                "--key".into(),
                format!("@0=[{S}]{KA}"),
            ],
            "md: --key @0: origin notation fingerprint must be 8 hex chars\n",
        ),
        (
            vec![
                "descriptor".into(),
                "--template".into(),
                t.into(),
                "--key".into(),
                format!("@0=[aabbccdd/{S}]{KA}"),
            ],
            "md: --key @0: origin notation path could not be parsed: invalid child number format\n",
        ),
        (
            vec![
                "descriptor".into(),
                "--template".into(),
                t.into(),
                "--key".into(),
                format!("@0=[aabbccdd/{S}/]{KA}"),
            ],
            "md: --key @0: origin notation path could not be parsed: invalid child number format\n",
        ),
    ];
    for (a, want) in cases {
        let o = md(&a);
        assert_ne!(o.code, 0, "{a:?}");
        assert!(
            !o.stderr.contains("SENTINEL") && !o.stdout.contains("SENTINEL"),
            "{a:?} echoed: {}",
            o.stderr
        );
        assert_eq!(o.stderr, want, "{a:?}");
    }
}
