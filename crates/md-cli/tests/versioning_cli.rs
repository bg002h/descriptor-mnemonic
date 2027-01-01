//! SPEC_versioning v0.1: what `md` does with a version or a field it does not
//! read. The strings are made by `scripts/gen-version-vectors.py`'s packing and
//! checksum code, never by the encoder under test.

use assert_cmd::Command;
use std::process::Output;

/// `wpkh(@0/<0;1>/*)`, no key, with a field of the reserved tag 0x04.
const UNKNOWN: &str = "md1pqpm6j8pqqxqz9sg2vsrdu5ptfqxpqw8";
/// The same template with a public key and the same field, two chunks.
/// The same keyed wallet with no unknown field.
const KEYED: [&str; 2] = [
    "md1pu0y3qgqyq802guyqqcqd29qqqqqqq8jxzqdlwfstzrksdxjxm2ytrwzdxytgd9qudmekcgyqzydaf9k5xzle",
    "md1pu0y3qgxw9ra3sr33q8wywp7lr7errxlke80qvpuacg07005jcne0v3pr4fejqyqn63y95kv3wxr9ujetdg",
];
const KEYED_UNKNOWN: [&str; 3] = [
    "md1pccm3qsqyq802guyqqcqgkppfjd29qqqqqqq8jxzqdlwfstzrksdqsfhutz0cz58wl",
    "md1pccm3qs8frd4z93hpxnz95xjswxaumvyr8z37ccpccsrhz8ql03lgtjfg92pkwf9pw",
    "md1pccm3qs2gcehakfmcrq08wzrlnmayky7tmygga2wvspqy75fpdqvukzfeskey8x3",
];

const LINE: &str = "unknown field 0x04: 16 bits, 4299";
const T3: &str = "md1 field 0x04 is not one this release reads";

fn md(args: &[&str]) -> Output {
    Command::cargo_bin("md")
        .unwrap()
        .args(args)
        .output()
        .unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn vector(id: &str, column: usize) -> String {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/version-rule.tsv"
    );
    let rows = std::fs::read_to_string(path).unwrap();
    let row = rows.lines().find(|l| l.split('\t').next() == Some(id));
    row.unwrap().split('\t').nth(column).unwrap().to_string()
}

/// A single string with one wrong data symbol.
fn damage(card: &str) -> String {
    const SYMBOLS: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let mut chars: Vec<char> = card.chars().collect();
    let i = chars.len() - 16;
    let v = SYMBOLS.find(chars[i]).unwrap();
    chars[i] = SYMBOLS.as_bytes()[v ^ 1] as char;
    chars.iter().collect()
}

fn showing(cmd: &str, cards: &[&str], json: bool) -> Output {
    let mut args = vec![cmd];
    args.extend_from_slice(cards);
    if json {
        args.push("--json");
    }
    md(&args)
}

#[test]
fn versioning_md_unknown_field_shown_exit_2() {
    for cards in [&[UNKNOWN][..], &KEYED_UNKNOWN[..]] {
        for cmd in ["decode", "inspect"] {
            let out = showing(cmd, cards, false);
            let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
            assert_eq!(out.status.code(), Some(2), "{cmd}: {stderr}");
            assert!(stdout.contains("wpkh(@0/<0;1>/*)"), "{cmd}: {stdout}");
            assert!(stdout.lines().any(|l| l == LINE), "{cmd}: {stdout}");
            assert!(
                stderr
                    .lines()
                    .any(|l| l == format!("md: codec error: {T3}")),
                "{cmd}: {stderr}"
            );
            for word in [
                "encoding-id",
                "template-id",
                "policy-id",
                "fingerprint:",
                "wallet-tie",
            ] {
                assert!(!stdout.contains(word), "{cmd} printed an id: {stdout}");
            }
            for out_text in [&stdout, &stderr] {
                assert!(!out_text.contains("md address"), "{cmd}: {out_text}");
            }
        }
    }
}

#[test]
fn versioning_md_unknown_field_json() {
    for cards in [&[UNKNOWN][..], &KEYED_UNKNOWN[..]] {
        for cmd in ["decode", "inspect"] {
            let out = showing(cmd, cards, true);
            let stdout = text(&out.stdout);
            assert_eq!(out.status.code(), Some(2), "{cmd}");
            let compact: String = stdout.split_whitespace().collect();
            assert!(compact.contains(r#""unknown":[[4,"4299",16]]"#), "{stdout}");
            for member in [
                "md1_encoding_id",
                "wallet_descriptor_template_id",
                "wallet_policy_id",
            ] {
                assert!(!stdout.contains(member), "{cmd} printed {member}: {stdout}");
            }
            if cmd == "inspect" {
                assert!(compact.contains(r#""wallet_tie":null"#), "{stdout}");
            }
        }
    }
}

#[test]
fn versioning_md_unknown_field_refused_elsewhere() {
    let template = "wpkh(@0/<0;1>/*)";
    let mut wrong = Vec::new();
    for cards in [&[UNKNOWN][..], &KEYED_UNKNOWN[..]] {
        let mut runs: Vec<Vec<&str>> = vec![
            vec!["address"],
            vec!["descriptor"],
            vec!["bytecode"],
            vec!["verify", "--template", template],
            vec!["shape-key"],
            vec!["repair"],
        ];
        for run in &mut runs {
            run.extend_from_slice(cards);
        }
        // `descriptor --verify-against` reads a card too; it is one string.
        if cards.len() == 1 {
            // `KEYED`'s paths are test paths (coin type 1h).
            let mut run = vec!["descriptor", "--network", "signet"];
            run.extend_from_slice(&KEYED);
            run.extend_from_slice(&["--verify-against", cards[0]]);
            runs.push(run);
        }
        for run in runs {
            let out = md(&run);
            let stderr = text(&out.stderr);
            if out.status.code() != Some(2) || !out.stdout.is_empty() || !stderr.contains(T3) {
                wrong.push(format!(
                    "{} ({} strings): {:?} stdout={:?} stderr={stderr:?}",
                    run[0],
                    cards.len(),
                    out.status.code(),
                    text(&out.stdout)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `md repair` of a damaged card it then does not read: the report and every
/// corrected string on stdout, one line on stderr, exit 22.
fn assert_corrected_but(given: &[&str], corrected: &[&str], sentence: &str) {
    let mut args = vec!["repair"];
    args.extend_from_slice(given);
    let out = md(&args);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert_eq!(out.status.code(), Some(22), "{stdout}{stderr}");
    for s in corrected {
        assert!(stdout.lines().any(|l| l == *s), "{stdout}");
    }
    let lines: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("md: repair"))
        .collect();
    assert_eq!(
        lines,
        [format!("md: repair: corrected, but {sentence}")],
        "{stderr}"
    );
    for old in ["passed its checksum", "newer md", "even", "odd"] {
        assert!(!stderr.contains(old), "{stderr}");
    }
}

#[test]
fn versioning_md_repair_unread() {
    let sentence = "md1 version 6 is not one this release reads (it reads 1)";
    let (given, fixed) = (vector("md1-repair-6", 3), vector("md1-repair-6", 5));
    assert_corrected_but(&[&given], &[&fixed], sentence);
}

#[test]
fn versioning_md_repair_unknown_field() {
    assert_corrected_but(&[&damage(UNKNOWN)], &[UNKNOWN], T3);
    assert_corrected_but(
        &[
            &damage(KEYED_UNKNOWN[0]),
            KEYED_UNKNOWN[1],
            KEYED_UNKNOWN[2],
        ],
        &KEYED_UNKNOWN,
        T3,
    );
}

#[test]
fn versioning_md_clean_unread_repair() {
    let out = md(&["repair", &vector("md1-repair-6", 5)]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(text(&out.stdout), "");
    let stderr = text(&out.stderr);
    let lines: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("md: repair"))
        .collect();
    assert_eq!(
        lines,
        ["md: repair: md1 version 6 is not one this release reads (it reads 1)"],
        "{stderr}"
    );
}

#[test]
fn versioning_md_bip_text() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../bip/bip-mnemonic-descriptor.mediawiki"
    );
    let bip = std::fs::read_to_string(path).unwrap();
    for sentence in [
        // R60
        "Each format version stands alone. A reader MUST refuse a version it does not read, older or newer, and MUST name it. A reader MUST refuse a card with a TLV tag it does not know. A program that only shows a card MAY print the known part, and then MUST say that it does not know the field and MUST NOT report success.",
        // R61
        "md1 version <N> is not one this release reads (it reads 1)",
        "md1: the strings say version <A> and their content says version <B>",
        // R62
        "Version 1 (2026-12)",
        "VersionDisagrees",
        // The error table's row for a field not read (T3).
        "<code>UnknownTlv { tag }</code> || md1 field 0x&lt;hh&gt; is not one this release reads",
    ] {
        assert!(bip.contains(sentence), "the draft lacks: {sentence}");
    }
    for old in [
        "{4, 8, 12}",
        "MUST accept v0",
        "MUST NOT carry anything a wallet needs",
        "37-bit",
        "preserved verbatim",
        "Auto-dispatch",
    ] {
        assert!(!bip.contains(old), "the draft still says: {old}");
    }
}

/// R29: an unread string does not turn off the check of a complete set beside
/// it. `WRONG` is `KEYED[1]` with one data symbol changed and its checksum made
/// again: what a wrong correction leaves.
#[test]
fn versioning_repair_complete_group_still_checked() {
    const WRONG: &str =
        "md1pu0y3qgxw9ra3sr33q8wywp7lr7errxlke80qapuacg07005jcne0v3pr4fejqyqn63y95w9pzu6qnmhktf";
    let (unread, fixed) = (vector("md1-repair-6", 3), vector("md1-repair-6", 5));
    let misfit = "md: repair: invalid xpub bytes for @0: pubkey field is not a \
                  valid secp256k1 point";

    let alone = md(&["repair", KEYED[0], &damage(WRONG)]);
    let near_end = md(&["repair", KEYED[0], &damage(WRONG), &unread]);
    let near_start = md(&["repair", &unread, KEYED[0], &damage(WRONG), "--json"]);
    for out in [alone, near_end, near_start] {
        let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
        assert_eq!(out.status.code(), Some(2), "{stdout}{stderr}");
        assert_eq!(stdout, "");
        assert!(stderr.lines().any(|l| l == misfit), "{stderr}");
    }

    // The same with the wrong symbol in the chunk header (the set id).
    const WRONG_ID: &str =
        "md1pu093qgxw9ra3sr33q8wywp7lr7errxlke80qvpuacg07005jcne0v3pr4fejqyqn63y95jjh5tev96uw90";
    let out = md(&["repair", &unread, KEYED[0], &damage(WRONG_ID)]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(out.stdout.is_empty());
    let misfit = "md: repair: chunks in the set disagree on version, chunk-set-id, or count";
    assert!(text(&out.stderr).lines().any(|l| l == misfit));

    assert_corrected_but(
        &[&unread, KEYED[0], &damage(KEYED[1])],
        &[&fixed, KEYED[0], KEYED[1]],
        "md1 version 6 is not one this release reads (it reads 1)",
    );

    // A repeated or extra chunk is refused with the text it gets alone.
    for (set, why) in [
        (
            [&damage(KEYED[0]), KEYED[1], KEYED[1]],
            "md: repair: 3 chunks were given, but the set holds 2; the set does not reassemble",
        ),
        (
            [&damage(KEYED[1]), KEYED[0], KEYED[0]],
            "md: repair: 3 chunks were given, but the set holds 2; the set does not reassemble",
        ),
    ] {
        let alone = md(&["repair", set[0], set[1], set[2]]);
        let beside = md(&["repair", &unread, set[0], set[1], set[2]]);
        for out in [alone, beside] {
            let stderr = text(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{stderr}");
            assert!(out.stdout.is_empty());
            assert!(stderr.lines().any(|l| l == why), "{stderr}");
        }
    }
}

/// The refusal of a card this release does not read comes before the advice on
/// `--emit md1`, which such a card cannot follow.
#[test]
fn versioning_md_emit_md1_refused_by_name() {
    let unread = vector("md1-repair-6", 5);
    let t1 = "md1 version 6 is not one this release reads (it reads 1)";
    for (cards, sentence) in [
        (&[unread.as_str()][..], t1),
        (&[UNKNOWN][..], T3),
        (&KEYED_UNKNOWN[..], T3),
    ] {
        let mut args = vec!["descriptor", "--emit", "md1"];
        args.extend_from_slice(cards);
        let out = md(&args);
        let stderr = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{stderr}");
        assert!(out.stdout.is_empty());
        assert!(
            stderr
                .lines()
                .any(|l| l == format!("md: codec error: {sentence}")),
            "{stderr}"
        );
    }
}

/// R29: a wrong correction that clears a chunk's flag does not turn off the
/// check of the set beside an unread string.
#[test]
fn versioning_repair_cleared_chunk_flag_still_checked() {
    const SET: [&str; 2] = [
        "md1pjjgmssq98fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyknln3e23wlfj8",
        "md1pjjgmss2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqtwlxzhpsjag84",
    ];
    const FLAGLESS: &str =
        "md1pzjgmss8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwyke9xuvfgq3fxa";
    let unread = vector("md1-repair-6", 3);
    let out = md(&["repair", &unread, SET[0], &damage(FLAGLESS), SET[1]]);
    assert_eq!(out.status.code(), Some(2), "{}", text(&out.stderr));
    assert!(out.stdout.is_empty());
    let misfit = "md: repair: the chunk flag is not set in this md1 chunk header";
    assert!(text(&out.stderr).lines().any(|l| l == misfit));

    // A real single-string card beside a chunk set is passed over, as before.
    const CHUNK: &str =
        "md1pjjgmss8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwy8xc4yjngt7zap";
    let (single, fixed) = (vector("md1-ok-pkh", 3), vector("md1-repair-6", 5));
    assert_corrected_but(
        &[&unread, SET[0], CHUNK, SET[1], &single],
        &[&fixed, SET[0], CHUNK, SET[1], &single],
        "md1 version 6 is not one this release reads (it reads 1)",
    );
}

/// A key card of a version or type this release does not read is named by its
/// own sentence, for every such `mk1` row of the shared vectors.
#[test]
fn versioning_md_from_mk1_names_the_version() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/version-rule.tsv"
    );
    let rows = std::fs::read_to_string(path).unwrap();
    let mut ran = 0;
    for line in rows.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let [
            id,
            "mk1",
            "version" | "mismatch" | "kind" | "reserved",
            strings,
            sentence,
            ..,
        ] = f[..]
        else {
            continue;
        };
        let mut args = vec![
            "address",
            "md1pqqgqpssfl2l33x0yhyr7",
            "--count",
            "1",
            "--from-mk1",
        ];
        args.extend(strings.split(','));
        let out = md(&args);
        let stderr = text(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{id}: {stderr}");
        assert_eq!(text(&out.stdout), "", "{id}");
        let said = stderr.trim_end();
        assert!(
            said.starts_with("md: seating refused: ") && said.ends_with(&format!(": {sentence}")),
            "{id}: {said}"
        );
        assert_eq!(said.lines().count(), 1, "{id}: {said}");
        // The sentence also ends the longer "malformed mk1 string-layer
        // header: ..." line, which is not what a card of another version is.
        assert!(!said.contains("malformed"), "{id}: {said}");
        ran += 1;
    }
    assert!(ran > 60, "{ran}");
}

/// Section 11: `md decode` and `md inspect` show a card with an unknown field and then name it. When
/// the bits after that field cannot be read, there is nothing to show: the field is named alone.
#[test]
fn versioning_md_unknown_field_before_a_later_fault() {
    for (id, sentence) in [
        (
            "md1-field-5-then-4",
            "md1 field 0x05 is not one this release reads",
        ),
        ("md1-field-4-then-pad", T3),
    ] {
        let set = vector(id, 3);
        assert_eq!(vector(id, 4), sentence);
        let cards: Vec<&str> = set.split(',').collect();
        for cmd in ["decode", "inspect"] {
            let out = showing(cmd, &cards, false);
            assert_eq!(out.status.code(), Some(2), "{id} {cmd}");
            assert_eq!(text(&out.stdout), "", "{id} {cmd}");
            assert_eq!(
                text(&out.stderr),
                format!(
                    "md: codec error: {sentence}\nnote: Keep the card. Use a version of md that reads it.\n"
                )
            );
        }
    }
}
