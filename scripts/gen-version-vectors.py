#!/usr/bin/env python3
"""gen-version-vectors.py: writes the shared version-rule vector file (SPEC_versioning_v0_1.md section 9).

usage: python3 -I gen-version-vectors.py            print the file
       python3 -I gen-version-vectors.py check FILE  exit 1 unless FILE is byte-identical

Its own bit packing and checksum code: it shares nothing with the Rust and Go readers it tests.
Public signet and test-vector data only. Does not cover: word cards, K-of-N shares, chunk-set damage.
"""
import hashlib, sys
A = "qpzry9x8gf2tvdw0s3jn54khce6mua7l"
G = [0x19dc500ce73fde210, 0x1bfae00def77fe529, 0x1fbd920fffe7bee52, 0x1739640bdeee3fdad, 0x07729a039cfc75f5a]
L = [0x3d59d273535ea62d897, 0x7a9becb6361c6c51507, 0x543f9b7e6c38d8a2a0e, 0x0c577eaeccf1990d13c, 0x1887f74f8dc71b10651]
CONST = {"md": 0x0815c07747a3392e7, "mk": 0x1062435f91072fa5c, "mkL": 0x41890d7e441cbe97273, "mr": None,
         "mt": 0x1a2fc877f9528d7c1, "mtL": 0x68bf21dfe54a35f0481, "ms": 0x10ce0795c2fd1e62a}
def poly(hrp, syms, long):
    v = [ord(c) >> 5 for c in hrp] + [0] + [ord(c) & 31 for c in hrp] + syms
    gen, sh = (L, 70) if long else (G, 60)
    r = 1 if hrp == "ms" else 0x23181b3
    for x in v:
        b = r >> sh; r = ((r & ((1 << sh) - 1)) << 5) ^ x
        for i in range(5):
            if b >> i & 1: r ^= gen[i]
    return r
def is_long(hrp, n): return hrp in ("mk", "mt") and n > 93
def key(hrp, long): return hrp + ("L" if long else "")
def unwrap(s):
    hrp, body = s[:2], [A.index(c) for c in s[3:]]
    long = is_long(hrp, len(body)); r = poly(hrp, body, long); k = key(hrp, long)
    if CONST[k] is None: CONST[k] = r
    assert r == CONST[k], (s, hex(r))
    return body[:-(15 if long else 13)]
def wrap(hrp, data):
    long = is_long(hrp, len(data) + 15) and len(data) > 80; n = 15 if long else 13
    r = poly(hrp, data + [0] * n, long) ^ CONST[key(hrp, long)]
    return hrp + "1" + "".join(A[x] for x in data + [r >> 5 * (n - 1 - i) & 31 for i in range(n)])
def bits(syms): return [x >> 4 - i & 1 for x in syms for i in range(5)]
def syms(b): b = b + [0] * (-len(b) % 5); return [int("".join(map(str, b[i:i + 5])), 2) for i in range(0, len(b), 5)]
def num(v, n): return [v >> n - 1 - i & 1 for i in range(n)]
def octets(b): b = b + [0] * (-len(b) % 8); return bytes(int("".join(map(str, b[i:i + 8])), 2) for i in range(0, len(b), 8))
def frombytes(x): return [y >> 7 - i & 1 for y in x for i in range(8)]
def first(s, v): d = unwrap(s); d[0] = v; return wrap(s[:2], d)
def damage(s): i = len(s) - 16; return s[:i] + A[A.index(s[i]) ^ 1] + s[i + 1:]
rows = []
def row(i, fmt, result, strings, text="", corrected=""): rows.append("\t".join((i, fmt, result, ",".join(strings), text, corrected)))
def refuse(f, n, reads): return f"{f} version {n} is not one this release reads (it reads {reads})"
def mix(f, a, b): return f"{f}: the strings say version {a} and their content says version {b}"
def family(f, singles, sets, reads):
    ex = singles[0][1] if singles else None
    for n, s in singles: row(f"{f}-ok-{n}", f, "ok", [s])
    for n, s in sets: row(f"{f}-ok-{n}", f, "ok", s)
    st = sets[0][1]
    for v in range(32):
        if v == reads: continue
        if ex: row(f"{f}-version-{v}-single", f, "version", [first(ex, v)], refuse(f, v, reads))
        row(f"{f}-version-{v}-set", f, "version", [first(x, v) for x in st], refuse(f, v, reads))
        one = first(ex or st[0], v)
        row(f"{f}-repair-{v}", f, "repair", [damage(one)], refuse(f, v, reads), one)
    w = (reads + 1) % 32
    row(f"{f}-version-mixed", f, "version", [st[0], first(st[1], w)] + st[2:], refuse(f, w, reads))

def set38(hrp, content, csid, slices):
    c = len(slices); return [wrap(hrp, syms(num(1, 5) + [1] + num(csid, 20) + num(c - 1, 6) + num(i, 6) + frombytes(s))) for i, s in enumerate(slices)]
def top20(h): return h[0] << 12 | h[1] << 4 | h[2] >> 4
def split(x, n): k = -(-len(x) // n); return [x[i:i + k] for i in range(0, len(x), k)]

MD = {"single": [("pkh", 'md1pqqgqpssfl2l33x0yhyr7'), ("taproot-unspendable", 'md1pqjtvyyy4qqxq7gpzrq3xnz9z8s4kmyv'), ("sh-wsh-multi", 'md1pqggqpsvyxppgq7zvtnska306s')],
      "sets": [("seven-leaves", ['md1pjjgmssq98fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyknln3e23wlfj8', 'md1pjjgmss8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwy8xc4yjngt7zap', 'md1pjjgmss2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqtwlxzhpsjag84'])]}
MR = {"single": [("single", 'mr1pqtz7g65x9ql27ejqpqggqpsfs2ye5hdsqyeeuqdlnd53qja4rke')], "sets": [("two-chunks", ['mr1pjvf9sgqypggyq74anyqq7xna00fvkpcny', 'mr1pjvf9sgxpqsqrqsuygv4yl6qpw9p4y6w']), ("four-chunks", ['mr1p7fstscqypvter2sc5ratmxgqyppqqxpxpgnxjakqqn88sqhs396gdsrcmlymxs6u2gqqqqqqf28yrt26kmge67lc3h', 'mr1p7fstscxqpnvu4yq8afhvsccr4sm84l4ynzdf32dg9uzmsr2fhhftqq2gz7zckz55zefaqh0xfvdjkrvr04wxtaqtyr', 'mr1p7fstscf3hqzqcn7hpj4kuh0gyegac5wxz6zvqqqqqqlmupqdugdknygdf97m9t9nlpd6d355yank43ktwgehxtd27x', 'mr1p7fstscw7x5n7z6d02skps4jqc4q0aaca2tu7z4snrseskl78w6646t5rvph7qxk06h2m645vvd0cqfjfygcweff674'])]}
# A card as mk 0.23.0 and earlier wrote it: version 0 on the strings and in the content.
MK_OLD = ["mk1qpswajpqqsq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3k25gsrttm4zzk4z4",
           "mk1qpswajppsnz4v7cjv3qfjhf76k4t5pt96u0psdrqfqvll8qh7h5athg837pmkf3dh520sknslwyt0"]
MT = ['mt1p64chqq9qqqqgqqqqqqqyqherdfykhhpey6z2cvafak8804qd7g0dl6v8ex9wr2cvky023sdu3a3jt9kk9kf',
      'mt1p64chqq9qqphgdqqqqqqqq0mllllupyqj6vqqqqqqqqzcqpfsw7ph2rt5w54kt768636clsuspvzvuar3fcw',
      'mt1p64chqq9qqzj8yqpnzw4vl2rwffqyqqqqqkqq282yyhc2vavd20hvk94pz39hts3u5s9a0qk4x2af8xrd8hm',
      'mt1p64chqq9qqrqfrnq3qzyp77h37cnxzvwutegzmzy5zrrrfvrpykdfsckvk03dcq6rcjtvlsj20mpprffz3kd',
      'mt1p64chqq9qqylgpzqmhcwhuupdvnrc82rncvzzdahpgjsdwgu52jd7vmxsve9x3w5ujeqyss872ftn0072q8k',
      'mt1p64chqq9qq9qdcc7h75twfxyf340c4sgqzhfdq6xtgt7zhxngpwa049l0z59l6jqcqqqqqq0ynq8mcm0lj0x']
MS = [("entropy", 0, bytes(16)), ("phrase-language", 2, bytes([2]) + bytes([0xBB] * 16)), ("preimage", 3, bytes([0x11] * 32))]
UNKNOWN_FIELD_OLD = "md1yq802guyqqcqgkppfjy723ymkue7kt6"
OLD = [
    ('md1', 'md1qppqqxzxpp29gtcfh4dhmh72l6atuttfxe3cw2xenm'),
    ('md1', 'md1zpfcaqqqqsgqps3ssjs54glaevx4atqmzd8'),
    ('md1', 'md1ypfdsssj5qqcyvvjs495khr3xmjp6j6'),
    ('md1', 'md1gzfdsssjuqqcreyygvauszq6hnnx9up'),
    ('md1', 'md1fgdxlpqpqpm6jzzqqvqpdqw0za5zs4gyy55aq4vsmnhy4s6wyaypu34c7raqu8np'),
    ('md1', 'md13zqf8qqzq2tvyyy4qqxq799p54qz0qhqd9s4pvsa'),
    ('md1', 'md15pfdsssjjtvyyw2sqrqscy9zsn0mkdw0fzr7'),
    ('md1', 'md1cqspqqqq8llllllallllll7c8l0dasq87mmllllllllllllllllllljragqr0cgrmqqqd27xkvgnfxnxy'),
    ('mr1', 'mr1q2qgytesqqs2pprl6hkvsyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc8kym3hjfgx6uc'),
    ('mr1', 'mr1p900ypsw2jqr75mkgvvp6cdn6l6jf3x5c4x5z7pdcp4ymm54sq9yp0pvtp22pv57sthnykxetxytnxjnzflhmv9e'),
    ('mr1', 'mr1zz6qgyq74anyqyzpqqxppsgscql5s73dnnael2'),
    ('mr1', 'mr1r900ypsw2jqr75mkgvvp6cdn6l6jf3x5c4x5z7pdcp4ymm54sq9yp0pvtp22pv57sthnykxetxy346e4pc6elmx6'),
    ('mr1', 'mr1u2qyyter2scsqzpl40veqyppqqxpxpgnxjakqqn88sqhs32rd4eysmyjsmgsss9537dpszy3'),
    ('mr1', 'mr17900ypsw2jqr75mkgvvp6cdn6l6jf3x5c4x5z7pdcp4ymm54sq9yp0pvtp22pv57sthnykxetxyamc3mxuncv3pa'),
    ('mr1', 'mr1lg2c0qsqzsppz7g65xyqps0rl40veqpqcgqpsfs6pz9qu2fc4ycmcsxm3ajxhutn')]

# Rows of the stress test of 2026-12-23 (SPEC_versioning_v0_1.md sections 3 and 9), made by a second program.
MORE = [
    ('mt1-version-2-short', 'mt1', 'version', ['mt1zv5azz4ktdn3s6'], 'mt1 version 2 is not one this release reads (it reads 1)', ''),
    ('md1-content-version-0', 'md1', 'mismatch', ['md1pmx49qsqp8fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyly6sey9n5hvfk', 'md1pmx49qs8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwyw46yqmw0msqsg', 'md1pmx49qs2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqzaahx7uhzn22u'], 'md1: the strings say version 1 and their content says version 0', ''),
    ('mr1-content-version-0', 'mr1', 'mismatch', ['mr1pekdasgqqpggyq74anyqq9mwpm3gqx0ns2', 'mr1pekdasgxpqsqrqsuygvudrzqv4wqz4ea'], 'mr1: the strings say version 1 and their content says version 0', ''),
    ('md1-content-version-31', 'md1', 'mismatch', ['md1pewsxqsra8fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyk47k4ezlck2h0', 'md1pewsxqs8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwyysjzwg3t7tfat', 'md1pewsxqs2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqgc43gdrn8gr8l'], 'md1: the strings say version 1 and their content says version 31', ''),
    ('mr1-content-version-31', 'mr1', 'mismatch', ['mr1p7405sgrupggyq74anyqqqewvsarhqeck0', 'mr1p7405sgxpqsqrqsuygvph0azse2snzdv'], 'mr1: the strings say version 1 and their content says version 31', ''),
    ('md1-version-2-content-version-2', 'md1', 'version', ['md1z6u9lqsqf8fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyq4y88kvzh79z3', 'md1z6u9lqs8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwy3v27xg25v487k', 'md1z6u9lqs2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqayddqdcv4kdyz'], 'md1 version 2 is not one this release reads (it reads 1)', ''),
    ('mr1-version-2-content-version-2', 'mr1', 'version', ['mr1zep6yqgqgpggyq74anyqqn3k4rrl9fsvmz', 'mr1zep6yqgxpqsqrqsuygvdk2mve3gq967u'], 'mr1 version 2 is not one this release reads (it reads 1)', ''),
    ('md1-content-chunk-flag', 'md1', 'any', ['md1pkhn3ssq88fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyd7l0kmnwmtlaf', 'md1pkhn3ss8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwyuf0q96rpmfrer', 'md1pkhn3ss2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqspgnrl3ez2frh'], '', ''),
    ('mr1-content-chunk-flag', 'mr1', 'any', ['mr1puc03qgqxpggyq74anyqqvdu8tchs08ng3', 'mr1puc03qgxpqsqrqsuygv6alndw57dj5tw'], '', ''),
    ('md1-field-4-zero-bits', 'md1', 'field', ['md1pqqgqpsssqzz78wq2v7cky7'], 'md1 field 0x04 is not one this release reads', ''),
    ('md1-field-4-and-5', 'md1', 'field', ['md1pqqgqpsssw22ck6s4q2h6c0xw7'], 'md1 field 0x04 is not one this release reads', ''),
    ('md1-field-1f-after-01', 'md1', 'field', ['md1pqqgqpss95r02m0h0l96muvadhwkj9ljp'], 'md1 field 0x1f is not one this release reads', ''),
    ('md1-repair-field-4', 'md1', 'repair', ['md1pqqgqpss3vqzny2rrs9t6fewgx2'], 'md1 field 0x04 is not one this release reads', 'md1pqqgqpss3vzzny2rrs9t6fewgx2'),
    ('mr1-carried-md1-version-2', 'mr1', 'version', ['mr1pqtz7g65x9ql27ejqzqggqpsfs2ye5hdsqyeeuqtf9hllgeg9cg5'], 'md1 version 2 is not one this release reads (it reads 1)', ''),
    ('ms1-repair-1', 'ms1', 'repair', ['ms10entrspqqqqqqqqqqqqqpqqqqqqqqqqqqqnfqaa294cduns'], 'ms1 version 1 is not one this release reads (it reads 0)', 'ms10entrspqqqqqqqqqqqqqqqqqqqqqqqqqqqnfqaa294cduns'),
    ('ms1-repair-kind-5', 'ms1', 'repair', ['ms10entrsq5qqqqqqqqqqqqpqqqqqqqqqqqqqdz7tc6vdwpzzr'], 'ms1 kind 5 is not one this release reads (it reads 0, 2, 3)', 'ms10entrsq5qqqqqqqqqqqqqqqqqqqqqqqqqqdz7tc6vdwpzzr'),
    ('ms1-version-1-93-characters', 'ms1', 'version', ['ms10entrspqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqfudc74qfalc5u'], 'ms1 version 1 is not one this release reads (it reads 0)', ''),
    ('ms1-version-1-125-characters', 'ms1', 'version', ['ms10entrspqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqrf2df94eyvuq293'], 'ms1 version 1 is not one this release reads (it reads 0)', ''),
    ('ms1-version-1-127-characters', 'ms1', 'version', ['ms10entrspqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqudvl0kgtgnxy6yc'], 'ms1 version 1 is not one this release reads (it reads 0)', ''),
    ('ms1-version-1-48-characters', 'ms1', 'version', ['ms10entrspqqqqqqqqqqqqqqqqqqqqqqqqq9g7s8c4swzz9q'], 'ms1 version 1 is not one this release reads (it reads 0)', ''),
    ('ms1-version-1-46-characters', 'ms1', 'any', ['ms10entrspqqqqqqqqqqqqqqqqqqqqqqq2r9rta93dll5q'], '', ''),
    ('ms1-version-1-96-characters-long', 'ms1', 'any', ['ms10entrspqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq9yx2du6yjt4x42s'], '', ''),
    ('ms1-version-1-kind-5', 'ms1', 'version', ['ms10entrsp5qqqqqqqqqqqqqqqqqqqqqqqqqqxemxrn5c8ej06'], 'ms1 version 1 is not one this release reads (it reads 0)', ''),
    ('ms1-id-hash-version-1', 'ms1', 'version', ['ms10hashspqqqqqqqqqqqqqqqqqqqqqqqqqqqyqam3xllgwa28'], 'ms1 version 1 is not one this release reads (it reads 0)', ''),
    ('ms1-id-hash-kind-5', 'ms1', 'kind', ['ms10hashsq5qqqqqqqqqqqqqqqqqqqqqqqqqq6trd5kk87zrm5'], 'ms1 kind 5 is not one this release reads (it reads 0, 2, 3)', ''),
    ('md1-content-version-2-chunk-flag', 'md1', 'mismatch', ['md1pusakqsqt8fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdyy6dgvnk52c0t3', 'md1pusakqs8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwy4p5ct8e55s6u6', 'md1pusakqs2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqefntdztvdnsxw'], 'md1: the strings say version 1 and their content says version 2', ''),
    ('mr1-content-version-2-chunk-flag', 'mr1', 'mismatch', ['mr1p6c7tqgq2pggyq74anyqqd7e90qfjcr8s6', 'mr1p6c7tqgxpqsqrqsuygvtfd97wd7a0s67'], 'mr1: the strings say version 1 and their content says version 2', ''),
    ('md1-content-version-2-other-set-id', 'md1', 'mismatch', ['md1p3ydzssqf8fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdys87rwfzw7aceq', 'md1p3ydzss8vyyljuqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwyp7s60hyc9k698', 'md1p3ydzss2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqdkhffjkqu4sln'], 'md1: the strings say version 1 and their content says version 2', ''),
    ('mr1-content-version-2-other-set-id', 'mr1', 'mismatch', ['mr1p3ydzsgqgpggyq74anyqqxqcn9gcpnf8xy', 'mr1p3ydzsgxpqsqrqsuygvtaarjundfmf3f'], 'mr1: the strings say version 1 and their content says version 2', ''),
    ('mr1-content-version-2-three-slices', 'mr1', 'any', ['mr1pep6yqsqgpggyq75pudygnymduwhe', 'mr1pep6yqs9anyqyzpqqxekgch9ryf3r', 'mr1pep6yqsgqxppcgsc9uv684k9t3mf4'], '', ''),
    ('md1-version-2-and-damaged-version-1', 'md1', 'any', ['md1zjjgmssq98fdsssj6tvyywtfdssj5kjmpp9ed9kzzwfd9kzzwed9kzz0fdy9x2gk8dl9c5qa', 'md1pjjgmss8vyylquqqczz9fnfghqqqqqx29fnff8qqqqqxv9fnffhqqqqqxwy8xc4yjngt7zap', 'md1pjjgmss2nxj5wqqqqqdq2nxj4wqqqqqdy2nxjkwqqqqqdfxd9wuqqqqq6cqtwlxzhpsjag84'], '', ''),
    ('mr1-version-2-and-damaged-version-1', 'mr1', 'any', ['mr1zjvf9sgqypggyq74anyqqkhzw8ysn260hh', 'mr1pjvf9sgxpqsqqqsuygv4yl6qpw9p4y6w'], '', ''),
    ('md1-field-5-then-4', 'md1', 'field', ['md1pqqgqpss5wg8w2s2gdn5v8vfd'], 'md1 field 0x05 is not one this release reads', ''),
    ('md1-field-4-then-pad', 'md1', 'field', ['md1pqqgqpssswgexqv6cdqsawjd'], 'md1 field 0x04 is not one this release reads', ''),
    ('ms1-id-entr-kind-3', 'ms1', 'any', ['ms10entrsqvqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq58ru5jf4rj2tw'], '', ''),
    ('ms1-id-hash-kind-0', 'ms1', 'any', ['ms10hashsqqqqqqqqqqqqqqqqqqqqqqqqqqqq0mck2082pkd87'], '', '')]

def main():
    unwrap(MR["single"][0][1])
    family("md1", MD["single"], MD["sets"], 1)
    b = bits(unwrap(UNKNOWN_FIELD_OLD))
    while not b[-1]: b.pop()
    known = num(1, 5) + [0] + b[:1] + b[5:]          # new 7-bit header, the old payload bits
    row("md1-field-4-single", "md1", "field", [wrap("md", syms(known))], "md1 field 0x04 is not one this release reads")
    x = octets(known); row("md1-field-4-set", "md1", "field", set38("md", x, top20(hashlib.sha256(x).digest()), split(x, 2)), "md1 field 0x04 is not one this release reads")
    c = MD["sets"][0][1]; j = b"".join(octets(bits(unwrap(y))[38:][: (len(bits(unwrap(y))) - 38) // 8 * 8]) for y in c)
    j2 = bytes([2 << 3 | j[0] & 7]) + j[1:]; n = [(len(bits(unwrap(y))) - 38) // 8 for y in c]; o = 0; sl = []
    for k in n: sl.append(j2[o:o + k]); o += k
    csid = int("".join(map(str, bits(unwrap(c[0]))[6:26])), 2)
    row("md1-content-version-2", "md1", "mismatch", set38("md", j2, csid, sl), mix("md1", 1, 2))
    family("mr1", MR["single"], MR["sets"], 1)
    c = MR["sets"][0][1]; j = b"".join(octets(bits(unwrap(y))[38:][: (len(bits(unwrap(y))) - 38) // 8 * 8]) for y in c)
    j2 = bytes([2 << 3 | j[0] & 7]) + j[1:]; csid = top20(hashlib.sha256(b"mr1/chunks" + j2).digest())
    row("mr1-content-version-2", "mr1", "mismatch", set38("mr", j2, csid, split(j2, len(c))), mix("mr1", 1, 2))
    # mk1: string header [version][type] unchanged; content byte [version:5][fingerprint:1][tie:1][0]
    # (SPEC_mk1_optional_wallet_tie_v0_4.md F1 to F5). The version 0 card gives the fields.
    old = b"".join(octets(bits(d[8:])[: len(bits(d[8:])) // 8 * 8]) for d in map(unwrap, MK_OLD))[:-4]
    assert old[:2] == bytes([4, 1]) and len(old) == 84
    tie, rest, nofp = old[2:6], old[6:], old[10:]
    def content(b, ties): return bytes([b]) + (bytes([len(ties)]) + b"".join(ties) if b >> 1 & 1 else b"") + (rest if b >> 2 & 1 else nofp)
    def mk(v, z, tail=None, csid=None):
        h = hashlib.sha256(z).digest(); x = z + (tail or h[:4]); n = top20(h) if csid is None else csid; k = -(-len(x) // 53)
        return [wrap("mk", [v, 1] + [n >> q & 31 for q in (15, 10, 5, 0)] + [k - 1, i] + syms(frombytes(x[53 * i: 53 * i + 53]))) for i in range(k)]
    def mk_single(v, t, z): return wrap("mk", [v, t] + syms(frombytes(z)))
    assert mk(0, old) == MK_OLD
    card = content(0x0e, [tie]); other = bytes([0x22, 0x22, 0x33, 0x44]); short = card[:40]
    family("mk1", [], [("set", mk(1, card))], 1)
    row("mk1-ok-tied-no-fingerprint", "mk1", "ok", mk(1, content(0x0a, [tie])))
    row("mk1-ok-untied", "mk1", "ok", mk(1, content(0x0c, [])))
    row("mk1-ok-untied-no-fingerprint", "mk1", "ok", mk(1, content(0x08, [])))
    row("mk1-ok-two-ties", "mk1", "ok", mk(1, content(0x0e, [tie, other])))
    row("mk1-ok-255-ties", "mk1", "ok", mk(1, content(0x0e, [bytes([i, 1, 2, 3]) for i in range(255)])))
    for n, z in (("tied", content(0x0e, [])), ("tied-no-fingerprint", content(0x0a, []))):
        row(f"mk1-tie-count-0-{n}", "mk1", "tie", mk(1, z), "mk1: the card says that it names a wallet, and names none")
    for n, t in (("descending", [other, tie]), ("twice", [tie, tie]), ("last-two-descending", [tie, bytes([0x33] * 4), other])):
        row(f"mk1-ties-{n}", "mk1", "tie", mk(1, content(0x0e, t)), "mk1: the wallets on the card are not in order")
    for v in range(32):
        if v != 1: row(f"mk1-content-version-{v}", "mk1", "mismatch", mk(1, bytes([v << 3 | 6]) + card[1:]), mix("mk1", 1, v))
    for b in (0x09, 0x0b, 0x0d, 0x0f): row(f"mk1-content-reserved-{b:02x}", "mk1", "reserved", mk(1, content(b, [tie])), "mk1: reserved bits are not 0")
    def kind(t): return f"mk1 type {t} is not one this release reads (it reads 0, 1)"
    for t in (2, 31): row(f"mk1-type-{t}", "mk1", "kind", [mk_single(1, t, short)], kind(t))
    row("mk1-version-0-single", "mk1", "version", [mk_single(0, 0, old[:40])], refuse("mk1", 0, 1))
    row("mk1-version-0-type-31", "mk1", "version", [mk_single(0, 31, old[:40])], refuse("mk1", 0, 1))
    row("mk1-single-content-version-0", "mk1", "mismatch", [mk_single(1, 0, old[:40])], mix("mk1", 1, 0))
    row("mk1-version-0-content-version-0", "mk1", "version", MK_OLD, refuse("mk1", 0, 1))
    row("mk1-content-version-2-reserved-1", "mk1", "mismatch", mk(1, bytes([2 << 3 | 7]) + card[1:]), mix("mk1", 1, 2))
    row("mk1-content-version-2-hash-wrong", "mk1", "any", mk(1, bytes([2 << 3 | 6]) + card[1:], bytes(4)))
    one = mk_single(1, 5, short[:28]); row("mk1-repair-type-5", "mk1", "repair", [damage(one)], kind(5), one)
    nine = unwrap(mk(1, card)[0]); nine[1] = 9
    row("mk1-type-9-with-chunk-of-another-set", "mk1", "kind", [wrap("mk", nine), mk(1, card, csid=0x54321)[1]], kind(9))
    row("mk1-type-9-three-symbols", "mk1", "kind", [wrap("mk", [1, 9, 9])], kind(9))
    family("mt1", [], [("set", MT)], 1)
    def ms(byte, rest): return wrap("ms", [A.index(q) for q in "0entrs"] + syms(frombytes(bytes([byte]) + rest)))
    def ms_t(tag, byte, rest): return wrap("ms", [A.index(q) for q in "0" + tag + "s"] + syms(frombytes(bytes([byte]) + rest)))
    for n, k, d in MS: row(f"ms1-ok-{n}", "ms1", "ok", [ms_t("hash" if k == 3 else "entr", k, d)])
    for v in range(1, 32): row(f"ms1-version-{v}", "ms1", "version", [ms(v << 3, MS[0][2])], refuse("ms1", v, 0))
    for k in (1, 4, 5, 6, 7): row(f"ms1-kind-{k}", "ms1", "kind", [ms(k, MS[0][2])], f"ms1 kind {k} is not one this release reads (it reads 0, 2, 3)")
    for m in (33, 40): row(f"ms1-version-1-length-{m}", "ms1", "version", [ms(1 << 3, bytes(m))], refuse("ms1", 1, 0))
    row("ms1-kind-1-length-40", "ms1", "kind", [ms(1, bytes(40))], "ms1 kind 1 is not one this release reads (it reads 0, 2, 3)")
    row("ms1-kind-0-length-40", "ms1", "any", [ms(0, bytes(40))])
    row("ms1-bip93-seed", "ms1", "any", ["ms10testsxxxxxxxxxxxxxxxxxxxxxxxxxx4nzvca9cmczlw"])
    for n, t in OLD:
        f, v = t[:3], A.index(t[3]); row(f"{f}-old-{v}", f, "version" if v != 1 else "any", [t], refuse(f, v, 1) if v != 1 else "")
    for m in MORE: row(*m)
    return ("# version rule vectors, format 1 (SPEC_versioning_v0_1.md section 9). Written by gen-version-vectors.py: do not edit.\n"
            "# id\tformat\tresult\tstrings (comma)\tcodec sentence\tcorrected string (repair rows)\n" + "\n".join(rows) + "\n")
if __name__ == "__main__":
    out = main()
    if len(sys.argv) == 1: sys.stdout.write(out)
    elif len(sys.argv) == 3 and sys.argv[1] == "check":
        same = open(sys.argv[2], encoding="utf-8").read() == out; print(f"{len(rows)} rows, {'same' if same else 'DIFFERENT'}"); sys.exit(0 if same else 1)
    else: print(__doc__.split(chr(10) + chr(10))[1], file=sys.stderr); sys.exit(2)
