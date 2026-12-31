#!/bin/sh
# Registry install wording must remain true before and after publication.
set -eu
step "Install text registry availability checks"
python3 -I tools/check_install_texts.py --self-test
python3 -I tools/check_install_texts.py
