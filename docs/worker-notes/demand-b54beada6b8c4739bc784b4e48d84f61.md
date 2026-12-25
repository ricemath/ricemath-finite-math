Plan: add tests/tool_present/mod.rs helper; gate tool_present in fn_docs, python_uncertain, r_uncertain; find other Command::new with variable programs; export RICEMATH_REPO_TESTS=1 in tools/gate.sh; prove with stripped PATH; commit.
Helper added in tests/ and capi/tests/. Next: guards in fn_docs, uncertain_abi; gate export.
Guards added; running focused stripped-PATH tests.
unreachable-pub lint denies pub fn in test module: switched to pub(crate) (both copies).
Root tests pass under stripped PATH; next capi uncertain_abi.
- 2026-12-25T16:53:14Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: capi/tests/tool_present/mod.rs, capi/tests/uncertain_abi.rs, docs/worker-notes/demand-b54beada6b8c4739bc784b4e48d84f61.md, tests/fn_docs.rs, tests/tool_present/mod.rs, tools/gate.sh.
Full workspace stripped PATH: exit 0, 638 passed, 0 failed, 4 SKIP lines (cc, git, python3 x2). Gate not run (time).
