
   !> Bonds, day counts and the step-by-step exact simplex (written by hand; double precision only).
   public :: bond_price, bond_yield, bond_duration, zero_coupon_price, zero_coupon_yield
   public :: day_count_factor, days_between, is_leap_year, lp_solve_steps, lp_step_callback

   abstract interface
      !> Called for each tableau. num and den are (rows+1) by (cols+1); the last row is the cost row.
      !> entering and leaving are -1 when none. Return 0 to go on, any other value to stop.
      function lp_step_callback(phase, rows, cols, num, den, entering, leaving) result(stop)
         import :: c_int64_t
         integer, intent(in) :: phase, rows, cols
         integer(c_int64_t), intent(in) :: num(:,:), den(:,:)
         integer, intent(in) :: entering, leaving
         integer :: stop
      end function lp_step_callback
   end interface

   type :: step_holder
      procedure(lp_step_callback), pointer, nopass :: call_back => null()
   end type step_holder

   interface
      function c_bond_price(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, &
         yield_rate, out, detail) bind(c, name="rm_finite_bond_price") result(code)
         import
         real(c_double), value :: face, coupon_rate, redemption, next_coupon_fraction, yield_rate
         integer(c_int32_t), value :: frequency, periods
         real(c_double), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_bond_price
      function c_bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, &
         next_coupon_fraction, out, detail) bind(c, name="rm_finite_bond_yield") result(code)
         import
         real(c_double), value :: dirty_price, face, coupon_rate, redemption, next_coupon_fraction
         integer(c_int32_t), value :: frequency, periods
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_bond_yield
      function c_bond_duration(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, &
         yield_rate, out, detail) bind(c, name="rm_finite_bond_duration") result(code)
         import
         real(c_double), value :: face, coupon_rate, redemption, next_coupon_fraction, yield_rate
         integer(c_int32_t), value :: frequency, periods
         real(c_double), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_bond_duration
      function c_zero_coupon_price(face, yield_rate, frequency, years, out, detail) &
         bind(c, name="rm_finite_zero_coupon_price") result(code)
         import
         real(c_double), value :: face, yield_rate, years
         integer(c_int32_t), value :: frequency
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_zero_coupon_price
      function c_zero_coupon_yield(price, face, frequency, years, out, detail) &
         bind(c, name="rm_finite_zero_coupon_yield") result(code)
         import
         real(c_double), value :: price, face, years
         integer(c_int32_t), value :: frequency
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_zero_coupon_yield
      function c_day_count_factor(sy, sm, sd, ey, em, ed, convention, ny, nm, nd, frequency, out, fraction, &
         detail) bind(c, name="rm_finite_day_count_factor") result(code)
         import
         integer(c_int32_t), value :: sy, sm, sd, ey, em, ed, convention, ny, nm, nd, frequency
         real(c_double), intent(inout) :: out
         integer(c_int64_t), intent(inout) :: fraction(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_day_count_factor
      function c_days_between(sy, sm, sd, ey, em, ed, out, detail) &
         bind(c, name="rm_finite_days_between") result(code)
         import
         integer(c_int32_t), value :: sy, sm, sd, ey, em, ed
         integer(c_int64_t), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_days_between
      function c_is_leap_year(year, out, detail) bind(c, name="rm_finite_is_leap_year") result(code)
         import
         integer(c_int32_t), value :: year
         integer(c_int32_t), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_is_leap_year
      function c_lp_solve_steps(sense, n, m, cn, cd, an, ad, rel, bn, bd, callback, user, status, detail) &
         bind(c, name="rm_finite_lp_solve_steps") result(code)
         import
         integer(c_int32_t), value :: sense
         integer(c_size_t), value :: n, m
         integer(c_int64_t), intent(in) :: cn(*), cd(*), an(*), ad(*), bn(*), bd(*)
         integer(c_int32_t), intent(in) :: rel(*)
         type(c_funptr), value :: callback
         type(c_ptr), value :: user
         integer(c_int32_t), intent(out) :: status
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_lp_solve_steps
   end interface
