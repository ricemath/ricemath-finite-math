      *> rm_finite_period_f32 (float): 20 bytes. Use after 01 RM-PERIODS-F32.
          05 RM-PERIOD-F32 OCCURS 1200 TIMES.
             10 RM-PERIOD-F32-NUMBER    PIC 9(9) COMP-5.
             10 RM-PERIOD-F32-PAYMENT   COMP-1.
             10 RM-PERIOD-F32-INTEREST  COMP-1.
             10 RM-PERIOD-F32-PRINCIPAL COMP-1.
             10 RM-PERIOD-F32-BALANCE   COMP-1.
