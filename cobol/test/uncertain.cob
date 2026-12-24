      *> The -U entries: the reference table, supplied correlations, errors, limits and notes.
      *> Run from the repository root; it reads tests/data/uncertain_reference.tsv.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF-FILE ASSIGN TO "tests/data/uncertain_reference.tsv"
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD REF-FILE.
       01 REF-LINE PIC X(2000).
       WORKING-STORAGE SECTION.
       COPY "rmfinite.cpy".
       COPY "rmfinite-u-data.cpy".
       01 F-NAME PIC X(40).
       01 F-EXTRA PIC X(80).
       01 F-VALS PIC X(600).
       01 F-STDS PIC X(600).
       01 F-GRADS PIC X(900).
       01 F-SD PIC X(80).
       01 W-UNKNOWN-FLAG PIC 9 VALUE 0.
          88 W-UNKNOWN VALUE 1.
       01 W-NREAL PIC 9(4) COMP-5.
       01 W-AT PIC 9(4) COMP-5.
       01 W-I PIC 9(4) COMP-5.
       01 W-J PIC 9(4) COMP-5.
       01 W-TOKEN PIC X(80).
       01 W-MANT PIC X(80).
       01 W-EXP PIC X(20).
       01 W-KEY PIC X(20).
       01 W-VAL PIC X(20).
       01 W-PART PIC X(40) OCCURS 5.
       01 W-P PIC 9(9) COMP-5.
       01 W-EOF PIC 9 VALUE 0.
       01 W-EXPECT COMP-2.
       01 W-DIFF COMP-2.
       01 W-SCALE COMP-2.
       01 W-ROWS PIC 9(6) VALUE 0.
       01 W-FAILS PIC 9(6) VALUE 0.
       01 W-HITS PIC 9(4).
       01 W-PLAIN COMP-2.
       01 W-RATE COMP-2.
       01 W-NPER COMP-2.
       01 W-PV COMP-2.
       01 W-FV COMP-2.
       01 W-PLAIN-CODE PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           MOVE 1 TO RMU-INT-PERIODS-PER-YEAR
           OPEN INPUT REF-FILE
           PERFORM UNTIL W-EOF = 1
               READ REF-FILE
                   AT END MOVE 1 TO W-EOF
                   NOT AT END
                       IF REF-LINE(1:1) NOT = "#"
                           PERFORM CHECK-ROW
                       END-IF
               END-READ
           END-PERFORM
           CLOSE REF-FILE
           IF W-ROWS = 0
               DISPLAY "FAIL no reference rows"
               ADD 1 TO W-FAILS
           END-IF
           PERFORM CHECK-ERRORS
           PERFORM CHECK-LIMIT
           PERFORM CHECK-PLAIN-BITS
           DISPLAY "uncertain: " W-ROWS " reference rows checked"
           IF W-FAILS NOT = 0
               DISPLAY "uncertain failures: " W-FAILS
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       CHECK-ROW.
           MOVE SPACES TO F-NAME F-EXTRA F-VALS F-STDS F-GRADS F-SD
           UNSTRING REF-LINE DELIMITED BY X"09" INTO
               F-NAME F-EXTRA F-VALS F-STDS F-GRADS F-SD
           PERFORM SET-EXTRA
           PERFORM LOAD-INPUTS
      *> Default correlations (none given), then the identity given by the caller.
           PERFORM VARYING W-J FROM 0 BY 1 UNTIL W-J > 1
               MOVE W-J TO RMU-USE-CORR
               PERFORM RUN-ENTRY
               IF W-UNKNOWN
                   DISPLAY "FAIL unknown function " F-NAME
                   ADD 1 TO W-FAILS
               END-IF
               PERFORM COMPARE-ROW
           END-PERFORM
           ADD 1 TO W-ROWS.

       RUN-ENTRY.
           MOVE 0 TO W-UNKNOWN-FLAG
           COPY "ucases.cpy".

      *> Read m=, when=, per=, life= and period= from the extra column.
       SET-EXTRA.
           MOVE SPACES TO W-PART(1) W-PART(2) W-PART(3)
           UNSTRING F-EXTRA DELIMITED BY "," INTO
               W-PART(1) W-PART(2) W-PART(3)
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > 3
               MOVE SPACES TO W-KEY W-VAL
               UNSTRING W-PART(W-I) DELIMITED BY "=" INTO W-KEY W-VAL
               EVALUATE W-KEY
                   WHEN "m"
                       COMPUTE RMU-INT-PERIODS-PER-YEAR = FUNCTION NUMVAL(W-VAL)
                   WHEN "when"
                       COMPUTE RMU-WHEN = FUNCTION NUMVAL(W-VAL)
                   WHEN "per"
                       COMPUTE RMU-INT-PER = FUNCTION NUMVAL(W-VAL)
                   WHEN "life"
                       COMPUTE RMU-INT-LIFE = FUNCTION NUMVAL(W-VAL)
                   WHEN "period"
                       COMPUTE RMU-INT-PERIOD = FUNCTION NUMVAL(W-VAL)
               END-EVALUATE
           END-PERFORM.

      *> Values and standard deviations in plain order, and the identity correlation.
       LOAD-INPUTS.
           MOVE 1 TO W-P
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-P > 600
                   OR F-VALS(W-P:1) = SPACE
               MOVE SPACES TO W-TOKEN
               UNSTRING F-VALS DELIMITED BY "," INTO W-TOKEN WITH POINTER W-P
               COMPUTE RMU-VALUE(W-I) = FUNCTION NUMVAL-F(W-TOKEN)
           END-PERFORM
           COMPUTE W-NREAL = W-I - 1
           MOVE 1 TO W-P
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-P > 600
                   OR F-STDS(W-P:1) = SPACE
               MOVE SPACES TO W-TOKEN
               UNSTRING F-STDS DELIMITED BY "," INTO W-TOKEN WITH POINTER W-P
               COMPUTE RMU-STD-DEV(W-I) = FUNCTION NUMVAL-F(W-TOKEN)
           END-PERFORM
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > 64
               MOVE 0 TO RMU-CORR(W-I)
           END-PERFORM
           PERFORM VARYING W-I FROM 0 BY 1 UNTIL W-I > W-NREAL - 1
               MOVE 1 TO RMU-CORR(W-I * W-NREAL + W-I + 1)
           END-PERFORM.

       COMPARE-ROW.
           IF RMU-CODE NOT = RM-FINITE-OK
               DISPLAY "FAIL " FUNCTION TRIM(F-NAME) " code " RMU-CODE
               ADD 1 TO W-FAILS
           ELSE
               COMPUTE W-EXPECT = FUNCTION NUMVAL-F(F-SD)
               MOVE RMU-OUT-STD-DEV TO W-DIFF
               PERFORM COMPARE-ONE
               MOVE 1 TO W-P
               PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > W-NREAL
                   MOVE SPACES TO W-TOKEN
                   UNSTRING F-GRADS DELIMITED BY "," INTO W-TOKEN
                       WITH POINTER W-P
                   PERFORM PARSE-TOKEN
                   MOVE RMU-GRAD(W-I) TO W-DIFF
                   PERFORM COMPARE-ONE
               END-PERFORM
           END-IF.

      *> A number such as 1.5e-101 in W-TOKEN, as COMP-2 in W-EXPECT (a long mantissa).
       PARSE-TOKEN.
           MOVE SPACES TO W-MANT W-EXP
           UNSTRING W-TOKEN DELIMITED BY "e" INTO W-MANT W-EXP
           COMPUTE W-EXPECT = FUNCTION NUMVAL(W-MANT)
           IF W-EXP NOT = SPACES
               COMPUTE W-EXPECT = W-EXPECT * 10 ** FUNCTION NUMVAL(W-EXP)
           END-IF.

      *> W-DIFF is the answer of the entry, W-EXPECT the reference: relative 1.0E-9.
       COMPARE-ONE.
           MOVE W-EXPECT TO W-SCALE
           IF W-SCALE < 0 COMPUTE W-SCALE = 0 - W-SCALE END-IF
           IF W-SCALE < 1 MOVE 1 TO W-SCALE END-IF
           COMPUTE W-DIFF = W-DIFF - W-EXPECT
           IF W-DIFF < 0 COMPUTE W-DIFF = 0 - W-DIFF END-IF
           IF W-DIFF > W-SCALE * 1.0E-9
               DISPLAY "FAIL " FUNCTION TRIM(F-NAME) " " FUNCTION TRIM(F-EXTRA)
                   " differs by " W-DIFF
               ADD 1 TO W-FAILS
           END-IF.

      *> A negative deviation is refused: kind 16 and the reason names std_dev.
       CHECK-ERRORS.
           MOVE 0 TO RMU-USE-CORR
           MOVE 0.05 TO RMU-VALUE(1)
           MOVE -1 TO RMU-STD-DEV(1)
           MOVE 1 TO RMU-INT-PERIODS-PER-YEAR
           PERFORM RM-NOMINAL-RATE-U
           MOVE 0 TO W-HITS
           INSPECT RM-DETAIL-REASON TALLYING W-HITS FOR ALL "std_dev"
           IF FUNCTION MOD(RMU-CODE, 256) NOT = RM-FINITE-INVALID-STD-DEV
               OR W-HITS = 0
               DISPLAY "FAIL negative std_dev code " RMU-CODE
               ADD 1 TO W-FAILS
           END-IF.

      *> Two deviations leave the range: the call succeeds and the note names the input.
       CHECK-LIMIT.
           MOVE 0 TO RMU-USE-CORR
           MOVE 1 TO RMU-INT-PERIODS-PER-YEAR
           MOVE -0.9 TO RMU-VALUE(1)
           MOVE 0.1 TO RMU-STD-DEV(1)
           PERFORM RM-EFFECTIVE-RATE-U
           IF RMU-CODE NOT = RM-FINITE-OK OR RMU-NOTE-KIND NOT = RM-FINITE-NOTE-NEAR-LIMIT
               OR RMU-NOTE-POSITION NOT = 1
               DISPLAY "FAIL near limit " RMU-CODE " " RMU-NOTE-KIND
               ADD 1 TO W-FAILS
           END-IF
           IF RMU-NOTE-TEXT = SPACES
               DISPLAY "FAIL note text empty"
               ADD 1 TO W-FAILS
           ELSE
               DISPLAY "note: " FUNCTION TRIM(RMU-NOTE-TEXT)
           END-IF.

      *> The value of an entry has the bits of the plain call.
       CHECK-PLAIN-BITS.
           MOVE 0 TO RMU-USE-CORR
           MOVE 0.005 TO RMU-VALUE(1)
           MOVE 60 TO RMU-VALUE(2)
           MOVE 10000 TO RMU-VALUE(3)
           MOVE 0 TO RMU-VALUE(4)
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > 4
               MOVE 0.001 TO RMU-STD-DEV(W-I)
           END-PERFORM
           MOVE 0 TO RMU-WHEN
           PERFORM RM-PMT-U
           CALL "rm_finite_pmt" USING BY VALUE RMU-VALUE(1) RMU-VALUE(2)
               RMU-VALUE(3) RMU-VALUE(4) RMU-WHEN
               BY REFERENCE W-PLAIN RM-DETAIL RETURNING W-PLAIN-CODE
           IF RMU-CODE NOT = 0 OR W-PLAIN-CODE NOT = 0
               OR W-PLAIN NOT = RMU-OUT-VALUE
               DISPLAY "FAIL plain value differs"
               ADD 1 TO W-FAILS
           END-IF.

       COPY "rmfinite-u-proc.cpy".
