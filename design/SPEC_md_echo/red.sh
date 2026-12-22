#!/usr/bin/env bash
# Rows of design/SPEC_v0_15_cli.md "No argument or file text in an error" (MDE-W1..W5,
# md-file-content-echo). Usage: bash design/SPEC_md_echo/red.sh <md-binary> <scratch-dir>
# Prints, per row: "## <id> rc=<exit code> stdout=<bytes>" then the row's stderr verbatim.
# The gate (scripts/spec-md-echo-gate.sh rows) diffs this output with expected.txt, the spec's
# fixed column. Test data: BIP-39 public vectors (entropy 0x00 x 16 in English, Japanese, Spanish
# and Chinese; the Trezor "zoo ... wrong" vector) and the BIP-32 test-vector xpub every md suite uses.
# Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.
set -u
MD=$(realpath "$1")
D=$(realpath -m "$2")
mkdir -p "$D"
X=xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc
C=md1pqztvyyy4qqxpzsdllwl0fk9k6rx # md encode 'wsh(pk(@0/<0;1>/*))' --path bip48
P="abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
JA="あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あいこくしん　あおぞら"
ES="ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ÁBACO ABIERTO"
ZH="的 的 的 的 的 的 的 的 的 的 的 在"
T='wsh(pk(@0/<0;1>/*))'

# row <id> <stdin-file or -> <args...>: runs md in a fresh directory $D/<id> (t.txt is copied in
# from $D/<id>.txt when that exists), stdin from the named file or /dev/null.
row() {
  local id=$1 in=$2; shift 2
  local w="$D/$id"
  mkdir -p "$w"
  [ -f "$D/$id.txt" ] && cp "$D/$id.txt" "$w/t.txt"
  [ "$in" = - ] && in=/dev/null
  (cd "$w" && env -u DISPLAY -u WAYLAND_DISPLAY ${ROW_ENV:-} "$MD" "$@" < "$in" > "$w/.stdout" 2> "$w/.stderr")
  local rc=$?
  echo "## $id rc=$rc stdout=$(wc -c < "$w/.stdout")"
  cat "$w/.stderr"
}
file() { printf '%s\n' "$2" > "$D/$1.txt"; }

# MDE-W1 (clap), MDE-W2 (files named by their flag), MDE-W5 (argv scrub): the architect's rows.
row a1 - zqhunter2abandon
row a2 - decod
row a3 - shape-key --descriptor "$P"
row a4 - encode 'wsh(pk(@0/<0;1>/*),zqhunter2abandon)'
row a5 - encode "$T" --network zqhunter2
row a6 - encode --in zqhunter2.txt
row a7 - encode "$T" --out nodir/zqhunter2
row a8 - compose --wrapper wsh
# MDE-W5 public-key rule: a glued phrase with a key's prefix is not a key; a real-shaped md1 stays.
row a9 - encode 'wsh(pk(@0/<0;1>/*),md1abandonabandonabandonabandonabout)'
row a10 - encode 'wsh(pk(@0/<0;1>/*),xpubabandonabandonabandonabandonaboutabandonabandonabandonabandonaboutabandonabandonabandonabandonaboutabandonabandonabandon)'
row a9b - encode 'wsh(pk(@0/<0;1>/*),md1actaddadultageagentallalleyanklealtercactusexactguardsalt)'
row a11 - encode "wsh(pk(@0/<0;1>/*),$C)"
# MDE-W5 any-script words and run widening.
row a12 - compose --wrapper wsh --scheme "kofn-recovery,2of3,older=$ZH"
row a13 - compose --wrapper wsh --spend-path "$JA"
row a14 - compose --wrapper wsh --spend-path "$ES"
row a15 - decompose 'abandon.abandon.abandon.7.7.7'
# MDE-W5: one word of md's own prose is kept (a16); a word md never prints is hidden (a17).
row a16 - decompose about
row a17 - compose --wrapper wsh --scheme kofn-recovery,2of3,older=soonish
# MDE-W5 chunk-set ids are public (I4); joined quotes (C1); numbers (I3).
row a18 - descriptor md1pq2tvyyy4qqxppcg2qknq2zch3gh8kq9sffn3 --from-mk1 mk1qpd8cwpqqsq4kj90x4eutks2q5zg3vs7rnefw94m5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5av5muuc0cmfrjw2 --from-mk1 mk1qpd8cwpp806lhaeh6reknylagmwyjycf8044xtt9flsdlkvt6f6cthyl995lpm5zlrp6yv6kc36tw --from-mk1 mk1qpmm93pqqsq4kj90xkux3r03q5zg3vs7llvu2xd8x2rk7av9gmew82jq5zap9302ynhp37ggd6z5u4emag0zr8gh9upnj5stuxqtzdn4uxkd --from-mk1 mk1qpmm93ppwyp4dfykwfkgg6fxyxetdcmythf4hsqzd3v879jprztejzs7rl0vk8mlv7lzva7w6nage --seat '@0=69f0e#1'
row c1 - descriptor "$C" --from-mk1 "$ZH"
row c2 - descriptor "$C" --from-mk1 '1 1 1 1 1 1 1 1 1 1 1 4'
row d1 - decompose '0 0 0 0 0 0 0 0 0 0 0 3'
row d2 - compose --wrapper wsh --spend-path '0c1e24e5 917779d2 97e14d45 f14e1a1a'
row d3 - encode "$T" --path m/48h/0h/0h/2h/0/5x
row d4 - compose --wrapper wsh --spend-path '0c1e24e5 917779d2 older 97e14d45 f14e1a1a'
row d5 - compose --wrapper wsh --spend-path '0c1e24e5 917779d2 about 97e14d45 f14e1a1a'
row d6 - compose --wrapper wsh --spend-path '1840 0456*1203<0017>1999 0024*0012<0321>1450 0099*1777 0033'
row d7 - compose --wrapper wsh --spend-path '@0c1e24e5 @917779d2 @97e14d45 @f14e1a1a'
# MDE-W5: letters joined by `:` weigh as a list (a wrapper letter 4, any other letter 11).
row d8 - compose --wrapper wsh --spend-path 'q:w:e:r:t:y:u:i:o:p:a:s:d:f:g:h:j:k:l:z:x:c:v:b:n:m'
row d9 - compose --wrapper wsh --spend-path 'v:s:a:d:c:t:j:n:l:u:v:s:a:d:c:t:j:n:l:u:v:s:a:d:c:t:'
# md-echo-key-split: a public key typed among a secret's numbers does not split them (K is the mk1
# card of the md-cli seating fixtures, G the secp256k1 generator point, compressed).
K=mk1qpd8cwpqqsq4kj90x4eutks2q5zg3vs7rnefw94m5rru59s2su80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5av5muuc0cmfrjw2
G=0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798
row k1 - compose --wrapper wsh --spend-path "0c1e24e5 917779d2 $X 97e14d45 f14e1a1a"
row k2 - decompose "0c1e24e5 917779d2 $G 97e14d45 f14e1a1a"
row k3 - compose --wrapper wsh --spend-path "1840 0456 1203 0017 $C 1999 0024 0012 0321 $C 1450 0099 1777 0033"
row k4 - compose --wrapper wsh --spend-path "0c1e24e5 917779d2 [73c5da0a/48h/0h/0h/2h]$X/<0;1>/* 97e14d45 f14e1a1a"
file k5 "0c1e24e5 917779d2 $K 97e14d45 f14e1a1a"; row k5 - decompose --in t.txt
row k6 - compose --wrapper wsh --spend-path "$X/1840/0456/1203/0017 $X/1999/0024/0012/0321 $X/1450/0099/1777/0033"
# md-file-content-echo: text read from a file or stdin.
file f1 "wsh(pk(@0/<0;1>/*),$P)"; row f1 - encode --in t.txt
file f2 "$P"; row f2 - decompose --in t.txt
file f3 "$P"; row f3 "$D/f3.txt" decompose -
file f4 "$P"; row f4 - descriptor "$C" --from-mk1-file t.txt
file f5 "$P"; row f5 - address "$C" --from-mk1-file t.txt
file f6 "$P"; row f6 - decode --in t.txt
file f7 "$P"; row f7 "$D/f7.txt" decode -
file f8 'wsh(multi(2,@0/<0;1>/*,@0/<0;1>/*))'; row f8 - encode --in t.txt
file f9 "$P"; row f9 - descriptor --template "$T" --key "@0=[aabbccdd/48h/0h/0h/2h]$X" --verify-against t.txt
file f10 "wsh(pk([aabbccdd/48h/0h/0h/2h]$X/<0;1>/*))"; row f10 - decompose --in t.txt
# No build prints a hidden span, whatever the environment.
ROW_ENV=MD_SCRUB_TRACE=1 row g1 - encode 'wsh(pk(@0/<0;1>/*),zqhunter2abandon)'
