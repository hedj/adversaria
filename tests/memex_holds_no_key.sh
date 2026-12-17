#!/bin/sh
# Plan, milestone 1: the memex never writes seals.jsonl and never holds a key.
# Checks that the memex's dependencies hold no signing or randomness code;
# that no source in crates/memex or prolog/ names a key; and that only the
# reader of the seals' dates, crates/memex/src/seals.rs, names the seals
# file, and it calls none of the standard library's ways to write a file
# (narrowed from "no source names the seals file" by the author on
# 17 December 2026, as the memex reads the dates; docs/design.md § Granules
# of time).
# Limits: it cannot see a path built at run time from other strings, and it
# knows the writing calls by name.
set -eu
cd "$(dirname "$0")/.."
deps=$(cargo tree -q -p memex -e normal --prefix none --format '{p}' | awk '{print $1}' | sort -u)
status=0
for bad in sealer check ed25519-dalek ed25519 curve25519-dalek getrandom signature; do
    if echo "$deps" | grep -qx "$bad"; then echo "memex depends on $bad"; status=1; fi
done
dirs=crates/memex/src
[ -d prolog ] && dirs="$dirs prolog"
reader=crates/memex/src/seals.rs
# Comment lines are skipped: a comment may say what the memex must not do.
comment='^[^:]+:[0-9]+:[[:space:]]*(//|%)'
if grep -rnE 'SigningKey|\.key"|key_path' $dirs | grep -vE "$comment"; then
    echo "memex or prolog source names a key"; status=1
fi
if grep -rnE 'seals\.jsonl|\bSEALS\b' $dirs | grep -vE "$comment" | grep -v "^$reader:"; then
    echo "memex or prolog source other than $reader names the seals file"; status=1
fi
if grep -HnE 'OpenOptions|File::create|fs::write|fs::copy|fs::rename|remove_file|create_dir|set_len|io::Write|write_all' $reader | grep -vE "$comment"; then
    echo "$reader, which names the seals file, writes a file"; status=1
fi
[ $status -eq 0 ] && echo "ok: memex has no signing code, names no key, and only $reader, which writes no file, names seals.jsonl"
exit $status
