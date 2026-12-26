//! The printed steps for taking a typed secret out of the history, run in real interactive
//! shells with the `sed` of this system: GNU on Linux, BSD on macOS. Each session has an empty
//! HOME and history file of its own. Published test words only.

#![cfg(unix)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const TOOL: &str = "md";
const VERB: &str = "encode";
const BIN: &str = env!("CARGO_BIN_EXE_md");

const W: &str = "abandon";
/// Lines of other commands. The last one holds bytes that are not ASCII (zsh writes them in a
/// form of its own, which is no valid UTF-8).
const OTHERS: [&str; 4] = [
    "echo keep-one",
    "make keep-two",
    "echo 'keep-three\nkeep-four'",
    "echo keep-five-é✓ą",
];
const KEPT: [&str; 5] = [
    "keep-one",
    "keep-two",
    "keep-three",
    "keep-four",
    "keep-five",
];

struct Case {
    name: &'static str,
    /// Typed before, in the same session: a line that does not name the tool.
    setup: String,
    typed: String,
    /// The line holds no name of the tool, so the steps cannot find it.
    stays: bool,
}

fn cases() -> Vec<Case> {
    let seed = format!("{} about", [W; 11].join(" "));
    let (first, second) = seed.split_at(6 * (W.len() + 1) - 1);
    let second = second.trim_start();
    let long = "x".repeat(60);
    let bin_dir = Path::new(BIN).parent().unwrap().display().to_string();
    let braces = format!("{{{},about}}", [W; 11].join(","));
    let case = |name, typed: String| Case {
        name,
        setup: String::new(),
        typed,
        stays: false,
    };
    let (t, v) = (TOOL, VERB);
    vec![
        case("plain", format!("{t} '{seed}'")),
        case("tilde", format!("{t} ~/{long} '{seed}'")),
        case("home", format!("{t} $HOME/{long} '{seed}'")),
        case("glob", format!("{t} * '{seed}'")),
        case("dquotes", format!("{t} \"{seed}\"")),
        case("quoted-verb", format!("{t} '{v}' \"{seed}\"")),
        case("two-blanks", format!("{t}  {v}   '{seed}'")),
        case("path", format!("{bin_dir}/{t} '{seed}'")),
        case("continued", format!("{t} \\\n'{seed}'")),
        case("continued-verb", format!("{t} {v} \\\n'{seed}'")),
        case("verb-split", format!("{t} \\\n{v} '{seed}'")),
        case("two-line-seed", format!("{t} '{first}\n{second}'")),
        case("two-line-seed-verb", format!("{t} {v} '{first}\n{second}'")),
        case("variable-same-line", format!("S='{seed}'; {t} \"$S\"")),
        Case {
            name: "variable-before",
            setup: format!("S='{seed}'"),
            typed: format!("{t} \"$S\""),
            stays: true,
        },
        case("loop", format!("for f in 1\ndo\n{t} '{seed}'\ndone")),
        Case {
            name: "alias",
            setup: format!("alias m9={t}"),
            typed: format!("m9 '{seed}'"),
            stays: true,
        },
        case("braces", format!("{t} {braces}")),
    ]
}

#[derive(Clone, Copy, PartialEq)]
enum Shell {
    Bash,
    Zsh,
}

/// A shell, the settings typed first, and whether `sed` is GNU's held to POSIX.
#[derive(Clone, Copy)]
struct Setting {
    shell: Shell,
    opts: &'static str,
    posix: bool,
}

impl Setting {
    fn label(&self) -> String {
        let name = if self.shell == Shell::Bash {
            "bash"
        } else {
            "zsh"
        };
        let posix = if self.posix { " sed --posix" } else { "" };
        format!("{name}{posix} {}", self.opts)
    }

    fn program(&self) -> Option<&'static str> {
        let places: [&str; 2] = if self.shell == Shell::Bash {
            ["/bin/bash", "/usr/bin/bash"]
        } else {
            ["/bin/zsh", "/usr/bin/zsh"]
        };
        places.into_iter().find(|p| Path::new(p).exists())
    }
}

fn gnu_sed() -> bool {
    Command::new("sed")
        .args(["--posix", "-e", "p"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// Every setting whose shell is here. macOS has both shells; a Linux runner may lack zsh.
fn settings() -> Vec<Setting> {
    let mut all = Vec::new();
    for opts in [
        "",
        "HISTTIMEFORMAT='%F '",
        "shopt -s histappend; PROMPT_COMMAND='history -a'",
        "shopt -s lithist",
    ] {
        all.push(Setting {
            shell: Shell::Bash,
            opts,
            posix: false,
        });
    }
    for opts in [
        "",
        "setopt extended_history",
        "setopt inc_append_history share_history",
    ] {
        all.push(Setting {
            shell: Shell::Zsh,
            opts,
            posix: false,
        });
    }
    if gnu_sed() {
        for shell in [Shell::Bash, Shell::Zsh] {
            all.push(Setting {
                shell,
                opts: "",
                posix: true,
            });
        }
    }
    all.retain(|s| {
        let here = s.program().is_some();
        if !here {
            assert!(
                s.shell == Shell::Zsh && !cfg!(target_os = "macos"),
                "no shell for {}",
                s.label()
            );
            eprintln!("NOT RUN, no zsh here: {}", s.label());
        }
        here
    });
    all
}

fn path_env(home: &Path, posix: bool) -> String {
    let bin = Path::new(BIN).parent().unwrap().display().to_string();
    let mut path = format!("{bin}:/usr/bin:/bin");
    if posix {
        let shim = home.join("shim");
        std::fs::create_dir_all(&shim).unwrap();
        // `ln` and not a written script: no test thread holds a file open for writing that
        // another one is about to run.
        let status = Command::new("sh")
            .arg("-c")
            .arg("printf '#!/bin/sh\\nexec /usr/bin/sed --posix \"$@\"\\n' > sed && chmod +x sed")
            .current_dir(&shim)
            .status()
            .unwrap();
        assert!(status.success());
        path = format!("{}:{path}", shim.display());
    }
    path
}

struct Home {
    dir: tempfile::TempDir,
    /// The name of HISTFILE under HOME.
    name: &'static str,
}

impl Home {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        // Two files for the glob.
        for f in [
            "a-file-with-a-long-name-0001",
            "a-file-with-a-long-name-0002",
        ] {
            std::fs::write(dir.path().join(f), "").unwrap();
        }
        Home {
            dir,
            name: "history",
        }
    }

    fn history(&self) -> PathBuf {
        self.dir.path().join(self.name)
    }

    /// Type `lines` into an interactive shell, let it exit, and return the history file.
    fn session(&self, setting: Setting, lines: &[&str]) -> String {
        self.session_with(setting, lines, None)
    }

    /// The same with the programs in `shims` found before the system's.
    fn session_with(&self, setting: Setting, lines: &[&str], shims: Option<&Path>) -> String {
        let home = self.dir.path();
        let mut path = path_env(home, setting.posix);
        if let Some(shims) = shims {
            path = format!("{}:{path}", shims.display());
        }
        let mut command = Command::new(setting.program().unwrap());
        command
            .env_clear()
            .env("HOME", home)
            .env("ZDOTDIR", home)
            .env("PATH", path)
            .env("TERM", "dumb")
            .env(
                "LANG",
                if cfg!(target_os = "macos") {
                    "en_US.UTF-8"
                } else {
                    "C.UTF-8"
                },
            )
            .current_dir(home)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let mut input = String::new();
        match setting.shell {
            Shell::Bash => {
                command
                    .args(["--norc", "--noprofile", "-i"])
                    .env("HISTFILE", self.history());
            }
            Shell::Zsh => {
                // Not `-f`: without its startup files zsh does not save the history at exit.
                // `-d` leaves the system's out, and the user's is an empty one.
                std::fs::write(home.join(".zshrc"), "").unwrap();
                command.args(["-d", "-i"]);
                input = format!(
                    "HISTFILE='{}'; HISTSIZE=1000; SAVEHIST=1000\n",
                    self.history().display()
                );
            }
        }
        for line in std::iter::once(&setting.opts).chain(lines) {
            if !line.is_empty() {
                input.push_str(line);
                input.push('\n');
            }
        }
        input.push_str("exit\n");
        let mut child = command.spawn().unwrap();
        // Ignore a shell that closed its input: the history file says what happened.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        child.wait_with_output().unwrap();
        String::from_utf8_lossy(&std::fs::read(self.history()).unwrap_or_default()).into_owned()
    }

    /// The files under HOME that hold a word of the secret. A link is not followed: what it
    /// leads to is under HOME too.
    fn holders(&self) -> Vec<String> {
        files(self.dir.path())
            .into_iter()
            .filter(|p| String::from_utf8_lossy(&std::fs::read(p).unwrap()).contains(W))
            .map(|p| p.display().to_string())
            .collect()
    }

    /// The files that the steps make beside a history file, if one is still there.
    fn leftovers(&self) -> Vec<PathBuf> {
        files(self.dir.path())
            .into_iter()
            .filter(|p| {
                let name = p.file_name().unwrap().to_string_lossy();
                name.ends_with(".clean") || name.ends_with(".old") || name.ends_with(".new")
            })
            .collect()
    }
}

fn files(dir: &Path) -> Vec<PathBuf> {
    let mut all = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            all.extend(files(&entry.path()));
        } else if kind.is_file() {
            all.push(entry.path());
        }
    }
    all
}

/// What the tool prints when a shell runs `case`, and in it the steps for `shell`.
fn printed_recipe(case: &Case, shell: Shell) -> String {
    let home = Home::new();
    let script = format!("shopt -s expand_aliases\n{}\n{}", case.setup, case.typed);
    let out = Command::new("bash")
        .args(["-c", &script])
        .current_dir(home.dir.path())
        .env_clear()
        .env("HOME", home.dir.path())
        .env("PATH", path_env(home.dir.path(), false))
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    let label = if shell == Shell::Bash {
        "bash:"
    } else {
        "zsh:"
    };
    err.lines()
        .find_map(|l| l.trim_start().strip_prefix(label))
        .unwrap_or_else(|| panic!("{}: no {label} steps in\n{err}", case.name))
        .trim()
        .to_string()
}

/// The history after `case` and then `last` were typed, among the other commands.
fn typed_then(setting: Setting, case: &Case, last: &[&str]) -> (Home, String) {
    let home = Home::new();
    let mut lines: Vec<&str> = OTHERS.to_vec();
    lines.push(&case.setup);
    lines.push(&case.typed);
    lines.extend(last);
    let history = home.session(setting, &lines);
    (home, history)
}

/// One row of the table: `Ok` if the history is as wanted.
fn row(setting: Setting, case: &Case) -> Result<String, String> {
    let at = format!("{:<52} {:<20}", setting.label(), case.name);
    let (_, control) = typed_then(setting, case, &["true"]);
    if !control.contains(W) {
        return Err(format!("{at} CONTROL: the line did not reach the file"));
    }
    let recipe = printed_recipe(case, setting.shell);
    assert!(!recipe.contains(W), "{recipe}");
    let (home, history) = typed_then(setting, case, &[&recipe]);
    let holders = home.holders();
    let kept = KEPT.iter().filter(|k| history.contains(*k)).count();
    let state = if holders.is_empty() { "gone" } else { "LEFT" };
    let line = format!("{at} {state} others={kept}");
    let old = !home.leftovers().is_empty();
    if holders.is_empty() == case.stays || kept != KEPT.len() || old {
        Err(format!(
            "{line} beside={old} holders={holders:?}\n  steps: {recipe}\n  history:\n{history}"
        ))
    } else {
        Ok(line)
    }
}

#[test]
fn the_printed_steps_take_the_secret_out_of_the_history() {
    let cases = cases();
    let rows: Vec<Result<String, String>> = std::thread::scope(|s| {
        let cases = &cases;
        let running: Vec<_> = settings()
            .into_iter()
            .map(|setting| {
                s.spawn(move || cases.iter().map(|c| row(setting, c)).collect::<Vec<_>>())
            })
            .collect();
        running
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    for line in rows.iter().flatten() {
        println!("{line}");
    }
    let bad: Vec<&String> = rows.iter().filter_map(|r| r.as_ref().err()).collect();
    assert!(
        bad.is_empty(),
        "{} of {} rows are wrong; the first:\n{}\n\nall:\n{}",
        bad.len(),
        rows.len(),
        bad[0],
        bad.iter()
            .map(|b| b.lines().next().unwrap())
            .collect::<Vec<_>>()
            .join("\n")
    );
}

/// The way out that the text names for a line without the tool's name: the steps again, with a
/// word of that line in place of the name.
#[test]
fn a_line_without_the_name_goes_by_another_of_its_words() {
    let alias = cases().into_iter().find(|c| c.name == "alias").unwrap();
    for setting in settings() {
        let recipe = printed_recipe(&alias, setting.shell);
        let again = recipe.replace(&format!("){TOOL}("), ")m9(");
        assert_ne!(again, recipe, "{recipe}");
        let (home, history) = typed_then(setting, &alias, &[&again]);
        assert!(
            home.holders().is_empty(),
            "{}: {again}\n{history}",
            setting.label()
        );
        for k in KEPT {
            assert!(history.contains(k), "{}: {history}", setting.label());
        }
    }
}

/// The settings for the rows about the history file itself. Each shell here writes a line into
/// the file as it is typed, so the secret is in the file that a link leads to.
fn file_settings() -> Vec<Setting> {
    settings()
        .into_iter()
        .filter(|s| !s.posix)
        .filter(|s| {
            matches!(
                (s.shell, s.opts),
                (
                    Shell::Bash,
                    "shopt -s histappend; PROMPT_COMMAND='history -a'"
                ) | (Shell::Zsh, "setopt inc_append_history share_history")
            )
        })
        .collect()
}

fn plain_case() -> Case {
    cases().into_iter().find(|c| c.name == "plain").unwrap()
}

#[cfg(unix)]
fn mode(p: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).unwrap().permissions().mode() & 0o777
}

/// A history file that is a link, has a blank in its name, or is written by a shell with
/// `noclobber`: the secret leaves the file itself, the mode 0600 stays, and the rest is as it was.
#[test]
fn the_history_file_stays_what_it_was() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let case = plain_case();
    let mut bad = Vec::new();
    // Under every setting, also those that write the line only when the shell exits.
    for setting in settings().into_iter().filter(|s| !s.posix) {
        let recipe = printed_recipe(&case, setting.shell);
        // (row, HISTFILE, where the link leads to, extra first line, mode)
        for (row, name, target, first, wanted) in [
            ("link", "history", Some("real"), "", 0o600),
            (
                "link in its own folder",
                "links/history",
                Some("../dots/history"),
                "",
                0o600,
            ),
            ("noclobber", "history", None, "set -o noclobber", 0o600),
            ("a blank in the name", "my history", None, "", 0o600),
        ] {
            let mut home = Home::new();
            home.name = name;
            let root = home.dir.path().to_path_buf();
            std::fs::create_dir_all(root.join("links")).unwrap();
            std::fs::create_dir_all(root.join("dots")).unwrap();
            let history = home.history();
            let real = match target {
                Some(t) => {
                    symlink(t, &history).unwrap();
                    history.parent().unwrap().join(t)
                }
                None => history.clone(),
            };
            std::fs::write(&real, "").unwrap();
            std::fs::set_permissions(&real, std::fs::Permissions::from_mode(wanted)).unwrap();
            let mut lines: Vec<&str> = vec![first];
            lines.extend(OTHERS);
            lines.push(&case.typed);
            lines.push(&recipe);
            let after = home.session(setting, &lines);

            let mut wrong = Vec::new();
            if !home.holders().is_empty() {
                wrong.push(format!("the secret is in {:?}", home.holders()));
            }
            if target.is_some() && !history.is_symlink() {
                wrong.push("the link is gone".to_string());
            }
            if !home.leftovers().is_empty() {
                wrong.push(format!("left beside: {:?}", home.leftovers()));
            }
            if mode(&real) != wanted {
                wrong.push(format!("mode {:o}", mode(&real)));
            }
            let kept = KEPT.iter().filter(|k| after.contains(*k)).count();
            if kept != KEPT.len() {
                wrong.push(format!("others={kept}"));
            }
            let line = format!("{:<52} {row:<24} {}", setting.label(), wrong.join("; "));
            println!("{line}");
            if !wrong.is_empty() {
                bad.push(line);
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The part of the printed line in parentheses that writes the file: run as printed, on a
/// prepared history file.
fn rewrite_of(recipe: &str) -> &str {
    let from = recipe.find("(umask 077; ").expect("no (umask 077; …) part");
    let end = "fi)";
    let to = from + recipe[from..].find(end).unwrap() + end.len();
    &recipe[from..to]
}

/// A directory with one program in it, a shell script.
fn shim(home: &Path, name: &str, body: &str) -> PathBuf {
    let dir = home.join("fail");
    std::fs::create_dir_all(&dir).unwrap();
    let status = Command::new("sh")
        .arg("-c")
        .arg("printf '#!/bin/sh\\n%s\\n' \"$1\" > \"$2\" && chmod +x \"$2\"")
        .args(["sh", body, name])
        .current_dir(&dir)
        .status()
        .unwrap();
    assert!(status.success());
    dir
}

/// What the steps do when `sed` fails, when the disk takes no more while `sed` writes, and when
/// copying the cleaned lines back fails.
#[test]
fn a_step_that_fails_loses_no_history() {
    let case = plain_case();
    for setting in file_settings() {
        let shell = setting.program().unwrap();
        let recipe = printed_recipe(&case, setting.shell);
        let rewrite = rewrite_of(&recipe);
        // 4000 lines of other commands, and one to remove, in the form of each shell.
        let mut before = String::new();
        for n in 0..4000 {
            if setting.shell == Shell::Bash {
                before.push_str(&format!("#{}\n", 1_700_000_000 + n));
            }
            before.push_str(&format!("echo keep-{n}\n"));
        }
        let cleaned = before.clone();
        if setting.shell == Shell::Bash {
            before.push_str("#1700009999\n");
        }
        before.push_str(&format!("{TOOL} '{W}'\n"));

        for row in [
            "sed fails",
            "the disk is full for sed",
            "the copy back fails",
        ] {
            let home = Home::new();
            let history = home.history();
            std::fs::write(&history, &before).unwrap();
            let mut script = rewrite.to_string();
            let mut path = "/usr/bin:/bin".to_string();
            match row {
                "sed fails" => {
                    let d = shim(home.dir.path(), "sed", "echo half; exit 1");
                    path = format!("{}:{path}", d.display());
                }
                // A file may not grow past a few blocks: the write fails, as on a full disk.
                "the disk is full for sed" => {
                    script = format!("trap '' XFSZ; ulimit -f 8; {script}")
                }
                _ => {
                    let d = shim(home.dir.path(), "cat", "exit 1");
                    path = format!("{}:{path}", d.display());
                }
            }
            let out = Command::new(shell)
                .args(if setting.shell == Shell::Zsh {
                    ["-f", "-c"]
                } else {
                    ["--norc", "-c"]
                })
                .arg(&script)
                .env_clear()
                .env("PATH", path)
                .env("HOME", home.dir.path())
                .env("HISTFILE", &history)
                .stdin(Stdio::null())
                .output()
                .unwrap();
            let at = format!("{} {row}: {script}\n{out:?}", setting.label());
            let now = std::fs::read_to_string(&history).unwrap();
            let beside = home.leftovers();
            if row == "the copy back fails" {
                // The file is empty by then, so the cleaned lines must stay.
                assert_eq!(beside.len(), 1, "{at}");
                assert_eq!(
                    std::fs::read_to_string(&beside[0]).unwrap(),
                    cleaned,
                    "{at}"
                );
                assert_eq!(mode(&beside[0]), 0o600, "{at}");
            } else {
                assert!(
                    now == before,
                    "{at}\nthe history changed, {} bytes",
                    now.len()
                );
                assert!(beside.is_empty(), "{at}\n{beside:?}");
            }
            println!("{:<52} {row:<24} ok", setting.label());
        }
    }
}

/// The whole printed line, in the shell, with a `sed` that fails: the entry is still there, and
/// so is everything else.
#[test]
fn the_whole_line_with_a_sed_that_fails_keeps_the_history() {
    let case = plain_case();
    for setting in file_settings() {
        let recipe = printed_recipe(&case, setting.shell);
        let home = Home::new();
        let shims = shim(home.dir.path(), "sed", "exit 1");
        let mut lines: Vec<&str> = OTHERS.to_vec();
        lines.push(&case.typed);
        lines.push(&recipe);
        let after = home.session_with(setting, &lines, Some(&shims));
        assert!(after.contains(W), "{}: {after}", setting.label());
        for k in KEPT {
            assert!(after.contains(k), "{}: {after}", setting.label());
        }
        assert!(home.leftovers().is_empty(), "{:?}", home.leftovers());
    }
}

/// A folder that takes no new file: nothing can be written beside the history file, so nothing is
/// taken out of it and nothing is lost.
#[test]
fn a_folder_that_takes_no_new_file_loses_no_history() {
    use std::os::unix::fs::PermissionsExt;
    let case = plain_case();
    for setting in file_settings() {
        let recipe = printed_recipe(&case, setting.shell);
        let mut home = Home::new();
        home.name = "locked/history";
        let locked = home.dir.path().join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::write(home.history(), "").unwrap();
        let lock = format!("chmod 500 '{}'", locked.display());
        let mut lines: Vec<&str> = OTHERS.to_vec();
        lines.extend([case.typed.as_str(), &lock, &recipe]);
        let after = home.session(setting, &lines);
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(after.contains(W), "{}: {after}", setting.label());
        for k in KEPT {
            assert!(after.contains(k), "{}: {after}", setting.label());
        }
        assert!(home.leftovers().is_empty(), "{:?}", home.leftovers());
    }
}
