#!/bin/sh
# Worked examples page: Python blocks match their printed results (standard library; skipped without the package).
set -eu
python3 -I tools/check_examples_page.py --self-test
python3 -I tools/check_examples_page.py
