#!/usr/bin/env python3
"""Random wallets and their addresses, as Bitcoin Core gives them.

Writes crates/md-cli/tests/fixtures/core_addresses.tsv, which
crates/md-cli/tests/core_addresses.rs compares `md address`, `md descriptor` and
`md encode` with. Nothing here comes from md: this program derives the keys
(BIP 32, published BIP 39 test phrases, test network) and writes the descriptor
for Core by itself.

    python3 -I scripts/core-addresses.py CORE_BIN_DIR DATA_DIR SEED CASES > FILE

CORE_BIN_DIR holds bitcoind and bitcoin-cli (made with 31.1); DATA_DIR is a new
empty directory for a regtest node without connections, stopped at the end.

Rows, tab separated:
    key   NAME  TPUB                 NAME = phrase letter and path
    at    TEMPLATE  NAMES  CHAIN  INDEX  ADDRESS  ADDRESS
    below TEMPLATE  NAMES  CHAIN  INDEX  ADDRESS  ADDRESS
`at`: each key stands at the end of the path in the template. `below`: at least
one key stands higher, with steps between it and the star; the addresses are
those of the wallet the text describes (the steps derived from the key). CHAIN
is the place in the `<...>`, INDEX the first of two addresses.
"""
import hashlib, hmac, json, random, subprocess, sys

P = 2**256 - 2**32 - 977
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
G = (0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798,
     0x483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8)
B58 = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
PHRASES = {
    "A": "abandon " * 11 + "about",
    "B": "legal winner thank year wave sausage worth useful legal winner thank yellow",
    "C": "letter advice cage absurd amount doctor acoustic avoid letter advice cage above",
    "D": "zoo " * 11 + "wrong",
}


def add(a, b):
    if a is None or b is None:
        return a or b
    if a[0] == b[0]:
        if (a[1] + b[1]) % P == 0:
            return None
        l = 3 * a[0] * a[0] * pow(2 * a[1], -1, P) % P
    else:
        l = (b[1] - a[1]) * pow(b[0] - a[0], -1, P) % P
    x = (l * l - a[0] - b[0]) % P
    return x, (l * (a[0] - x) - a[1]) % P


def mul(k):
    r, pt = None, G
    while k:
        if k & 1:
            r = add(r, pt)
        pt, k = add(pt, pt), k >> 1
    return r


def ser(k):
    x, y = mul(k)
    return bytes([2 + (y & 1)]) + x.to_bytes(32, "big")


def h160(b):
    return hashlib.new("ripemd160", hashlib.sha256(b).digest()).digest()


def b58c(b):
    b += hashlib.sha256(hashlib.sha256(b).digest()).digest()[:4]
    n, s = int.from_bytes(b, "big"), ""
    while n:
        n, r = divmod(n, 58)
        s = B58[r] + s
    return s


def tpub(phrase, path):
    """The master fingerprint and the tpub at `path` (steps with h)."""
    seed = hashlib.pbkdf2_hmac("sha512", PHRASES[phrase].encode(), b"mnemonic", 2048)
    i = hmac.new(b"Bitcoin seed", seed, hashlib.sha512).digest()
    k, c = int.from_bytes(i[:32], "big"), i[32:]
    fp, parent, child = h160(ser(k))[:4], b"\0" * 4, 0
    steps = path.split("/")
    for s in steps:
        child = int(s.rstrip("h")) + (0x80000000 if s[-1] == "h" else 0)
        pub = ser(k)
        data = (b"\0" + k.to_bytes(32, "big") if s[-1] == "h" else pub) + child.to_bytes(4, "big")
        i = hmac.new(c, data, hashlib.sha512).digest()
        parent, k, c = h160(pub)[:4], (int.from_bytes(i[:32], "big") + k) % N, i[32:]
    raw = bytes.fromhex("043587CF") + bytes([len(steps)]) + parent + child.to_bytes(4, "big")
    return fp.hex(), b58c(raw + c + ser(k))


OLDER = [1, 2, 144, 1008, 52560, 65535, 4194305, 4194304 + 4320, 4259839]
AFTER = [1, 700000, 499999999, 500000000, 1767225600, 2147483647]
H32, H20 = "aa" * 31 + "bb", "cc" * 19 + "dd"


def shape(r):
    """Number of keys, script, and the path of an account for it."""
    o, a = r.choice(OLDER), r.choice(AFTER)
    n, t = r.randint(2, 7), r.randint(2, 4)
    k = lambda m: r.randint(1, m)
    ks = lambda m, s=0: ",".join(f"@{i}" for i in range(s, s + m))
    one = f"1h/{r.randint(0, 9)}h"
    many = f"48h/1h/{{}}h/{r.choice([1, 2])}h"
    return r.choice([
        (1, "wpkh(@0)", "84h/" + one), (1, "pkh(@0)", "44h/" + one),
        (1, "sh(wpkh(@0))", "49h/" + one), (1, "tr(@0)", "86h/" + one),
        (1, "wsh(pk(@0))", many), (1, "wsh(pkh(@0))", many),
        (n, f"wsh(multi({k(n)},{ks(n)}))", many), (n, f"wsh(sortedmulti({k(n)},{ks(n)}))", many),
        (n, f"sh(wsh(sortedmulti({k(n)},{ks(n)})))", many), (n, f"sh(wsh(multi({k(n)},{ks(n)})))", many),
        (n, f"sh(sortedmulti({k(n)},{ks(n)}))", many), (n, f"sh(multi({k(n)},{ks(n)}))", many),
        (n, f"wsh(sortedmulti({k(n)},{ks(n)}))", "87h/1h/{}h"),
        (2, "tr(@0,pk(@1))", many), (3, "tr(@0,{pk(@1),pk(@2)})", many),
        (4, "tr(@0,{pk(@1),{pk(@2),pk(@3)}})", many), (4, "tr(@0,{{pk(@1),pk(@2)},pk(@3)})", many),
        (t + 1, f"tr(@0,multi_a({k(t)},{ks(t, 1)}))", many),
        (t + 1, f"tr(@0,sortedmulti_a({k(t)},{ks(t, 1)}))", many),
        (2, f"tr(@0,and_v(v:pk(@1),older({o})))", many),
        (3, f"tr(@0,{{pk(@1),and_v(v:pk(@2),after({a}))}})", many),
        (1, f"wsh(and_v(v:pk(@0),older({o})))", many), (1, f"wsh(and_v(v:pk(@0),after({a})))", many),
        (2, f"wsh(andor(pk(@0),older({o}),pk(@1)))", many),
        (2, f"wsh(or_d(pk(@0),and_v(v:pkh(@1),older({o}))))", many),
        (2, f"wsh(or_i(and_v(v:pkh(@0),older({o})),pk(@1)))", many),
        (3, f"wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after({a}))))", many),
        (1, f"wsh(and_v(v:pk(@0),sha256({H32})))", many), (1, f"wsh(and_v(v:pk(@0),hash160({H20})))", many),
        (1, f"wsh(and_v(v:pk(@0),hash256({H32})))", many), (1, f"wsh(and_v(v:pk(@0),ripemd160({H20})))", many),
        (3, "wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2)))", many),
        (2, f"wsh(thresh(2,pk(@0),s:pk(@1),sln:older({o})))", many),
        (2, f"wsh(and_v(or_c(pk(@0),v:older({o})),pk(@1)))", many),
    ])


def put(script, texts):
    """The script with each placeholder replaced by its own text."""
    for i, text in enumerate(texts):
        script = script.replace(f"@{i}", f"\0{i}\1")
    for i, text in enumerate(texts):
        script = script.replace(f"\0{i}\1", text)
    return script


def main(bins, data, seed, cases):
    cli = [bins + "/bitcoin-cli", "-regtest", "-datadir=" + data, "-rpcport=28997"]

    def core(*a):
        return subprocess.run(cli + list(a), capture_output=True, text=True, check=True).stdout

    subprocess.run([bins + "/bitcoind", "-regtest", "-datadir=" + data, "-rpcport=28997",
                    "-daemonwait", "-listen=0", "-connect=0", "-dnsseed=0", "-fixedseeds=0"],
                   check=True, stdout=sys.stderr)
    r, keys, rows, seen = random.Random(seed), {}, [], set()
    try:
        version = json.loads(core("getnetworkinfo"))["subversion"]
        while len(rows) < cases:
            n, script, account = shape(r)
            kind = r.choice(["at", "at", "below"])
            # The slots of a template need not stand in the order of their numbers.
            order = list(range(n))
            if r.random() < 0.3:
                r.shuffle(order)
            # A key below which the template names steps; at least one in `below`.
            under = r.randrange(n)
            multi = r.choice(["<0;1>", "<0;1>", "<0;1>", "**", "<2;3>", "<1;0>", "<0;1;2>", "<10;11>", ""])
            chains = {"": [None], "**": ["0", "1"]}.get(multi) or multi.strip("<>").split(";")
            tail = {"": "/*", "**": "/**"}.get(multi) or f"/{multi}/*"
            chain, index = r.randrange(len(chains)), r.choice([0, 0, 1, 5, 999, 2147483640])
            typed, given, names = [None] * n, [None] * n, [None] * n
            for place, slot in enumerate(order):
                phrase = r.choice("ABCD")
                path = account.format(r.randint(0, 9))
                steps = ""
                if kind == "below" and (place == under or r.random() < 0.3):
                    steps = "".join(f"/{r.choice([0, 0, 1, 7, 2147483647])}" for _ in range(r.randint(1, 2)))
                elif kind == "at" and path.count("/") == 2 and r.random() < 0.2:
                    path += f"/{r.choice([0, 1, 7])}"
                name = f"{phrase}/{path}"
                if name not in keys:
                    keys[name] = tpub(phrase, path)
                fp, key = keys[name]
                branch = "" if chains[chain] is None else "/" + chains[chain]
                typed[place] = f"@{slot}/{path.replace('h', chr(39))}{steps}{tail}"
                given[place] = f"[{fp}/{path}]{key}{steps}{branch}/*"
                names[slot] = name
            if len(set(names)) < n:
                continue
            template = put(script, typed)
            if (template, chain, index) in seen:
                continue
            seen.add((template, chain, index))
            desc = put(script, given)
            desc += "#" + json.loads(core("getdescriptorinfo", desc))["checksum"]
            two = json.loads(core("deriveaddresses", desc, f"[{index},{index + 1}]"))
            rows.append([kind, template, ",".join(names), str(chain), str(index), *two])
    finally:
        core("stop")
    print(f"# scripts/core-addresses.py, Bitcoin Core {version}, regtest, seed {seed}, {cases} wallets")
    for name in sorted({x for row in rows for x in row[2].split(",")}):
        print("key", name, keys[name][1], sep="\t")
    for row in rows:
        print(*row, sep="\t")


main(sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
