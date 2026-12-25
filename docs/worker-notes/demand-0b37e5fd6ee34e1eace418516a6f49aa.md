Plan: add C exports for bonds/daycount in capi first, then languages one by one, commit after each. Tests replay tests/fixtures/bonds.tsv, daycount.tsv.
C exports (capi/src/lib.rs, header, capi/tests/bonds.c) done and passing; next python ctypes, then others
python ctypes+pyo3 done (test_bonds.py); next C#, Java, others
C# done; next Java
Java done; next generators (R, Fortran, COBOL, MATLAB), Perl, XLL
docs done for C/Py/C#/Java; next generators R/Fortran/COBOL/MATLAB
