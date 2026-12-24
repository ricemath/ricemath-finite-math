      *> Replays every reference case of tests/fixtures through the C library.
      *> Run from the repository root. Built by cobol/build.sh.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXT ASSIGN TO W-PATH
               ORGANIZATION IS LINE SEQUENTIAL
               FILE STATUS IS W-FS.
       DATA DIVISION.
       FILE SECTION.
       FD FIXT.
       01 FIXT-REC PIC X(4096).
       WORKING-STORAGE SECTION.
       COPY "rmfinite.cpy".
       COPY "ints.cpy".
       01 RM-PERIODS.
       COPY "rmperiod.cpy".
       01 RM-PERIODS-F32.
       COPY "rmperiod32.cpy".
       01 W-PATH PIC X(60).
       01 W-FS PIC XX.
       01 W-SINGLE-FLAG PIC 9 VALUE 0.
          88 W-SINGLE VALUE 1.
       01 W-SHORT-FLAG PIC 9 VALUE 0.
          88 W-SHORT VALUE 1.
       01 W-UNKNOWN-FLAG PIC 9 VALUE 0.
          88 W-UNKNOWN VALUE 1.
       01 W-OK-FLAG PIC 9.
          88 W-OK VALUE 1.
          88 W-BAD VALUE 0.
       01 F-NAME PIC X(40).
       01 F-ID PIC X(40).
       01 F-WHEN PIC X(40).
       01 F-ARGS PIC X(4096).
       01 F-O PIC X(4096).
       01 F-SCALE PIC X(4096).
       01 F-K PIC X(64).
       01 F-SKIP PIC X(64).
       01 F-X PIC X(4096).
       01 PL-TEXT PIC X(4096).
       01 PL-TOK PIC X(80).
       01 PL-Z PIC X(81).
       01 PL-FMT PIC X(4) VALUE "%lf" & X"00".
       01 PL-PTR PIC 9(9) COMP-5.
       01 PL-N PIC 9(9) COMP-5.
       01 PL-TAB.
          05 PL-VAL COMP-2 OCCURS 1024 TIMES.
       01 V-TAB.
          05 V-D COMP-2 OCCURS 1024 TIMES.
       01 V-TAB-F.
          05 V-F COMP-1 OCCURS 1024 TIMES.
       01 WANT-TAB.
          05 WANT COMP-2 OCCURS 1024 TIMES.
       01 SCALE-TAB.
          05 SCALE-V COMP-2 OCCURS 1024 TIMES.
       01 X-TAB.
          05 XV COMP-2 OCCURS 1024 TIMES.
       01 Y-TAB.
          05 Y COMP-2 OCCURS 1024 TIMES.
       01 OUT-D-TAB.
          05 OUT-D COMP-2 OCCURS 1024 TIMES.
       01 OUT-F-TAB.
          05 OUT-F COMP-1 OCCURS 1024 TIMES.
       01 WORK-D-TAB.
          05 WORK-D COMP-2 OCCURS 8192 TIMES.
       01 WORK-F-TAB.
          05 WORK-F COMP-1 OCCURS 8192 TIMES.
      *> A float passed BY VALUE needs its bits in the low half of a double.
       01 BOX-TAB.
          05 BOX-ENTRY OCCURS 16 TIMES.
             10 BOX-F COMP-1.
             10 FILLER PIC X(4) VALUE LOW-VALUES.
       01 BOX-TAB-D REDEFINES BOX-TAB.
          05 BOX-D COMP-2 OCCURS 16 TIMES.
       01 HOLD COMP-2.
       01 HOLD-X REDEFINES HOLD PIC X(8).
       01 NEG-ZERO PIC X(8) VALUE X"0000000000000080".
       01 O-I PIC S9(9) COMP-5.
       01 W-CODE PIC S9(9) COMP-5.
       01 W-KIND PIC S9(9) COMP-5.
       01 W-WHEN PIC S9(9) COMP-5.
       01 W-AT PIC S9(9) COMP-5.
       01 W-NV PIC 9(9) COMP-5.
       01 W-NWANT PIC 9(9) COMP-5.
       01 W-NSC PIC 9(9) COMP-5.
       01 W-NX PIC 9(9) COMP-5.
       01 W-NY PIC 9(9) COMP-5.
       01 W-NUMBER PIC 9(9) COMP-5.
       01 W-I PIC 9(9) COMP-5.
       01 W-J PIC 9(9) COMP-5.
       01 W-FAILED PIC 9(9) VALUE 0.
       01 W-SKIPPED PIC 9(9) VALUE 0.
       01 W-TOTAL-ROWS PIC 9(9) VALUE 0.
       01 W-K COMP-2.
       01 W-EPS COMP-2.
       01 W-BOUND COMP-2.
       01 W-DIFF COMP-2.
       01 W-WANT-KIND PIC S9(9) COMP-5.
       01 W-KINDNAME PIC X(40).
       01 W-FIELD PIC X(40).
       01 W-FIELD-EXPECTED PIC X(40).
       01 W-PTR PIC 9(9) COMP-5.
       01 W-FMT-K PIC X(4) VALUE "%lf" & X"00".
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE "tests/fixtures/finite.tsv" TO W-PATH
           MOVE 0 TO W-SINGLE-FLAG
           COMPUTE W-EPS = 1 / 4503599627370496
           PERFORM RUN-FILE
           MOVE "tests/fixtures/finite_f32.tsv" TO W-PATH
           MOVE 1 TO W-SINGLE-FLAG
           COMPUTE W-EPS = 1 / 8388608
           PERFORM RUN-FILE
           DISPLAY "replay: rows " W-TOTAL-ROWS ", failed " W-FAILED
               ", skipped " W-SKIPPED
           MOVE 0 TO RETURN-CODE
           IF W-FAILED NOT = 0 OR W-TOTAL-ROWS = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       RUN-FILE.
           OPEN INPUT FIXT
           IF W-FS NOT = "00"
               DISPLAY "cannot open " W-PATH
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL W-FS NOT = "00"
               READ FIXT
                   AT END CONTINUE
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE FIXT.

       ONE-ROW.
           IF FIXT-REC(1:1) = "#" OR FIXT-REC(1:9) = "function" & X"09"
               EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F-NAME F-ID F-WHEN F-ARGS F-O F-SCALE F-K
               F-SKIP F-X
           UNSTRING FIXT-REC DELIMITED BY X"09" INTO F-NAME F-ID
               F-WHEN F-ARGS F-O F-SCALE F-K F-SKIP F-X
           MOVE F-ARGS TO PL-TEXT
           PERFORM PARSE-LIST
           MOVE PL-TAB TO V-TAB
           MOVE PL-N TO W-NV
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > 1024
               MOVE V-D(W-I) TO V-F(W-I)
           END-PERFORM
           MOVE 0 TO W-NWANT W-NSC W-NX
           IF F-O(1:4) NOT = "err:"
               MOVE F-O TO PL-TEXT
               PERFORM PARSE-LIST
               MOVE PL-TAB TO WANT-TAB
               MOVE PL-N TO W-NWANT
               MOVE F-SCALE TO PL-TEXT
               PERFORM PARSE-LIST
               MOVE PL-TAB TO SCALE-TAB
               MOVE PL-N TO W-NSC
               MOVE F-X TO PL-TEXT
               PERFORM PARSE-LIST
               MOVE PL-TAB TO X-TAB
               MOVE PL-N TO W-NX
               MOVE SPACES TO PL-Z
               STRING FUNCTION TRIM(F-K) X"00" DELIMITED BY SIZE
                   INTO PL-Z
               CALL "sscanf" USING PL-Z W-FMT-K W-K
           END-IF
           MOVE 0 TO W-WHEN
           IF F-WHEN(1:5) = "begin"
               MOVE RM-FINITE-WHEN-BEGIN TO W-WHEN
           END-IF
           MOVE 0 TO W-UNKNOWN-FLAG W-SHORT-FLAG W-CODE W-NY
           INITIALIZE RM-DETAIL
           PERFORM CALL-CASE
           ADD 1 TO W-TOTAL-ROWS
           EVALUATE TRUE
               WHEN W-UNKNOWN
                   MOVE 0 TO W-OK-FLAG
               WHEN W-SHORT
                   ADD 1 TO W-SKIPPED
                   MOVE 1 TO W-OK-FLAG
               WHEN F-O(1:4) = "err:"
                   PERFORM CHECK-ERROR
               WHEN OTHER
                   PERFORM CHECK-VALUES
           END-EVALUATE
           IF W-BAD
               ADD 1 TO W-FAILED
               IF W-FAILED < 21
                   DISPLAY "FAIL " FUNCTION TRIM(F-NAME) " row "
                       FUNCTION TRIM(F-ID) " code " W-CODE
               END-IF
           END-IF.

       CALL-CASE.
           COPY "cases.cpy".

       CHECK-ERROR.
           MOVE 1 TO W-OK-FLAG
           MOVE SPACES TO W-KINDNAME W-FIELD-EXPECTED
           MOVE 5 TO W-PTR
           UNSTRING F-O DELIMITED BY ":" OR SPACE INTO W-KINDNAME
               W-FIELD-EXPECTED WITH POINTER W-PTR
           EVALUATE FUNCTION TRIM(W-KINDNAME)
               WHEN "InvalidInput" MOVE 1 TO W-WANT-KIND
               WHEN "LengthMismatch" MOVE 2 TO W-WANT-KIND
               WHEN "Singular" MOVE 3 TO W-WANT-KIND
               WHEN "NoValue" MOVE 4 TO W-WANT-KIND
               WHEN "NoSolution" MOVE 5 TO W-WANT-KIND
               WHEN OTHER MOVE 99 TO W-WANT-KIND
           END-EVALUATE
           CALL "rm_finite_error_kind" USING BY VALUE W-CODE
               RETURNING W-KIND
           IF W-CODE = 0 OR W-KIND NOT = W-WANT-KIND
               MOVE 0 TO W-OK-FLAG
           END-IF
           MOVE RM-DETAIL-FIELD TO W-FIELD
           INSPECT W-FIELD REPLACING ALL X"00" BY SPACE
           IF W-FIELD-EXPECTED NOT = SPACES
              AND W-FIELD NOT = W-FIELD-EXPECTED
               MOVE 0 TO W-OK-FLAG
           END-IF.

       CHECK-VALUES.
           MOVE 1 TO W-OK-FLAG
           IF W-CODE NOT = 0 OR W-NY NOT = W-NWANT OR W-NWANT = 0
               MOVE 0 TO W-OK-FLAG
               EXIT PARAGRAPH
           END-IF
           PERFORM VARYING W-I FROM 1 BY 1 UNTIL W-I > W-NY
               MOVE W-I TO W-J
      *> A zero of either sign is the same value: the decimal
      *> conversion of COMP-2 does not take a negative zero.
               MOVE Y(W-I) TO HOLD
               IF HOLD-X = LOW-VALUES OR HOLD-X = NEG-ZERO
                   MOVE 0 TO Y(W-I)
               END-IF
               MOVE WANT(W-I) TO HOLD
               IF HOLD-X = LOW-VALUES OR HOLD-X = NEG-ZERO
                   MOVE 0 TO WANT(W-I)
               END-IF
               IF W-J > W-NSC MOVE W-NSC TO W-J END-IF
               COMPUTE W-BOUND = W-K * W-EPS * SCALE-V(W-J)
               COMPUTE W-DIFF = FUNCTION ABS(Y(W-I) - WANT(W-I))
               IF W-DIFF > W-BOUND
                   MOVE 0 TO W-OK-FLAG
               END-IF
               IF W-NX >= W-I
                   COMPUTE W-DIFF = FUNCTION ABS(Y(W-I) - XV(W-I))
                   COMPUTE W-BOUND = W-BOUND
                       + FUNCTION ABS(XV(W-I) - WANT(W-I))
                   IF W-DIFF > W-BOUND
                       MOVE 0 TO W-OK-FLAG
                   END-IF
               END-IF
           END-PERFORM.

       PARSE-LIST.
           MOVE 0 TO PL-N
           MOVE LOW-VALUES TO PL-TAB
           IF PL-TEXT(1:2) = "- " OR PL-TEXT = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO PL-PTR
           PERFORM UNTIL PL-PTR > LENGTH OF PL-TEXT
               MOVE SPACES TO PL-TOK
               UNSTRING PL-TEXT DELIMITED BY "," INTO PL-TOK
                   WITH POINTER PL-PTR
               ADD 1 TO PL-N
               MOVE SPACES TO PL-Z
               STRING FUNCTION TRIM(PL-TOK) X"00" DELIMITED BY SIZE
                   INTO PL-Z
               CALL "sscanf" USING PL-Z PL-FMT PL-VAL(PL-N)
           END-PERFORM.
