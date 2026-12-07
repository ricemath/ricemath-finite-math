# demand-226be6e3 notes
Goal: make tools/gate.sh green. Review finding: noqa suppression forbidden in python/tests/test_fresh_parity.py.
Plan: remove noqa comments, fix underlying lint, rerun gate.
- Replaced blind except+noqa with explicit exception tuple; running gate next.
