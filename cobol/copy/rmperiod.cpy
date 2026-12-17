      *> rm_finite_period (double): 40 bytes. Use after 01 RM-PERIODS.
          05 RM-PERIOD OCCURS 1200 TIMES.
             10 RM-PERIOD-NUMBER    PIC 9(9) COMP-5.
             10 FILLER              PIC X(4).
             10 RM-PERIOD-PAYMENT   COMP-2.
             10 RM-PERIOD-INTEREST  COMP-2.
             10 RM-PERIOD-PRINCIPAL COMP-2.
             10 RM-PERIOD-BALANCE   COMP-2.
