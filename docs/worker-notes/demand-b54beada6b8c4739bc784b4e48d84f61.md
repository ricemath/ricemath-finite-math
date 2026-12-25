Plan: add tests/tool_present/mod.rs helper; gate tool_present in fn_docs, python_uncertain, r_uncertain; find other Command::new with variable programs; export RICEMATH_REPO_TESTS=1 in tools/gate.sh; prove with stripped PATH; commit.
Helper added in tests/ and capi/tests/. Next: guards in fn_docs, uncertain_abi; gate export.
Guards added; running focused stripped-PATH tests.
unreachable-pub lint denies pub fn in test module: switched to pub(crate) (both copies).
Root tests pass under stripped PATH; next capi uncertain_abi.
