      *> A loan of 10 000 at 6 % a year with a measured rate, and the note of a call.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UEXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rmfinite.cpy".
       COPY "rmfinite-u-data.cpy".
       01 SHOWN PIC -(7)9.99.
       01 SHOWN-4 PIC -(3)9.9999.
       PROCEDURE DIVISION.
      *> Inputs in plain order: rate, nper, pv, fv. The rate is 0.5 % a month, give or take 0.05 %.
           COMPUTE RMU-VALUE(1) = 0.06 / 12
           MOVE 0.0005 TO RMU-STD-DEV(1)
           MOVE 60 TO RMU-VALUE(2)
           MOVE 0 TO RMU-STD-DEV(2)
           MOVE 10000 TO RMU-VALUE(3)
           MOVE 0 TO RMU-STD-DEV(3)
           MOVE 0 TO RMU-VALUE(4)
           MOVE 0 TO RMU-STD-DEV(4)
           MOVE RM-FINITE-WHEN-END TO RMU-WHEN
           PERFORM RM-PMT-U
           COMPUTE SHOWN ROUNDED = RMU-OUT-VALUE
           DISPLAY "monthly payment: " FUNCTION TRIM(SHOWN)
           COMPUTE SHOWN ROUNDED = RMU-OUT-STD-DEV
           DISPLAY "std_dev: " FUNCTION TRIM(SHOWN)
           COMPUTE SHOWN-4 ROUNDED = RMU-GRAD(3)
           DISPLAY "gradient of pv: " FUNCTION TRIM(SHOWN-4)
           DISPLAY "note kind: " RMU-NOTE-KIND
      *> An effective rate of -90 % with 10 % deviation: two deviations leave the range.
           MOVE 1 TO RMU-INT-PERIODS-PER-YEAR
           MOVE -0.9 TO RMU-VALUE(1)
           MOVE 0.1 TO RMU-STD-DEV(1)
           PERFORM RM-EFFECTIVE-RATE-U
           IF RMU-CODE = RM-FINITE-OK AND RMU-NOTE-KIND = RM-FINITE-NOTE-NEAR-LIMIT
               DISPLAY "note kind: " RMU-NOTE-KIND " input: " RMU-NOTE-POSITION
               DISPLAY "note text: " FUNCTION TRIM(RMU-NOTE-TEXT)
           END-IF
      *> A negative std_dev is refused.
           MOVE -1 TO RMU-STD-DEV(1)
           PERFORM RM-EFFECTIVE-RATE-U
           IF RMU-CODE NOT = RM-FINITE-OK
               DISPLAY "refused: " FUNCTION TRIM(RM-DETAIL-REASON)
           END-IF
           STOP RUN.

       COPY "rmfinite-u-proc.cpy".
