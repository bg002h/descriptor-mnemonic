#!/usr/bin/env python3
"""False-hide / false-keep analysis (spec-md-echo-1208; Claude Opus 5.5, claude-opus-5-5).
Usage: analyze2.py <noscrub.jsonl> <scrub.jsonl> <rows-out.tsv>
Both files come from probe.py over the same job list: <noscrub> from a scratch build whose no_echo::shown returns
the message unchanged (the scrub off, everything else identical), <scrub> from the prototype. A HIDE is each
segment of the noscrub stderr that the scrub replaced by "(not echoed)" (the scrubbed stderr split at "(not
echoed)" is matched against the noscrub stderr as a non-greedy regex; a segment that is itself "(not echoed)" is
clap's, not the scrub's; a row that does not align is counted as unaligned); it is FALSE when its
longest common run with the token T (ignoring case) is shorter than half its length (most of what was hidden is
md's own text). Per kind: rows; ECHO12 (no_argv_echo.rs `echoes` on stdout+stderr of the scrubbed run); STRICT8
(scrubbed stderr shares 8+ characters in a row with T, the fixture xpub removed); rc0; wrote; hides; false hides;
rows whose stdout or rc differ between the two builds (must be 0: the scrub touches error lines only)."""
import json, re, sys

X = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc"
a = [json.loads(l) for l in open(sys.argv[1])]
b = [json.loads(l) for l in open(sys.argv[2])]
assert len(a) == len(b)
out = open(sys.argv[3], "w")


def echoes(text, t):
    text, t = text.lower(), t.lower()
    if len(t) < 12:
        return t in text
    return any(t[i:i + 12] in text for i in range(len(t) - 11))


def lcs(x, y):
    x, y = x.lower(), y.lower()
    best, prev = 0, [0] * (len(y) + 1)
    for i in range(len(x)):
        cur = [0] * (len(y) + 1)
        for j in range(len(y)):
            if x[i] == y[j]:
                cur[j + 1] = prev[j] + 1
                best = max(best, cur[j + 1])
        prev = cur
    return best


stats = {}
for ra, rb in zip(a, b):
    assert (ra["slot"], ra["i"]) == (rb["slot"], rb["i"])
    k, t = rb["kind"], rb["token"]
    s = stats.setdefault(k, dict(rows=0, echo12=0, strict8=0, rc0=0, wrote=0, hides=0, false_hides=0, rc_or_stdout_diff=0))
    s["rows"] += 1
    e12 = echoes(rb["stdout"] + rb["stderr"], t)
    s8 = lcs(rb["stderr"].replace(X, ""), t) >= 8
    s["echo12"] += e12
    s["strict8"] += s8
    s["rc0"] += rb["rc"] == 0
    s["wrote"] += bool(rb["wrote"])
    s["rc_or_stdout_diff"] += (ra["rc"], ra["stdout"]) != (rb["rc"], rb["stdout"])
    fh = []
    pieces = rb["stderr"].split("(not echoed)")
    pat = "(.*?)".join(re.escape(x) for x in pieces)
    mt = re.fullmatch(pat, ra["stderr"], re.S)
    if mt is None:
        s["unaligned"] = s.get("unaligned", 0) + 1
    else:
        for old in mt.groups():
            if old == "(not echoed)":
                continue
            s["hides"] += 1
            if 2 * lcs(old, t) < len(old.strip()):
                s["false_hides"] += 1
                fh.append(old)
    if e12 or s8 or fh or rb["rc"] == 0 or rb["wrote"]:
        first = next((l for l in rb["stderr"].splitlines() if l.strip()), "")
        out.write("\t".join([k, rb["slot"].replace("\n", "\\n"), str(rb["i"]), str(rb["rc"]), f"echo12={int(e12)}",
                             f"strict8={int(s8)}", f"wrote={rb['wrote']}", first[:240],
                             "false-hidden: " + " | ".join(repr(x) for x in fh)[:400]]) + "\n")
for k, s in stats.items():
    print(k, " ".join(f"{x}={y}" for x, y in s.items()))
