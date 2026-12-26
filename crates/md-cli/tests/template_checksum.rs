#![allow(missing_docs)]
//! F-646 (md-checksum-synthetic-text): the BIP-380 `#checksum` on an `@i`
//! template is the checksum of the text the holder typed, never of the text md
//! parses after substituting its placeholder keys.

use assert_cmd::Command;

const T: &str = "wsh(pk(@0/<0;1>/*))";
/// BIP-380 checksum of [`T`] (reference `descsum_create`).
const TYPED: &str = "vdujlgv8";
/// What md took before: the checksum of the substituted text.
const SYNTHETIC: &str = "xufrs4zk";
/// BIP-380 checksum of the `/**` spelling, as typed.
const TYPED_STAR: &str = "wsh(pk(@0/**))";
const KEY: &str = "@0=xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";

fn md(args: &[&str]) -> (i32, String, String) {
    let o = Command::cargo_bin("md")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

fn sum(body: &str) -> String {
    let mut e = miniscript::descriptor::checksum::Engine::new();
    e.input(body).unwrap();
    e.checksum()
}

#[test]
fn the_typed_checksum_is_taken_by_every_template_verb() {
    let typed = format!("{T}#{TYPED}");
    let card = md(&["encode", T]).1;
    let card = card.lines().find(|l| l.starts_with("md1")).unwrap();
    let keyed = md(&["encode", T, "--key", KEY, "--path", "m/84'/0'/0'"]).1;
    let keyed: Vec<&str> = keyed.lines().filter(|l| l.starts_with("md1")).collect();
    assert!(!keyed.is_empty());

    let plain = md(&["encode", T]);
    let with = md(&["encode", &typed]);
    assert_eq!((with.0, &with.1), (0, &plain.1), "{}", with.2);

    // Without --path md refuses this shape; the checksum changes nothing.
    assert_eq!(
        md(&["verify", card, "--template", &typed]),
        md(&["verify", card, "--template", T])
    );
    let mut args = vec!["verify"];
    args.extend(&keyed);
    args.extend(["--template", &typed, "--key", KEY, "--path", "m/84'/0'/0'"]);
    let v = md(&args);
    assert_eq!(v.0, 0, "{}", v.2);

    for verb in ["address", "descriptor"] {
        let base = md(&[verb, "--template", T, "--key", KEY, "--path", "m/84'/0'/0'"]);
        let got = md(&[
            verb,
            "--template",
            &typed,
            "--key",
            KEY,
            "--path",
            "m/84'/0'/0'",
        ]);
        assert_eq!(base.0, 0, "{}", base.2);
        assert_eq!((got.0, got.1), (0, base.1), "{verb}: {}", got.2);
    }
}

/// The checksum covers the spelling typed: `/**` is not rewritten first.
#[test]
fn a_double_wildcard_template_is_checked_as_typed() {
    let typed = format!("{TYPED_STAR}#{}", sum(TYPED_STAR));
    let (code, out, err) = md(&["encode", &typed]);
    assert_eq!((code, out), (0, md(&["encode", T]).1), "{err}");
    // The checksum of the other spelling of the same wallet does not match.
    let (code, ..) = md(&["encode", &format!("{TYPED_STAR}#{TYPED}")]);
    assert_eq!(code, 2);
}

#[test]
fn a_checksum_of_other_text_is_refused_and_the_right_one_is_not_named() {
    for wrong in [SYNTHETIC, "qqqqqqqq", "", "abc"] {
        let (code, out, err) = md(&["encode", &format!("{T}#{wrong}")]);
        assert_eq!((code, out.as_str()), (2, ""), "#{wrong}: {err}");
        assert_eq!(
            err.lines().next(),
            Some(
                "md: template parse error: the checksum after `#` does not belong to the template \
                 before it: a character was changed or lost, in the template or in the checksum (8 \
                 lowercase letters or digits, with nothing after them). Compare every character \
                 with the source of the template, or copy it again."
            ),
            "#{wrong}"
        );
        assert!(!err.contains(&sum(T)), "#{wrong}: {err}");
    }
}

#[test]
fn uppercase_checksum_gets_format_advice_without_echo() {
    let upper = TYPED.to_ascii_uppercase();
    let (code, _, err) = md(&["encode", &format!("{T}#{upper}")]);
    assert_eq!(code, 2);
    assert!(!err.contains(&upper));
    assert!(err.contains("8 lowercase letters or digits"), "{err}");
}
