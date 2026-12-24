      *> Made by cobol/tools/gen.py. Do not edit. COPY it in WORKING-STORAGE SECTION,
      *> after rmfinite.cpy. The entries are in rmfinite-u-proc.cpy.
       78 RM-FINITE-INVALID-STD-DEV   VALUE 16.
       78 RM-FINITE-NOTE-NEAR-LIMIT   VALUE 1.
       78 RM-FINITE-NOTE-UNAVAILABLE  VALUE 2.
      *> Inputs: one value and one standard deviation for each real input, in plain order.
       01 RMU-VALUES.
          05 RMU-VALUE COMP-2 OCCURS 8.
       01 RMU-STD-DEVS.
          05 RMU-STD-DEV COMP-2 OCCURS 8.
      *> Correlations, row by row. They are used only when RMU-USE-CORR is 1.
       01 RMU-CORRS.
          05 RMU-CORR COMP-2 OCCURS 64.
       01 RMU-USE-CORR PIC 9 VALUE 0.
       01 RMU-NULL USAGE POINTER VALUE NULL.
       01 RMU-INT-PERIODS-PER-YEAR PIC 9(9) COMP-5 VALUE 1.
       01 RMU-INT-PER PIC 9(9) COMP-5 VALUE 1.
       01 RMU-INT-LIFE PIC 9(9) COMP-5 VALUE 1.
       01 RMU-INT-PERIOD PIC 9(9) COMP-5 VALUE 1.
       01 RMU-INT-NPER PIC 9(9) COMP-5 VALUE 1.
       01 RMU-INT-K PIC 9(9) COMP-5 VALUE 1.
       01 RMU-WHEN PIC S9(9) COMP-5 VALUE RM-FINITE-WHEN-END.
      *> Outputs of an entry.
       01 RMU-OUT-VALUE COMP-2.
       01 RMU-OUT-STD-DEV COMP-2.
       01 RMU-OUT-NOTE PIC S9(9) COMP-5.
       01 RMU-GRADS.
          05 RMU-GRAD COMP-2 OCCURS 8.
       01 RMU-CODE PIC S9(9) COMP-5.
      *> The note of the last call: kind (0 none, 1 near limit, 2 unavailable), the
      *> position of the input (1 is the first; 0 is none) and the note text.
       01 RMU-NOTE-KIND PIC 9(9) COMP-5.
       01 RMU-NOTE-POSITION PIC 9(9) COMP-5.
       01 RMU-NOTE-WORK PIC S9(9) COMP-5.
       01 RMU-NOTE-PTR USAGE POINTER.
       01 RMU-NOTE-BASED PIC X(160) BASED.
       01 RMU-NOTE-TEXT PIC X(160).
