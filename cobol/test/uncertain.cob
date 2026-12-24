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
           PERFORM LOAD-LISTS
      *> Default correlations (the identity), then the identity given by the caller.
           PERFORM VARYING W-J FROM 0 BY 1 UNTIL W-J > 1
               MOVE W-J TO RMU-USE-CORR
               PERFORM LOAD-IDENTITY
               SET W-UNKNOWN-FLAG TO 0
               EVALUATE TRUE
                   WHEN W-UNKNOWN-FLAG = 0 COPY "ucases.cpy".
               END-EVALUATE
               PERFORM COMPARE-ROW
           END-PERFORM
           ADD 1 TO W-ROWS.
