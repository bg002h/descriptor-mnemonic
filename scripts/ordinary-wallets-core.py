#!/usr/bin/env python3
"""Hold `md` and `me` to ordinary wallets: none is refused because of its keys, and
every address is Bitcoin Core's.

Half of the wallets are descriptors and setup files as Bitcoin Core, Sparrow, Specter
and Coldcard write them; they go through `md decompose` and `me sysw pack`. The other
half are templates of the wallets that Liana, Nunchuk, Bitcoin Core and `md` make
(multisigs of every kind, a recovery path after a wait, taproot trees); they go through
`md encode`, `md address`, `me bundle` and `me sysw pack`.

In a third or more one person holds several keys: accounts of one seed, one account key
at steps that never meet (<0;1> and <2;3>), or an account key beside a child of it.
Core says that no two keys of a wallet ever meet, or the wallet is not used.

It counts:
  same       the first two addresses of both chains are Core's
  refused    with the first words of the refusal. A refusal that says "same key" is a
             fault of the rule; the released `md` and `me` (--old-md, --old-me) are
             asked about every other one, and must refuse the same wallet

Keys come from the seed of the run and hold nothing; signet.

Usage: scripts/ordinary-wallets-core.py <new-datadir> <count> <seed>
           --md <md> --me <me> --old-md <md> --old-me <me> [--keep <rows.tsv>]
--keep writes a line per wallet: kind, how its keys are held, text, the --key values,
the four addresses. Needs bitcoind (31.1) on PATH.
"""

import argparse
import collections
import concurrent.futures
import importlib
import json
import os
import random
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
lib = importlib.import_module("gen-same-key")
HARD = lib.HARD
NUMS = "50929b74c1a04954b78b4b6035e97a5e078a5a0f28ec96d547bfee9ace803ac0"
HOW = ["people", "people", "people", "accounts", "accounts", "branches", "child"]


def hard(*numbers):
    return tuple(n + HARD for n in numbers)


def path_text(path, mark):
    return "/".join(f"{n - HARD}{mark}" if n >= HARD else str(n) for n in path)


class Seat:
    def __init__(self, person, path, steps):
        self.fp = lib.hashlib.new("ripemd160", lib.hashlib.sha256(person.pub).digest()).hexdigest()[:8]
        self.path, self.steps = path, steps
        for n in path:
            person = person.child(n)
        self.key = person.tpub

    def text(self, mark):
        return f"[{self.fp}/{path_text(self.path, mark)}]{self.key}{self.steps}"


def draw_seats(r, people, n, account, steps):
    """`n` keys: of n people, of one person, or some of each."""
    how = r.choice(HOW)
    if "<" not in steps and how == "branches":
        how = "accounts"
    if how == "people" or n == 1:
        return "people", [Seat(p, account(0), steps) for p in r.sample(people, n)]
    owners = r.sample(people, max(1, r.randrange(1, n)))
    seats, held = [], collections.Counter()
    for i in range(n):
        who = i % len(owners)
        k = held[who]
        held[who] += 1
        if how == "accounts":
            seats.append(Seat(owners[who], account(k), steps))
        elif how == "branches":
            seats.append(Seat(owners[who], account(0), f"/<{2 * k};{2 * k + 1}>/*"))
        else:
            # The key of X/7 beside X/<0;1>/*: no address of X uses it.
            seats.append(Seat(owners[who], account(0) + ((6 + k,) if k else ()), steps))
    r.shuffle(seats)
    return how, seats


def draw_descriptor(r, people):
    kind = r.choice(["sparrow", "sparrow", "core", "json", "sh", "shwsh", "coldcard", "no steps"])
    n = r.choice([2, 2, 3, 3, 3, 4, 5, 5, 7, 9, 12, 15])
    m = r.randint(1, n)
    account = lambda a: hard(48, 1, a, 2)
    if kind == "shwsh":
        account = lambda a: hard(48, 1, a, 1)
    if kind == "sh":
        account = lambda a: hard(45) + ((a,) if a else ())
    steps = {"core": r.choice(["/0/*", "/1/*"]), "no steps": "", "coldcard": ""}.get(kind, "/<0;1>/*")
    how, seats = draw_seats(r, people, n, account, steps)
    whole = [s.key + (s.steps or "/<0;1>/*") for s in seats]
    wrap = {"sh": "sh(sortedmulti(%s))", "shwsh": "sh(wsh(sortedmulti(%s)))"}.get(kind, "wsh(sortedmulti(%s))")
    judged = wrap % f"{m},{','.join(whole)}"
    if kind == "coldcard":
        text = f"# Coldcard Multisig setup file\n#\nName: CC-{m}-of-{n}\nPolicy: {m} of {n}\nFormat: P2WSH\n\n"
        for s in seats:
            text += f"Derivation: m/{path_text(s.path, chr(39))}\n{s.fp.upper()}: {s.key}\n\n"
        return kind, how, text, [], judged, whole
    mark, checked = r.choice("hh'"), r.random() < 0.7
    text = wrap % f"{m},{','.join(s.text(mark) for s in seats)}"
    text = lib.checksum(text) if checked else text
    if kind == "json":
        text = json.dumps({"label": "Vault", "blockheight": 0, "descriptor": text})
    return kind, how, text, [], judged, whole


def draw_card(r, people):
    wait = r.choice([1, 144, 1008, 4320, 26280, 52560, 65535])
    big = r.choice([2, 2, 3, 3, 4, 5, 7, 9, 12, 15])
    m = lambda n: r.randint(1, n)
    ks = lambda a, b: ",".join(f"@{i}" for i in range(a, b))
    account = lambda a: hard(48, 1, a, 2)
    kind, n, template = r.choice([
        ("wsh sortedmulti", big, f"wsh(sortedmulti({m(big)},{ks(0, big)}))"),
        ("wsh multi", big, f"wsh(multi({m(big)},{ks(0, big)}))"),
        ("sh wsh", big, f"sh(wsh(sortedmulti({m(big)},{ks(0, big)})))"),
        ("sh", big, f"sh(sortedmulti({m(big)},{ks(0, big)}))"),
        ("pkh", 1, "pkh(@0)"), ("wpkh", 1, "wpkh(@0)"), ("sh wpkh", 1, "sh(wpkh(@0))"), ("tr", 1, "tr(@0)"),
        ("liana", 2, f"wsh(or_d(pk(@0),and_v(v:pkh(@1),older({wait}))))"),
        ("liana multisig", 5, f"wsh(or_d(multi(2,@0,@1,@2),and_v(v:thresh(2,pkh(@3),a:pkh(@4)),older({wait}))))"),
        ("liana taproot", 4, f"tr({NUMS},{{multi_a(2,@0,@1),and_v(v:multi_a(1,@2,@3),older({wait}))}})"),
        ("liana taproot key", 2, f"tr(@0,and_v(v:pk(@1),older({wait})))"),
        ("tr multi_a", big + 1, f"tr(@0,multi_a({m(big)},{ks(1, big + 1)}))"),
        ("tr sortedmulti_a", big, f"tr({NUMS},sortedmulti_a({m(big)},{ks(0, big)}))"),
        ("decaying", 3, f"wsh(thresh(3,pk(@0),s:pk(@1),s:pk(@2),sln:older({wait})))"),
        ("andor", 3, f"wsh(andor(pk(@0),older({wait}),and_v(v:pk(@1),pk(@2))))"),
        ("tiers", 4, f"tr({NUMS},{{pk(@0),{{and_v(v:pk(@1),older({wait})),and_v(v:multi_a(2,@2,@3),after(1767225600))}}}})"),
        ("choice", 3, f"sh(wsh(or_i(and_v(v:pkh(@0),older({wait})),multi(2,@1,@2))))"),
    ])
    if n == 1:
        account = lambda a: hard({"pkh": 44, "wpkh": 84, "sh wpkh": 49, "tr": 86}[kind], 1, a)
    if kind == "sh wsh":
        account = lambda a: hard(48, 1, a, 1)
    how, seats = draw_seats(r, people, n, account, r.choice(["/<0;1>/*"] * 6 + ["/*"]))
    put = lambda f: re.sub(r"@(\d+)", lambda x: f(int(x[1])), template)
    text = put(lambda i: f"@{i}/{path_text(seats[i].path, chr(39))}{seats[i].steps}")
    whole = [s.key + s.steps for s in seats]
    return kind, how, text, [f"@{i}={s.key}" for i, s in enumerate(seats)], put(lambda i: whole[i]), whole


def run(cmd, given=""):
    p = subprocess.run(cmd, input=given, capture_output=True, text=True)
    return p.returncode, p.stdout, p.stderr


def in_short(said):
    line = next((l for l in said.splitlines() if l.startswith(("md: ", "me: ")) and "read as" not in l and "replaced" not in l), said[:90])
    return re.sub(r"@?\d+", "N", re.sub(r"\[[^]]*\]|[tx]pub\w+|…\w+", "KEY", line))[:110]


class Judge:
    """One wallet through one pair of programs: the addresses by chain, or a refusal."""

    def __init__(self, md, me):
        self.md, self.me = md, me

    def addresses(self, cards, chains):
        got = {}
        for chain in range(chains):
            code, out, err = run([self.md, "address", *cards, "--network", "signet", "--chain", str(chain), "--count", "2"])
            if code:
                return None, "md address", err
            got[chain] = [w for w in out.split() if len(w) > 24]
        return got, "", ""

    def card(self, text, keys, chains):
        """Yields (command, addresses or None, what it said)."""
        code, out, err = run([self.md, "encode", text, "--network", "signet", *[w for k in keys for w in ("--key", k)]])
        if code:
            yield "md encode", None, err
            return
        cards = [w for w in out.split() if w.startswith("md1")]
        got, what, err = self.addresses(cards, chains)
        yield what or "md address", got, err
        given = "\n".join(cards) + "\n"
        code, _, err = run([self.me, "bundle"], given)
        yield "me bundle", None if code else {}, err
        with tempfile.TemporaryDirectory() as d:
            code, _, err = run([self.me, "sysw", "pack", "--no-passphrase", "--expect", "descriptor", "--out", f"{d}/p"], given)
        yield "me pack", None if code else {}, err

    def descriptor(self, text, chains):
        with tempfile.TemporaryDirectory() as d:
            pack = [self.me, "sysw", "pack", "--no-passphrase", "--out", f"{d}/p", "--as"]
            code, _, err = run([*pack, "descriptor"], text + "\n")
            yield "me pack --as descriptor", None if code else {0: re.findall(r"address \d: (\S+)", err)}, err
            code, _, err = run([*pack, "md1"], text + "\n")
            if code:
                yield "me pack --as md1", None, err
            else:
                with open(f"{d}/p", "rb") as f:
                    cards = re.findall(rb"md1[a-z0-9]+", f.read())
                got, what, err2 = self.addresses([c.decode() for c in cards], chains)
                yield (f"{what} on the card of me" if what else "me pack --as md1"), got, err2 if what else err
        if not text.startswith("#"):
            bare = json.loads(text)["descriptor"] if text.startswith("{") else text
            code, _, err = run([self.md, "decompose", bare, "--network", "signet", "--emit", "descriptor"])
            yield "md decompose", None if code else {}, err


def main():
    p = argparse.ArgumentParser(usage=__doc__)
    p.add_argument("datadir")
    p.add_argument("count", type=int)
    p.add_argument("seed", type=int)
    for name in ("--md", "--me", "--old-md", "--old-me"):
        p.add_argument(name, required=True)
    p.add_argument("--keep")
    a = p.parse_args()
    r = random.Random(a.seed)
    people = [lib.Node(int.from_bytes(r.randbytes(32), "big") % lib.N, r.randbytes(32)) for _ in range(24)]
    core = lib.Core(a.datadir, "signet")
    wallets, unused = [], 0
    try:
        while len(wallets) < a.count:
            draw = draw_descriptor if len(wallets) % 2 else draw_card
            kind, how, text, keys, judged, whole = draw(r, people)
            chains = core("getdescriptorinfo", judged).get("multipath_expansion") or [lib.checksum(judged)]
            want = [core("deriveaddresses", c, [0, 1]) for c in chains]
            seen = set()
            for k in whole:
                k = core("getdescriptorinfo", f"pkh({k})")
                for chain, c in enumerate(k.get("multipath_expansion") or [k["descriptor"]] * len(chains)):
                    seen |= {(chain, x) for x in enumerate(core("deriveaddresses", c, [0, 9]))}
            if len(seen) != 10 * len(whole) * len(chains):
                unused += 1
                continue
            wallets.append((kind, how, text, keys, want))
    finally:
        core.stop()

    new, old = Judge(a.md, a.me), Judge(a.old_md, a.old_me)

    def through(judge, w):
        kind, how, text, keys, want = w
        return list(judge.card(text, keys, len(want)) if keys else judge.descriptor(text, len(want)))

    same, refused, faults = collections.Counter(), collections.Counter(), []

    def one(w):
        answers = through(new, w)
        before = {c: got is None for c, got, _ in through(old, w)} if any(g is None for _, g, _ in answers) else {}
        return answers, before

    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        for w, (answers, before) in zip(wallets, pool.map(one, wallets)):
            kind, how, text, keys, want = w
            for command, got, said in answers:
                if got is None:
                    refused[command, how, in_short(said)] += 1
                    if "same key" in said.lower() or "SAME public key" in said or not before.get(command):
                        faults.append(("refused", command, kind, how, in_short(said), text))
                    continue
                if any(got[c] != want[c] for c in got):
                    faults.append(("address", command, kind, how, got, want))
                if "same key" in said.lower():
                    faults.append(("warned", command, kind, how, in_short(said), text))
                same[command, len(got)] += 1
    print(f"{len(wallets)} wallets ({unused} drawn with a key that meets another, not used)")
    print("how the keys are held:", dict(collections.Counter(w[1] for w in wallets)))
    print("kinds:", dict(collections.Counter(w[0] for w in wallets)))
    for (command, chains), n in sorted(same.items()):
        print(f"taken by {command}: {n}" + (f", with Core's first two addresses on {chains} chain(s)" if chains else ""))
    for (command, how, why), n in sorted(refused.items()):
        print(f"refused by {command}, and by the released one: {n} [{how}] {why}")
    print(f"faults: {len(faults)}")
    for f in faults[:12]:
        print(" ", *f)
    if a.keep:
        with open(a.keep, "w") as f:
            for kind, how, text, keys, want in wallets:
                flat = " ".join(x for c in want for x in c)
                f.write("\t".join([kind, how, text.replace("\n", "\\n"), " ".join(keys), flat]) + "\n")
    sys.exit(bool(faults))


if __name__ == "__main__":
    main()
