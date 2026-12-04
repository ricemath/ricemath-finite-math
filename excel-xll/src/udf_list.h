/* C export suffix, Excel id, argument shape, function help (units). */
UDF(schedule, SCHEDULE, schedule, "Loan payments at period end, without currency rounding. Rows: period number, payment, interest, principal, balance; amounts in principal currency units.")
UDF(balance_after, BALANCE_AFTER, four, "Loan balance after completed payments. Balance in principal currency units.")
UDF(total_interest, TOTAL_INTEREST, three, "Lifetime loan interest without currency rounding. Interest in principal currency units.")
UDF(total_paid, TOTAL_PAID, three, "Lifetime loan payments including principal. Total payments in principal currency units.")
