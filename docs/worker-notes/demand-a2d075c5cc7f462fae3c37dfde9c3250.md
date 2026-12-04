Will inspect the retained Excel implementation and its review findings.
Will reduce the task changes to the 400-line budget while preserving coverage and behavior.
Will run the focused Excel checks and the declared full gate, investigating the retained XLL build failure if it recurs.
Reduced test data layout by 26 lines without removing cases; multirow range coverage remains in the Markov inputs. The retained XLL failure comes from the gate exporting the pyo3 target directory before later expecting the default target directory.
Focused Excel suite passed all 29 tests and replayed 3,129 f64 R lines. Reused a private Range type in the new adapters to keep signatures compact and leave room in the line budget for required notes; running the full gate.
