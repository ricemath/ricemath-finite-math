      *> Made by cobol/tools/gen.py. Do not edit. COPY it in PROCEDURE DIVISION, after
      *> the last statement of your program. PERFORM RM-<NAME>-U to run an entry.
      *> Each entry calls rm_finite_<name>_propagate with the arrays by reference.
       RM-DECODE-U.
           MOVE 0 TO RMU-NOTE-KIND RMU-NOTE-POSITION
           MOVE SPACES TO RMU-NOTE-TEXT
           IF RMU-CODE = RM-FINITE-OK AND RMU-OUT-NOTE NOT = 0
               COMPUTE RMU-NOTE-KIND = FUNCTION MOD(RMU-OUT-NOTE, 256)
               IF RMU-OUT-NOTE >= 256
                   COMPUTE RMU-NOTE-POSITION = RMU-OUT-NOTE / 256
               END-IF
               PERFORM RM-NOTE-TEXT-U
           END-IF
           INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
           INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE.
      *> The text of the note in RMU-OUT-NOTE.
       RM-NOTE-TEXT-U.
           MOVE RMU-OUT-NOTE TO RMU-NOTE-WORK
           CALL "rm_finite_math_note_text" USING BY VALUE RMU-NOTE-WORK
               RETURNING RMU-NOTE-PTR
           MOVE SPACES TO RMU-NOTE-TEXT
           IF RMU-NOTE-PTR NOT = NULL
               SET ADDRESS OF RMU-NOTE-BASED TO RMU-NOTE-PTR
               UNSTRING RMU-NOTE-BASED DELIMITED BY X"00" INTO RMU-NOTE-TEXT
           END-IF.
      *> fv: 4 measured inputs (rate, nper, pmt, pv).
       RM-FV-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_fv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_fv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> pv: 4 measured inputs (rate, nper, pmt, fv).
       RM-PV-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_pv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_pv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> pmt: 4 measured inputs (rate, nper, pv, fv).
       RM-PMT-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_pmt_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_pmt_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> nper: 4 measured inputs (rate, pmt, pv, fv).
       RM-NPER-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_nper_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_nper_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> rate: 4 measured inputs (nper, pmt, pv, fv).
       RM-RATE-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_rate_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_rate_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> ipmt: 4 measured inputs (rate, nper, pv, fv).
       RM-IPMT-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_ipmt_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-PER
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_ipmt_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-PER
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> ppmt: 4 measured inputs (rate, nper, pv, fv).
       RM-PPMT-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_ppmt_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-PER
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_ppmt_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-PER
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> simple_interest: 3 measured inputs (principal, rate, time).
       RM-SIMPLE-INTEREST-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_simple_interest_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_simple_interest_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> compound_amount: 3 measured inputs (principal, annual_rate, years).
       RM-COMPOUND-AMOUNT-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_compound_amount_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-PERIODS-PER-YEAR
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_compound_amount_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-PERIODS-PER-YEAR
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> continuous_amount: 3 measured inputs (principal, annual_rate, years).
       RM-CONTINUOUS-AMOUNT-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_continuous_amount_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_continuous_amount_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> effective_rate: 1 measured inputs (nominal_rate).
       RM-EFFECTIVE-RATE-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_effective_rate_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-PERIODS-PER-YEAR
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_effective_rate_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-PERIODS-PER-YEAR
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> nominal_rate: 1 measured inputs (effective_rate).
       RM-NOMINAL-RATE-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_nominal_rate_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-PERIODS-PER-YEAR
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_nominal_rate_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-PERIODS-PER-YEAR
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> time_to_multiple: 2 measured inputs (rate, multiple).
       RM-TIME-TO-MULTIPLE-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_time_to_multiple_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_time_to_multiple_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> annuity_pv: 3 measured inputs (rate, nper, payment).
       RM-ANNUITY-PV-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_annuity_pv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_annuity_pv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> annuity_fv: 3 measured inputs (rate, nper, payment).
       RM-ANNUITY-FV-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_annuity_fv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_annuity_fv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> growing_annuity_pv: 4 measured inputs (rate, growth, nper, payment).
       RM-GROWING-ANNUITY-PV-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_growing_annuity_pv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_growing_annuity_pv_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> perpetuity: 2 measured inputs (rate, payment).
       RM-PERPETUITY-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_perpetuity_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_perpetuity_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> growing_perpetuity: 3 measured inputs (rate, growth, payment).
       RM-GROWING-PERPETUITY-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_growing_perpetuity_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_growing_perpetuity_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> sinking_fund_payment: 3 measured inputs (rate, nper, future_value).
       RM-SINKING-FUND-PAYMENT-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_sinking_fund_payment_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_sinking_fund_payment_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-WHEN
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> straight_line: 2 measured inputs (cost, salvage).
       RM-STRAIGHT-LINE-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_straight_line_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-LIFE
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_straight_line_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-LIFE
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> declining_balance: 2 measured inputs (cost, salvage).
       RM-DECLINING-BALANCE-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_declining_balance_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-LIFE
                   BY VALUE RMU-INT-PERIOD
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_declining_balance_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-LIFE
                   BY VALUE RMU-INT-PERIOD
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> double_declining_balance: 2 measured inputs (cost, salvage).
       RM-DOUBLE-DECLINING-BALANCE-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_double_declining_balance_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-LIFE
                   BY VALUE RMU-INT-PERIOD
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_double_declining_balance_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-LIFE
                   BY VALUE RMU-INT-PERIOD
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> sum_of_years_digits: 2 measured inputs (cost, salvage).
       RM-SUM-OF-YEARS-DIGITS-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_sum_of_years_digits_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-LIFE
                   BY VALUE RMU-INT-PERIOD
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_sum_of_years_digits_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-LIFE
                   BY VALUE RMU-INT-PERIOD
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> balance_after: 2 measured inputs (rate, principal).
       RM-BALANCE-AFTER-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_balance_after_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-NPER
                   BY VALUE RMU-INT-K
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_balance_after_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-NPER
                   BY VALUE RMU-INT-K
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> total_interest: 2 measured inputs (rate, principal).
       RM-TOTAL-INTEREST-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_total_interest_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-NPER
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_total_interest_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-NPER
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
      *> total_paid: 2 measured inputs (rate, principal).
       RM-TOTAL-PAID-U.
           IF RMU-USE-CORR = 1
               CALL "rm_finite_total_paid_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY REFERENCE RMU-CORRS
                   BY VALUE RMU-INT-NPER
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           ELSE
               CALL "rm_finite_total_paid_propagate" USING
                   BY REFERENCE RMU-VALUES RMU-STD-DEVS
                   BY VALUE RMU-NULL
                   BY VALUE RMU-INT-NPER
                   BY REFERENCE RMU-OUT-VALUE RMU-OUT-STD-DEV RMU-OUT-NOTE RMU-GRADS RM-DETAIL
                   RETURNING RMU-CODE
           END-IF
           PERFORM RM-DECODE-U.
