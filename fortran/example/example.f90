program example
   use, intrinsic :: iso_fortran_env, only: real64
   use, intrinsic :: iso_c_binding, only: c_int64_t
   use ricemath_finite_math
   implicit none
   real(real64) :: monthly_rate, payment, interest
   real(real64) :: dated_value
   type(rm_error) :: err

   ! A loan of 10 000 at 6 % a year, paid in 60 monthly payments.
   monthly_rate = 0.06_real64 / 12
   call pmt(monthly_rate, 60.0_real64, 10000.0_real64, 0.0_real64, payment, err)
   print '(a,f0.2)', 'monthly payment: ', payment
   call total_interest(monthly_rate, 60, 10000.0_real64, interest, err)
   print '(a,f0.2)', 'total interest: ', interest

   ! Present value of cash flows on dates (day numbers, as the spreadsheet XNPV).
   call xnpv(0.09_real64, [-10000.0_real64, 2750.0_real64, 4250.0_real64, 3250.0_real64, &
      2750.0_real64], [0_c_int64_t, 60_c_int64_t, 303_c_int64_t, 411_c_int64_t, &
      456_c_int64_t], dated_value, err)
   print '(a,f0.2)', 'xnpv: ', dated_value

   ! A rate of -200 % is not accepted.
   call pmt(-2.0_real64, 60.0_real64, 10000.0_real64, 0.0_real64, payment, err)
   if (err%failed()) then
      print '(6a)', trim(err%kind_name), ' (', trim(err%field), '): ', trim(err%reason)
   end if
end program example
