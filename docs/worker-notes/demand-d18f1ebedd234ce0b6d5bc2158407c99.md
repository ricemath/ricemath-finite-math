I will inspect the absorbing fixture replay failures and the retained implementation.
I will distinguish row-count assumptions from numerical failures before changing source.
I will preserve fixture provenance and existing outputs, and run focused tests and the project gate.
The retained diff fixes fixed row counts; all nine supplied messages are count assertions, not numerical tolerance failures. I will verify actual dense replay before deciding whether any arithmetic change is justified.
Focused absorbing tests pass (11/11). Added source module documentation of condition scales and residuals; no arithmetic change is warranted by row-count assertions, so numerical outputs remain bit-identical. Started generation of separate density-10 fixtures.
