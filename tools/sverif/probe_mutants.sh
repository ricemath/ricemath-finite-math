#!/usr/bin/env bash
# D7.10: four exact mutations of pv, ipmt, irr and inverse, each in its own scratch copy.
# A mutation passes the probe when the named Rust tests fail. The original tree is not edited:
# the script compares `git status` before and after. Run from the repository root.
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
root=$PWD
scratch="$root/target/sverif-probes"
mkdir -p "$scratch"
before=$(git status --porcelain | sha256sum)
status=0
# probe NAME FILE OLD NEW TEST...: OLD must occur exactly once in FILE.
probe() {
  local name=$1 file=$2 old=$3 new=$4
  shift 4
  local dir="$scratch/$name"
  mkdir -p "$dir"
  tar -C "$root" --exclude=./target --exclude=./.git -cf - . | tar -C "$dir" -xf -
  if ! python3 -I -c '
import sys
p, old, new = sys.argv[1:4]
s = open(p).read()
if s.count(old) != 1:
    sys.exit("old text count %d" % s.count(old))
open(p, "w").write(s.replace(old, new))
' "$dir/$file" "$old" "$new"; then
    echo "PROBE $name: SETUP-FAIL"
    status=1
    return
  fi
  local targs=() t
  for t in "$@"; do targs+=(--test "$t"); done
  if (cd "$dir" && CARGO_TARGET_DIR="$scratch/target" cargo test --offline --locked -q "${targs[@]}" >"$dir/out.txt" 2>&1); then
    echo "PROBE $name: SURVIVED (tests passed)"
    status=1
  elif grep -q 'test result: FAILED' "$dir/out.txt"; then
    echo "PROBE $name: KILLED ($(grep -c '^test .* FAILED' "$dir/out.txt") failing tests)"
  else
    echo "PROBE $name: BUILD-ERROR (not a kill)"
    status=1
  fi
}
probe pv src/tvm.rs 'value(-(fv * (-x).exp()) + pmt' 'value(-(fv * x.exp()) + pmt' fixtures properties
probe ipmt src/payment_parts.rs 'let denominator = -(-x).exp_m1();' 'let denominator = (-x).exp_m1();' fixtures properties payment_parts
probe irr src/cash_flows.rs '    value(r)
}

/// Modified internal rate' '    value(r * (T::ONE + T::ONE))
}

/// Modified internal rate' fixtures properties cash_flows
probe inverse src/linsys.rs '*at_mut(out, i * n + i)? = T::ONE;' '*at_mut(out, i * n + i)? = T::ONE + T::ONE;' fixtures linsys matrix
after=$(git status --porcelain | sha256sum)
if [ "$before" = "$after" ]; then echo "ORIGINAL TREE UNCHANGED"; else echo "ORIGINAL TREE CHANGED"; status=1; fi
exit $status
