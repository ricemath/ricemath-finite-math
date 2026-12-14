I will inspect the Perl packaging rules, current workflow conventions, and install documentation.
I will add a CPAN workflow that tests an unpacked distribution and gates uploads on approved tag events.
I will update install instructions and add a repository-only workflow assertion to the Perl distribution tests.
I will run focused Perl checks and the declared project gate, then record their results.
The checkout uses pinned checkout and artifact actions; the gate already runs standalone tarball tests.
I found no Perl README mirror check, so the root README now links directly to docs/perl.md.
I added workflow assertions in perl/t/00-dist.t and am running the Perl test suite now.
The full Perl suite passes (8,303 assertions), and perlcritic/perltidy pass for the edited test.
The project gate is running; its first prerequisite, workflow, docs, crate, and lint checks passed.
A repeated full gate encountered an existing Cargo build lock while another gate process was still active.
The gate passed workflow policy, docs, fixtures, specs, and formatting checks before waiting on Cargo.
I am checking the gate process and will collect its final status before stopping.
- 2026-12-14T18:52:22Z launcher: no commit for 60 s; 517 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T18:53:23Z launcher: no commit for 60 s; 577 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T18:54:24Z launcher: no commit for 60 s; 638 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T18:55:26Z launcher: no commit for 61 s; 700 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T18:56:26Z launcher: no commit for 60 s; 761 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T18:57:28Z launcher: no commit for 60 s; 822 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T18:58:29Z launcher: no commit for 60 s; 884 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T18:59:30Z launcher: no commit for 60 s; 945 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
- 2026-12-14T19:00:31Z launcher: no commit for 60 s; 1005 s elapsed. Files changed so far: .github/workflows/cpan.yml, README.md, docs/perl.md, docs/worker-notes/demand-ca3dc9bf5eda4dcdae63208908a51ac0.md, perl/t/00-dist.t.
