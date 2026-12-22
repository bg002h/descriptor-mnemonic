#!/usr/bin/env python3
"""Echo probe for spec-md-echo-1208 (Claude Opus 5.5, claude-opus-5-5).

Runs <binary> over the argv SLOTS of the architect's crates/md-cli/tests/no_argv_echo.rs (29, copied verbatim)
and the FILE/stdin slots of this spec (a token T placed in a file the command reads, or on its stdin), for the
6 phrase forms and the 24 xorshift tokens of seed 0x1208c1a9ec43 (the generator of no_argv_echo.rs, ported).
Each run: fresh dir under /scratch/cache/spec-md-echo-1208/run, stdin /dev/null unless the slot pipes T, env
without DISPLAY/WAYLAND_DISPLAY, nothing else set.
Usage: probe.py <binary> <out.jsonl>
Writes one JSON object per run: kind (argv|file), slot, token index, token, rc, stdout, stderr, wrote (files
left in the dir besides the input file)."""
import json, os, shutil, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor

BIN = os.path.abspath(sys.argv[1])
OUT = sys.argv[2]
RUN = "/scratch/cache/spec-md-echo-1208/run"
os.makedirs(RUN, exist_ok=True)
ENV = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")}
X = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc"
# Keyless card of `md encode 'wsh(pk(@0/<0;1>/*))' --path bip48` (base f3d27df4).
C = "md1pqztvyyy4qqxpzsdllwl0fk9k6rx"

ARGV_SLOTS = [
    "{T}", "help {T}", "--{T}", "encode --{T}", "encode {T}", "encode wsh(pk(@0/<0;1>/*),{T})",
    "encode wsh(pk(@0/{T}/*))", "encode wsh(pk(@0/<0;1>/*)) --network {T}",
    "encode wsh(pk(@0/<0;1>/*)) --context {T}", "encode wsh(pk(@0/<0;1>/*)) --key @0={T}",
    "encode wsh(pk(@0/<0;1>/*)) --key @0={X} --path {T}",
    "encode wsh(pk(@0/<0;1>/*)) --key @0={X} --fingerprint @0={T}",
    "encode --from-policy pk({T}) --context tap", "encode wsh(pk(@0/<0;1>/*)) --out nodir/{T}",
    "encode --in {T}", "decode {T}", "inspect {T}", "descriptor {T}",
    "descriptor --template {T} --key @0={X}", "address {T}",
    "compose --wrapper {T} --scheme plain-multisig,2of3", "compose --wrapper wsh --scheme {T}",
    "compose --wrapper wsh --scheme kofn-recovery,2of3,older={T}", "compose --wrapper wsh --spend-path {T}",
    "shape-key --descriptor {T}", "decompose {T}", "decompose wsh(pk([aabbccdd/{T}]{X}/<0;1>/*))",
    "decompose --in nodir/{T}", "repair {T}",
    # {TS}: T split on spaces into separate arguments (the joined-span rule).
    "decompose {TS}", "descriptor {TS}", "address {TS}", "encode {TS}", "shape-key {TS}",
    "compile --context tap {TS}", "repair {TS}", "decode {TS}",
]
# (argv, content, via): via "file" writes content to t.txt; "stdin" pipes it.
FILE_SLOTS = [
    ("encode --in t.txt", "{T}", "file"),
    ("encode --in t.txt", "wsh(pk(@0/<0;1>/*),{T})", "file"),
    ("decode --in t.txt", "{T}", "file"),
    ("inspect --in t.txt", "{T}", "file"),
    ("bytecode --in t.txt", "{T}", "file"),
    ("verify --template wsh(pk(@0/<0;1>/*)) --in t.txt", "{T}", "file"),
    ("repair --in t.txt", "{T}", "file"),
    ("decode -", "{T}", "stdin"),
    ("inspect -", "{T}", "stdin"),
    ("bytecode -", "{T}", "stdin"),
    ("verify --template wsh(pk(@0/<0;1>/*)) -", "{T}", "stdin"),
    ("repair -", "{T}", "stdin"),
    ("descriptor --template wsh(pk(@0/<0;1>/*)) --key @0=[aabbccdd/48h/0h/0h/2h]{X} --verify-against t.txt", "{T}", "file"),
    ("decompose --in t.txt", "{T}", "file"),
    ("decompose --in t.txt", "wsh(pk([aabbccdd/{T}]{X}/<0;1>/*))", "file"),
    ("decompose -", "{T}", "stdin"),
    ("decompose -", "wsh(pk([aabbccdd/{T}]{X}/<0;1>/*))", "stdin"),
    ("descriptor {C} --from-mk1-file t.txt", "{T}", "file"),
    ("address {C} --from-mk1-file t.txt", "{T}", "file"),
    ("descriptor {C} --from-mk1-file t.txt", "# a comment\n{T}", "file"),
]
PHRASES = [
    "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
    "あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あおぞら",
    "ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco ábaco abierto",
    "的 的 的 的 的 的 的 的 的 的 的 在",
    "abandon.abandon.abandon.7.7.7",
    "legal winner thank year wave sausage worth useful legal winner thank yellow",
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    "abnadon abandon abandon abandon abandon abandn abandon abandon abandon abandon abandon about",
    "abandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabout",
    "AbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbout",
    "aba aba aba aba aba aba aba aba aba aba aba abo",
    "abandon-abandon-abandon-abandon-abandon-abandn-abandon-abandon-abandon-abandon-abndon-about",
]


def random_tokens():
    M = (1 << 64) - 1
    x = 0x1208C1A9EC43
    alphabet = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789     .,_+:@%^"

    def nxt():
        nonlocal x
        x ^= (x << 13) & M
        x ^= x >> 7
        x ^= (x << 17) & M
        return x

    out = []
    for _ in range(24):
        n = 12 + nxt() % 40
        body = "".join(chr(alphabet[nxt() % len(alphabet)]) for _ in range(n))
        out.append("zq" + body.strip() + "q")
    return out


TOKENS = PHRASES + random_tokens()


def sub(s, t):
    return s.replace("{T}", t).replace("{X}", X).replace("{C}", C)


jobs = []
for i, t in enumerate(TOKENS):
    for s in ARGV_SLOTS:
        jobs.append(("argv", s, i, t, None, None))
    for (s, content, via) in FILE_SLOTS:
        jobs.append(("file", f"{s} <{via}: {content}>", i, t, sub(content, t), via))


def run(job):
    kind, slot, i, t, content, via = job
    d = tempfile.mkdtemp(dir=RUN)
    if kind == "argv":
        args = []
        for w in slot.split(" "):
            args += t.split() if w == "{TS}" else [sub(w, t)]
        stdin_data = None
    else:
        args = [sub(w, t) for w in slot.split(" <")[0].split(" ")]
        stdin_data = content + "\n" if via == "stdin" else None
        if via == "file":
            with open(os.path.join(d, "t.txt"), "w") as f:
                f.write(content + "\n")
    try:
        r = subprocess.run([BIN, *args], cwd=d, capture_output=True, text=True, errors="replace",
                           input=stdin_data, stdin=None if stdin_data is not None else subprocess.DEVNULL,
                           env=ENV, timeout=30)
        out, err, rc = r.stdout, r.stderr, r.returncode
    except subprocess.TimeoutExpired:
        out, err, rc = "", "", "timeout"
    wrote = sorted(n for n in os.listdir(d) if n != "t.txt")
    shutil.rmtree(d, ignore_errors=True)
    return {"kind": kind, "slot": slot, "i": i, "token": t, "rc": rc, "stdout": out, "stderr": err, "wrote": wrote}


with ThreadPoolExecutor(16) as ex:
    res = list(ex.map(run, jobs))
with open(OUT, "w") as fo:
    for r in res:
        fo.write(json.dumps(r) + "\n")
print(f"tokens {len(TOKENS)}, argv slots {len(ARGV_SLOTS)}, file slots {len(FILE_SLOTS)}, runs {len(res)}")
