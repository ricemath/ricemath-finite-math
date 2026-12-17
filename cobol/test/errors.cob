      *> Input that the C library rejects gives a status; the process goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ERRORS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "rmfinite.cpy".
       01 BAD-RATE COMP-2 VALUE -2.
       01 NPER COMP-2 VALUE 60.
       01 PV COMP-2 VALUE 10000.
       01 FV COMP-2 VALUE 0.
       01 WHEN-FLAG PIC S9(9) COMP-5 VALUE 0.
       01 OUT-VALUE COMP-2 VALUE 7.
       01 CODE-VALUE PIC S9(9) COMP-5.
       01 KIND-VALUE PIC S9(9) COMP-5.
       01 VALUES-TAB.
          05 VAL COMP-2 OCCURS 2 TIMES.
       01 COUNT-VALUE PIC 9(18) COMP-5 VALUE 2.
       01 PTR USAGE POINTER.
       01 NULL-PTR USAGE POINTER VALUE NULL.
       01 TEXT-IN PIC X(40) BASED.
       01 TEXT-OUT PIC X(40).
       01 FAILURES PIC 9(4) VALUE 0.
       PROCEDURE DIVISION.
      *> A rate below -1: kind invalid_input (1), argument 0.
           CALL "rm_finite_pmt" USING BY VALUE BAD-RATE NPER PV FV
               WHEN-FLAG BY REFERENCE OUT-VALUE RM-DETAIL
               RETURNING CODE-VALUE
           IF CODE-VALUE NOT = 1 + 256 * 1
               DISPLAY "FAIL pmt code " CODE-VALUE
               ADD 1 TO FAILURES
           END-IF
           IF OUT-VALUE NOT = 7
               DISPLAY "FAIL out changed"
               ADD 1 TO FAILURES
           END-IF
           IF RM-DETAIL-CODE NOT = CODE-VALUE
               DISPLAY "FAIL detail code"
               ADD 1 TO FAILURES
           END-IF
           CALL "rm_finite_error_kind" USING BY VALUE CODE-VALUE
               RETURNING KIND-VALUE
           IF KIND-VALUE NOT = RM-FINITE-INVALID-INPUT
               DISPLAY "FAIL kind " KIND-VALUE
               ADD 1 TO FAILURES
           END-IF
      *> The kind name is a C string that the library owns.
           CALL "rm_finite_error_kind_name" USING BY VALUE CODE-VALUE
               RETURNING PTR
           SET ADDRESS OF TEXT-IN TO PTR
           UNSTRING TEXT-IN DELIMITED BY X"00" INTO TEXT-OUT
           IF TEXT-OUT NOT = "invalid_input"
               DISPLAY "FAIL kind name " TEXT-OUT
               ADD 1 TO FAILURES
           END-IF
      *> A null pointer gives kind 6 and no stop.
           CALL "rm_finite_irr" USING BY VALUE NULL-PTR COUNT-VALUE
               BY REFERENCE OUT-VALUE RM-DETAIL
               RETURNING CODE-VALUE
           CALL "rm_finite_error_kind" USING BY VALUE CODE-VALUE
               RETURNING KIND-VALUE
           IF KIND-VALUE NOT = RM-FINITE-NULL-POINTER
               DISPLAY "FAIL null kind " KIND-VALUE
               ADD 1 TO FAILURES
           END-IF
      *> The version string is not empty.
           CALL "rm_finite_version" RETURNING PTR
           SET ADDRESS OF TEXT-IN TO PTR
           IF TEXT-IN(1:1) = SPACE OR TEXT-IN(1:1) = X"00"
               DISPLAY "FAIL version"
               ADD 1 TO FAILURES
           END-IF
      *> A call after a failure still works.
           MOVE 0.005 TO VAL(1)
           CALL "rm_finite_pmt" USING BY VALUE VAL(1) NPER PV FV
               WHEN-FLAG BY REFERENCE OUT-VALUE RM-DETAIL
               RETURNING CODE-VALUE
           IF CODE-VALUE NOT = 0
               DISPLAY "FAIL later call " CODE-VALUE
               ADD 1 TO FAILURES
           END-IF
           DISPLAY "errors: failed " FAILURES
           IF FAILURES NOT = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
