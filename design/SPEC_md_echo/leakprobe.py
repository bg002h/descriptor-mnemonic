#!/usr/bin/env python3
"""Leak probe of design/SPEC_v0_15_cli.md R6 (joined and numeric forms). Author: Claude Opus 5.5 (claude-opus-5-5),
architect md-echo-r1, 2026-12-08; extends the r1 reviewer's 1600-run probe.
Phrase forms: every BIP-39 list (bip39-2.2.2) x NFC/NFKD x 8 separator forms x lower/upper case (word 0 x 11 + word 3),
plus numeric forms of public test data (entropy 0x00 x 16 as indices 0-/1-based, padded, numbered; dice; the public
vector entropy 0c1e24e5917779d297e14d45f14e1a1a as hex in several groupings and as binary; a 128-bit decimal).
Sites: 13 (argv, --from-mk1 / --from-mk1-file, stdin, --in files). LEAK = 8 characters in a row of the phrase, case-folded,
appear in stdout+stderr, either as given or JOINED (non-word characters removed), or word 0 appears twice.
Usage: leakprobe.py <md> <out.txt>   (a binary named md; runs in fresh directories under $TMPDIR; reads the BIP-39
lists from the bip39-2.2.2 crate source in ~/.cargo/registry.) Prints the totals line; writes every LEAK line to
out.txt. Does NOT measure false hides (probe.py and analyze2.py do)."""
import glob, os, re, subprocess, sys, tempfile, unicodedata
from concurrent.futures import ThreadPoolExecutor
MD = os.path.abspath(sys.argv[1])
RUN = tempfile.mkdtemp()
ENV = {k: v for k, v in os.environ.items() if k not in ('DISPLAY', 'WAYLAND_DISPLAY')}
C = 'md1pqztvyyy4qqxpzsdllwl0fk9k6rx'
src = sorted(glob.glob(os.path.expanduser('~/.cargo/registry/src/*/bip39-2.2.2/src/language/')))[0]
langs = {}
for f in sorted(os.listdir(src)):
    if f != 'mod.rs':
        ws = re.findall(r'"([^"]+)"', open(src + f, encoding='utf-8').read()); assert len(ws) == 2048; langs[f[:-3]] = ws
seps = {'space': ' ', 'ideo': '　', 'comma': ',', 'dash': '-', 'dot': '.', 'slash': '/', 'semi': ';', 'mixed': None}
forms = []
for lang, ws in langs.items():
    for nf in ('NFC', 'NFKD'):
        for sn, sep in seps.items():
            ph = (' '.join([ws[0]] * 2) + ',' + '-'.join([ws[0]] * 3) + '.' + '　'.join([ws[0]] * 6) + ';' + ws[3]) if sep is None \
                else sep.join([ws[0]] * 11 + [ws[3]])
            ph = unicodedata.normalize(nf, ph)
            for case in ('lower', 'upper'):
                forms.append((f'{lang} {nf} {sn} {case}', ph.upper() if case == 'upper' else ph, unicodedata.normalize(nf, ws[0])))
HEX = '0c1e24e5917779d297e14d45f14e1a1a'
g = lambda s, n, sep: sep.join(s[i:i + n] for i in range(0, len(s), n))
BITS = ''.join(f'{int(c, 16):04b}' for c in HEX)
DICE = '16235416623145263124526314253612435162341526341256312'
num = {
    'idx0': ' '.join(['0'] * 11 + ['3']), 'idx1': ' '.join(['1'] * 11 + ['4']), 'idx0-slash': '/'.join(['0'] * 11 + ['3']),
    'pad4-comma': ','.join(['0001'] * 11 + ['0004']), 'pad4-dash': '-'.join(['0001'] * 11 + ['0004']),
    'pad4-nl': '\n'.join(['0001'] * 11 + ['0004']), 'numbered': ' '.join(f'{i}) 1' for i in range(1, 12)) + ' 12) 4',
    'bracketed': ' '.join(f'[{i}] 0001' for i in range(1, 13)), 'json': '[' + ', '.join(['1'] * 11 + ['4']) + ']',
    'seedqr': '0000' * 11 + '0003', 'dice1': g(DICE, 1, ' '), 'dice5': g(DICE, 5, ' '), 'dice10': g(DICE, 10, ' '),
    'dice-glued': DICE, 'hex8': g(HEX, 8, ' '), 'hex8-dash': g(HEX, 8, '-'), 'hex4': g(HEX, 4, ' '), 'hex1': g(HEX, 1, ' '),
    'hex5': g(HEX, 5, ' '), 'hex-8-8-16': HEX[:8] + ' ' + HEX[8:16] + ' ' + HEX[16:], 'hex3x8': g(HEX[:24], 8, ' '),
    'bin8': g(BITS, 8, ' '), 'bin4': g(BITS, 4, ' '), 'dec128': f'{int(HEX, 16):,}', 'dec128-10': g(str(int(HEX, 16)), 10, ' '),
}
for k, v in num.items():
    for case in ('lower', 'upper'):
        forms.append((f'num {k} {case}', v.upper() if case == 'upper' else v, None))
T = 'wsh(pk(@0/<0;1>/*))'
sites = [  # (name, args(p), file text or None, stdin or None)
    ('spend-path', lambda p: ['compose', '--wrapper', 'wsh', '--spend-path', p], None, None),
    ('decompose', lambda p: ['decompose', p], None, None),
    ('encode-tpl', lambda p: ['encode', 'wsh(pk(@0/<0;1>/*),' + p + ')'], None, None),
    ('older', lambda p: ['compose', '--wrapper', 'wsh', '--scheme', 'kofn-recovery,2of3,older=' + p], None, None),
    ('path', lambda p: ['encode', T, '--path', p], None, None),
    ('from-mk1', lambda p: ['descriptor', C, '--from-mk1', p], None, None),
    ('addr-from-mk1', lambda p: ['address', C, '--from-mk1', p], None, None),
    ('from-mk1-file', lambda p: ['descriptor', C, '--from-mk1-file', 't.txt'], lambda p: p, None),
    ('decompose-stdin', lambda p: ['decompose', '-'], None, lambda p: p),
    ('decompose-in', lambda p: ['decompose', '--in', 't.txt'], lambda p: p, None),
    ('encode-in', lambda p: ['encode', '--in', 't.txt'], lambda p: 'wsh(pk(@0/<0;1>/*),' + p + ')', None),
    ('shape-key', lambda p: ['shape-key', '--descriptor', p], None, None),
    ('decode', lambda p: ['decode', p], None, None),
]
fold = lambda s: unicodedata.normalize('NFC', s).casefold()
joined = lambda s: re.sub(r'[\W]', '', s)


def job(a):
    (label, p, w0), (sn, args, ftext, stdin) = a
    d = tempfile.mkdtemp(dir=RUN)
    if ftext:
        open(os.path.join(d, 't.txt'), 'w', encoding='utf-8').write(ftext(p) + '\n')
    r = subprocess.run([MD] + args(p), cwd=d, capture_output=True, env=ENV,
                       input=(stdin(p) + '\n').encode() if stdin else None, stdin=None if stdin else subprocess.DEVNULL)
    for f in os.listdir(d):
        os.unlink(os.path.join(d, f))
    os.rmdir(d)
    out = fold((r.stdout + r.stderr).decode('utf-8', 'replace'))
    fp, fj = fold(p), joined(fold(p))
    hit = any(fp[k:k + 8] in out for k in range(len(fp) - 7)) or any(fj[k:k + 8] in out for k in range(len(fj) - 7))
    if not hit and w0 and len(w0) > 1 and out.count(fold(w0)) >= 2:
        hit = True
    return hit, f'{label} site={sn} rc={r.returncode} :: {out.strip()[:300]!r}'


jobs = [(f, s) for f in forms for s in sites]
with ThreadPoolExecutor(16) as ex:
    res = list(ex.map(job, jobs))
leaks = [l for h, l in res if h]
open(sys.argv[2], 'w').write('\n'.join('LEAK ' + l for l in leaks) + '\n')
nl = sum(1 for (f, _), (h, _) in zip(jobs, res) if h and f[0].startswith('num'))
os.rmdir(RUN)
print(f'runs={len(res)} leaks={len(leaks)} (language forms {len(leaks) - nl}, numeric forms {nl})')
