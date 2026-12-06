I will inspect the three reported boundary mutations and the repository test conventions.
I will add observable regression coverage where a boundary mutation changes results.
I will document equivalent mutations where equality selects identical values.
I will run focused tests and the project gate, keeping production code unchanged.
The three comparisons appear equivalent; added signed-underflow and exact depreciation tie coverage, and requested scope clarification for the required report. The mutation runner needed target/ created first; rerunning with the repository CPU limit of two jobs.
Focused test compilation rejected redundant casts in the new macros; replaced them with typed bit constructors. The mutation sweep is running over 276 mutations; no production sources have been edited.
All three focused tests pass in 0.00 seconds; the full gate and clippy are running. The required report remains pending explicit clarification because the packet scope lists only the integration test path.
