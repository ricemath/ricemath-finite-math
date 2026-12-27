# worker notes demand-82cc7750
- Plan: add tools/python/stage_licences.sh and check_wheel_licences.py; call them from wheels.yml maturin steps and wheel jobs; add test reading workflows.
- Why: release wheels lack NOTICE/LICENSE copies (maturin silent).
- fixed ruff lint in check_wheel_licences.py (annotations, docstrings, line length); next: run wheel_licences test
- last: lint ok, wheel_licences 7 pass. Work already in HEAD (snapshot 4f717de2).
