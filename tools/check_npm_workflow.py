"""Gate check of the npm publish workflow (standard library only).

Run it as: python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
or:        python3 -I tools/check_npm_workflow.py --self-test

The check fails, with the file and line, when:
  - a step runs `npm publish` without `--dry-run` in a job that a manual run
    (workflow_dispatch) can reach;
  - a job that runs the real publish has no `environment: npm`;
  - the tag pattern in `on: push: tags:` is not `npm-v*`;
  - the tag/version check (npm-v + the wasm/js/package.json version) is missing;
  - an action in a `uses:` line is not pinned by a 40-character commit sha.
"""

import pathlib
import re
import sys

JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
TAGS = re.compile(r"^\s*tags:\s*\[?\s*['\"]?([^'\"\]\s]+)['\"]?\s*\]?\s*$")
USES = re.compile(r"uses:\s*\S+@(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
PUBLISH = "npm publish"
TAG_GUARD = "github.ref_type == 'tag'"
TAG_PREFIX_GUARD = "startsWith(github.ref_name, 'npm-v')"


def job_blocks(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return (job name, first line index, end line index) for each job under `jobs:`."""
    start = next((i for i, line in enumerate(lines) if line.rstrip() == "jobs:"), None)
    if start is None:
        return []
    heads = []
    for i, line in enumerate(lines):
        if i > start:
            m = JOB.match(line)
            if m:
                heads.append((i, m.group(1)))
    blocks = []
    for n, (index, name) in enumerate(heads):
        end = heads[n + 1][0] if n + 1 < len(heads) else len(lines)
        blocks.append((name, index, end))
    return blocks


def check(text: str) -> list[str]:
    """Return one message per fault, each with its 1-based line number."""
    lines = text.splitlines()
    faults = []
    blocks = job_blocks(lines)

    for number, line in enumerate(lines, 1):
        match = USES.search(line)
        if match and not FULL_SHA.match(match.group(1)):
            faults.append(
                f"line {number}: action is not pinned by a 40-character sha: {line.strip()}"
            )

    tag_patterns = [TAGS.match(line.strip()) for line in lines]
    tag_patterns = [m.group(1) for m in tag_patterns if m]
    if tag_patterns != ["npm-v*"]:
        found = ", ".join(tag_patterns) or "none"
        faults.append(
            f"tag pattern rule: the push tag pattern must be npm-v* (found {found})"
        )

    text_joined = "\n".join(lines)
    if "package.json" not in text_joined or "npm-v$" not in text_joined:
        faults.append(
            "tag/version rule: no check that the tag is npm-v + the wasm/js/package.json version"
        )

    for name, first, end in blocks:
        body = lines[first:end]
        job_text = "\n".join(body)
        is_tag_only = TAG_GUARD in job_text and TAG_PREFIX_GUARD in job_text
        for offset, line in enumerate(body):
            if PUBLISH not in line or "--dry-run" in line or line.lstrip().startswith("#"):
                continue
            number = first + offset + 1
            if not is_tag_only:
                faults.append(
                    f"line {number}: `npm publish` without --dry-run can run on "
                    f"workflow_dispatch (job {name} has no tag guard)"
                )
            if "environment: npm" not in job_text:
                faults.append(
                    f"line {number}: the publish in job {name} has no `environment: npm`"
                )
    return faults


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: check tag
        if: github.ref_type == 'tag'
        run: echo "npm-v$(node -p "require('./wasm/js/package.json').version")"
      - name: dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

CASES = {
    "publish on workflow_dispatch without --dry-run": (
        GOOD.replace(
            "        run: npm publish --provenance --access public",
            "        run: npm publish --access public",
        ).replace(
            "  publish:\n    needs: build\n"
            "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
            "  publish:\n    needs: build\n",
        ),
        "without --dry-run",
    ),
    "publish job without environment npm": (
        GOOD.replace("    environment: npm\n", ""),
        "no `environment: npm`",
    ),
    "tag pattern not npm-v*": (
        GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
        "tag pattern rule",
    ),
    "tag/version check missing": (
        GOOD.replace(
            "        run: echo \"npm-v$(node -p \"require('./wasm/js/package.json').version\")\"",
            "        run: echo ok",
        ),
        "tag/version rule",
    ),
    "action not pinned by 40-character sha": (
        GOOD.replace(
            "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
            "actions/checkout@v4",
        ),
        "not pinned",
    ),
}


def self_test() -> int:
    """Run the good file and each bad case; return 0 when all behave."""
    failures = []
    good_faults = check(GOOD)
    if good_faults:
        failures.append(f"good file was flagged: {good_faults}")
    for label, (text, expected) in CASES.items():
        found = check(text)
        if not any(expected in message for message in found):
            failures.append(f"case not caught: {label} (messages: {found})")
    if failures:
        for failure in failures:
            print("self-test FAILED: " + failure, file=sys.stderr)
        return 1
    print(f"check_npm_workflow self-test: {len(CASES)} cases and one good file pass")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file; return the exit status."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py <npm.yml> | --self-test", file=sys.stderr)
        return 2
    path = pathlib.Path(argv[0])
    faults = check(path.read_text(encoding="utf-8"))
    for fault in faults:
        print(f"{path}: {fault}", file=sys.stderr)
    if faults:
        return 1
    print(f"npm workflow check: {path} passes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
