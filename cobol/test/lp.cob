      *> Linear programming from COBOL: lp_solve, lp_solve_exact and lp_solve_steps.
      *> Problem: maximise 3x + 2y with x + y <= 4, x + 3y <= 6, x <= 3. Optimum x=3, y=1, value 11.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LPTEST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rmfinite.cpy".
       01 SENSE-MAX PIC S9(9) COMP-5 VALUE 0.
       01 N-VAR PIC 9(18) COMP-5 VALUE 2.
       01 M-ROW PIC 9(18) COMP-5 VALUE 3.
       01 BAD-N PIC 9(18) COMP-5 VALUE 0.
       01 C-TAB.
          05 C-V COMP-2 OCCURS 2 TIMES.
       01 A-TAB.
          05 A-V COMP-2 OCCURS 6 TIMES.
       01 B-TAB.
          05 B-V COMP-2 OCCURS 3 TIMES.
       01 REL-TAB.
          05 REL-V PIC S9(9) COMP-5 OCCURS 3 TIMES.
       01 STATUS-V PIC S9(9) COMP-5 VALUE 9.
       01 X-TAB.
          05 X-V COMP-2 OCCURS 2 TIMES.
       01 OBJ-V COMP-2.
       01 SLACK-TAB.
          05 SLACK-V COMP-2 OCCURS 3 TIMES.
       01 DUAL-TAB.
          05 DUAL-V COMP-2 OCCURS 3 TIMES.
       01 RC-TAB.
          05 RC-V COMP-2 OCCURS 2 TIMES.
       01 CN-TAB.
          05 CN-V PIC S9(18) COMP-5 OCCURS 2 TIMES.
       01 CD-TAB.
          05 CD-V PIC S9(18) COMP-5 OCCURS 2 TIMES.
       01 AN-TAB.
          05 AN-V PIC S9(18) COMP-5 OCCURS 6 TIMES.
       01 AD-TAB.
          05 AD-V PIC S9(18) COMP-5 OCCURS 6 TIMES.
       01 BN-TAB.
          05 BN-V PIC S9(18) COMP-5 OCCURS 3 TIMES.
       01 BD-TAB.
          05 BD-V PIC S9(18) COMP-5 OCCURS 3 TIMES.
       01 XN-TAB.
          05 XN-V PIC S9(18) COMP-5 OCCURS 2 TIMES.
       01 XD-TAB.
          05 XD-V PIC S9(18) COMP-5 OCCURS 2 TIMES.
       01 ON-V PIC S9(18) COMP-5.
       01 OD-V PIC S9(18) COMP-5.
       01 SN-TAB.
          05 SN-V PIC S9(18) COMP-5 OCCURS 3 TIMES.
       01 SD-TAB.
          05 SD-V PIC S9(18) COMP-5 OCCURS 3 TIMES.
       01 DN-TAB.
          05 DN-V PIC S9(18) COMP-5 OCCURS 3 TIMES.
       01 DD-TAB.
          05 DD-V PIC S9(18) COMP-5 OCCURS 3 TIMES.
       01 RN-TAB.
          05 RN-V PIC S9(18) COMP-5 OCCURS 2 TIMES.
       01 RD-TAB.
          05 RD-V PIC S9(18) COMP-5 OCCURS 2 TIMES.
      *> rm_finite_lp_exact_out: ten pointers.
       01 EXACT-OUT.
          05 EO-PTR USAGE POINTER OCCURS 10 TIMES.
       01 STEP-PTR USAGE PROCEDURE-POINTER.
       01 USER-PTR USAGE POINTER VALUE NULL.
       01 STEP-COUNT PIC 9(9) COMP-5 VALUE 0.
       01 CODE-VALUE PIC S9(9) COMP-5.
       01 KIND-VALUE PIC S9(9) COMP-5.
       01 FAILURES PIC 9(4) VALUE 0.
       LINKAGE SECTION.
       01 L-USER USAGE POINTER.
       01 L-PHASE PIC S9(9) COMP-5.
       01 L-ROWS PIC 9(18) COMP-5.
       01 L-COLS PIC 9(18) COMP-5.
       01 L-NUM USAGE POINTER.
       01 L-DEN USAGE POINTER.
       01 L-ENTER PIC S9(18) COMP-5.
       01 L-LEAVE PIC S9(18) COMP-5.
       01 L-RESULT PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 3 TO C-V(1)
           MOVE 2 TO C-V(2)
      *> a is 3 rows of 2 columns, row by row.
           MOVE 1 TO A-V(1) A-V(2) A-V(3) A-V(6)
           MOVE 3 TO A-V(4)
           MOVE 0 TO A-V(5)
           MOVE 4 TO B-V(1)
           MOVE 6 TO B-V(2)
           MOVE 3 TO B-V(3)
           MOVE -1 TO REL-V(1) REL-V(2)
           MOVE -1 TO REL-V(3)
      *> x <= 3 as the row (1, 0).
           MOVE 1 TO A-V(5)
           MOVE 0 TO A-V(6)
           MOVE 1 TO A-V(1) A-V(2) A-V(3)
           MOVE 3 TO A-V(4)
           PERFORM CHECK-FLOAT
           PERFORM CHECK-EXACT
           PERFORM CHECK-STEPS
           PERFORM CHECK-ERROR
           IF FAILURES = 0
               DISPLAY "lp: all passed"
           ELSE
               DISPLAY "lp: " FAILURES " failed"
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       CHECK-FLOAT.
           CALL "rm_finite_lp_solve" USING BY VALUE SENSE-MAX N-VAR M-ROW
               BY REFERENCE C-TAB A-TAB REL-TAB B-TAB STATUS-V X-TAB
               OBJ-V SLACK-TAB DUAL-TAB RC-TAB RM-DETAIL
               RETURNING CODE-VALUE
           IF CODE-VALUE NOT = 0 OR STATUS-V NOT = 0
               DISPLAY "FAIL lp_solve code " CODE-VALUE " status " STATUS-V
               ADD 1 TO FAILURES
           END-IF
           IF FUNCTION ABS(OBJ-V - 11) > 0.000000001
               OR FUNCTION ABS(X-V(1) - 3) > 0.000000001
               OR FUNCTION ABS(X-V(2) - 1) > 0.000000001
               DISPLAY "FAIL lp_solve value " OBJ-V " " X-V(1) " " X-V(2)
               ADD 1 TO FAILURES
           END-IF.
       CHECK-EXACT.
           MOVE 3 TO CN-V(1)
           MOVE 2 TO CN-V(2)
           MOVE 1 TO CD-V(1) CD-V(2)
           PERFORM VARYING KIND-VALUE FROM 1 BY 1 UNTIL KIND-VALUE > 6
               COMPUTE AN-V(KIND-VALUE) = A-V(KIND-VALUE)
               MOVE 1 TO AD-V(KIND-VALUE)
           END-PERFORM
           PERFORM VARYING KIND-VALUE FROM 1 BY 1 UNTIL KIND-VALUE > 3
               COMPUTE BN-V(KIND-VALUE) = B-V(KIND-VALUE)
               MOVE 1 TO BD-V(KIND-VALUE)
           END-PERFORM
           SET EO-PTR(1) TO ADDRESS OF XN-TAB
           SET EO-PTR(2) TO ADDRESS OF XD-TAB
           SET EO-PTR(3) TO ADDRESS OF ON-V
           SET EO-PTR(4) TO ADDRESS OF OD-V
           SET EO-PTR(5) TO ADDRESS OF SN-TAB
           SET EO-PTR(6) TO ADDRESS OF SD-TAB
           SET EO-PTR(7) TO ADDRESS OF DN-TAB
           SET EO-PTR(8) TO ADDRESS OF DD-TAB
           SET EO-PTR(9) TO ADDRESS OF RN-TAB
           SET EO-PTR(10) TO ADDRESS OF RD-TAB
           CALL "rm_finite_lp_solve_exact" USING BY VALUE SENSE-MAX
               N-VAR M-ROW BY REFERENCE CN-TAB CD-TAB AN-TAB AD-TAB
               REL-TAB BN-TAB BD-TAB STATUS-V EXACT-OUT RM-DETAIL
               RETURNING CODE-VALUE
           IF CODE-VALUE NOT = 0 OR STATUS-V NOT = 0
               DISPLAY "FAIL lp_solve_exact code " CODE-VALUE
               ADD 1 TO FAILURES
           END-IF
           IF ON-V NOT = 11 OR OD-V NOT = 1
               OR XN-V(1) NOT = 3 OR XN-V(2) NOT = 1
               DISPLAY "FAIL lp_solve_exact value " ON-V "/" OD-V
               ADD 1 TO FAILURES
           END-IF.
       CHECK-STEPS.
           SET STEP-PTR TO ENTRY "lp_step_cb"
           CALL "rm_finite_lp_solve_steps" USING BY VALUE SENSE-MAX
               N-VAR M-ROW BY REFERENCE CN-TAB CD-TAB AN-TAB AD-TAB
               REL-TAB BN-TAB BD-TAB BY VALUE STEP-PTR USER-PTR
               BY REFERENCE STATUS-V RM-DETAIL
               RETURNING CODE-VALUE
           IF CODE-VALUE NOT = 0 OR STATUS-V NOT = 0
               DISPLAY "FAIL lp_solve_steps code " CODE-VALUE
               ADD 1 TO FAILURES
           END-IF
           IF STEP-COUNT = 0
               DISPLAY "FAIL lp_solve_steps no step seen"
               ADD 1 TO FAILURES
           END-IF.
       CHECK-ERROR.
      *> n = 0 is invalid input: kind 1, no stop.
           CALL "rm_finite_lp_solve" USING BY VALUE SENSE-MAX BAD-N M-ROW
               BY REFERENCE C-TAB A-TAB REL-TAB B-TAB STATUS-V X-TAB
               OBJ-V SLACK-TAB DUAL-TAB RC-TAB RM-DETAIL
               RETURNING CODE-VALUE
           CALL "rm_finite_error_kind" USING BY VALUE CODE-VALUE
               RETURNING KIND-VALUE
           IF KIND-VALUE NOT = RM-FINITE-INVALID-INPUT
               DISPLAY "FAIL lp_solve kind " KIND-VALUE
               ADD 1 TO FAILURES
           END-IF.
      *> The step callback counts the tableaus and tells the solver to go on.
       STEP-ENTRY SECTION.
           ENTRY "lp_step_cb" USING BY VALUE L-USER L-PHASE L-ROWS
               L-COLS L-NUM L-DEN L-ENTER L-LEAVE
               RETURNING L-RESULT.
           ADD 1 TO STEP-COUNT
           MOVE 0 TO L-RESULT
           GOBACK.
