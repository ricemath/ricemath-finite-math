
   !> Dirty price, accrued interest and clean price of a bond: res(1:3).
   subroutine bond_price(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, &
      yield_rate, res, err)
      real(c_double), intent(in) :: face, coupon_rate, redemption, next_coupon_fraction, yield_rate
      integer, intent(in) :: frequency, periods
      real(c_double), intent(out) :: res(3)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (bad_count(frequency, 'frequency', 3, err)) return
      if (bad_count(periods, 'periods', 4, err)) return
      code = c_bond_price(face, coupon_rate, int(frequency, c_int32_t), int(periods, c_int32_t), &
         redemption, next_coupon_fraction, yield_rate, res, detail)
      call read_error(code, detail, err)
   end subroutine bond_price

   !> Yield of a bond for a dirty price.
   subroutine bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, &
      next_coupon_fraction, res, err)
      real(c_double), intent(in) :: dirty_price, face, coupon_rate, redemption, next_coupon_fraction
      integer, intent(in) :: frequency, periods
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (bad_count(frequency, 'frequency', 4, err)) return
      if (bad_count(periods, 'periods', 5, err)) return
      code = c_bond_yield(dirty_price, face, coupon_rate, int(frequency, c_int32_t), &
         int(periods, c_int32_t), redemption, next_coupon_fraction, res, detail)
      call read_error(code, detail, err)
   end subroutine bond_yield

   !> Macaulay duration, modified duration, convexity and price change for 1 basis point: res(1:4).
   subroutine bond_duration(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, &
      yield_rate, res, err)
      real(c_double), intent(in) :: face, coupon_rate, redemption, next_coupon_fraction, yield_rate
      integer, intent(in) :: frequency, periods
      real(c_double), intent(out) :: res(4)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (bad_count(frequency, 'frequency', 3, err)) return
      if (bad_count(periods, 'periods', 4, err)) return
      code = c_bond_duration(face, coupon_rate, int(frequency, c_int32_t), int(periods, c_int32_t), &
         redemption, next_coupon_fraction, yield_rate, res, detail)
      call read_error(code, detail, err)
   end subroutine bond_duration

   !> Price of a zero coupon bond.
   subroutine zero_coupon_price(face, yield_rate, frequency, years, res, err)
      real(c_double), intent(in) :: face, yield_rate, years
      integer, intent(in) :: frequency
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (bad_count(frequency, 'frequency', 3, err)) return
      code = c_zero_coupon_price(face, yield_rate, int(frequency, c_int32_t), years, res, detail)
      call read_error(code, detail, err)
   end subroutine zero_coupon_price

   !> Yield of a zero coupon bond.
   subroutine zero_coupon_yield(price, face, frequency, years, res, err)
      real(c_double), intent(in) :: price, face, years
      integer, intent(in) :: frequency
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (bad_count(frequency, 'frequency', 3, err)) return
      code = c_zero_coupon_yield(price, face, int(frequency, c_int32_t), years, res, detail)
      call read_error(code, detail, err)
   end subroutine zero_coupon_yield

   !> Year fraction between two dates. start, end_date and next_date are (year, month, day).
   !> convention: 0 30/360 bond basis, 1 30E/360, 2 Actual/360, 3 Actual/365 fixed, 4 Actual/364,
   !> 5 Actual/Actual ISDA, 6 Actual/Actual ICMA (next_date and frequency are used only for 6).
   !> fraction holds the numerator and the denominator.
   subroutine day_count_factor(start, end_date, convention, next_date, frequency, factor, fraction, err)
      integer, intent(in) :: start(3), end_date(3), convention, next_date(3), frequency
      real(c_double), intent(out) :: factor
      integer(c_int64_t), intent(out) :: fraction(2)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      factor = 0
      fraction = 0
      if (bad_count(frequency, 'frequency', 11, err)) return
      if (bad_count(start(2), 'start_month', 2, err)) return
      if (bad_count(start(3), 'start_day', 3, err)) return
      if (bad_count(end_date(2), 'end_month', 5, err)) return
      if (bad_count(end_date(3), 'end_day', 6, err)) return
      if (bad_count(next_date(2), 'next_month', 8, err)) return
      if (bad_count(next_date(3), 'next_day', 9, err)) return
      code = c_day_count_factor(int(start(1), c_int32_t), int(start(2), c_int32_t), &
         int(start(3), c_int32_t), int(end_date(1), c_int32_t), int(end_date(2), c_int32_t), &
         int(end_date(3), c_int32_t), int(convention, c_int32_t), int(next_date(1), c_int32_t), &
         int(next_date(2), c_int32_t), int(next_date(3), c_int32_t), int(frequency, c_int32_t), &
         factor, fraction, detail)
      call read_error(code, detail, err)
   end subroutine day_count_factor

   !> Days from start to end_date; each date is (year, month, day).
   subroutine days_between(start, end_date, res, err)
      integer, intent(in) :: start(3), end_date(3)
      integer(c_int64_t), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (bad_count(start(2), 'start_month', 2, err)) return
      if (bad_count(start(3), 'start_day', 3, err)) return
      if (bad_count(end_date(2), 'end_month', 5, err)) return
      if (bad_count(end_date(3), 'end_day', 6, err)) return
      code = c_days_between(int(start(1), c_int32_t), int(start(2), c_int32_t), int(start(3), c_int32_t), &
         int(end_date(1), c_int32_t), int(end_date(2), c_int32_t), int(end_date(3), c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine days_between

   !> .true. when the year is a leap year.
   subroutine is_leap_year(year, res, err)
      integer, intent(in) :: year
      logical, intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, flag
      res = .false.
      flag = 0
      code = c_is_leap_year(int(year, c_int32_t), flag, detail)
      call read_error(code, detail, err)
      res = flag == 1
   end subroutine is_leap_year

   !> Reports a negative value that must be 0 or more (C takes an unsigned value).
   function bad_count(value, field, position, err) result(bad)
      integer, intent(in) :: value, position
      character(len=*), intent(in) :: field
      type(rm_error), intent(inout) :: err
      logical :: bad
      bad = value < 0
      if (bad) call local_error(err, RM_INVALID_INPUT, position, field, 'must be 0 or more')
   end function bad_count

   !> The function that C calls for each tableau; it calls the Fortran callback.
   function step_trampoline(user, phase, rows, cols, num, den, entering, leaving) bind(c) result(stop)
      type(c_ptr), value :: user
      integer(c_int32_t), value :: phase
      integer(c_size_t), value :: rows, cols
      type(c_ptr), value :: num, den
      integer(c_int64_t), value :: entering, leaving
      integer(c_int32_t) :: stop
      type(step_holder), pointer :: holder
      integer(c_int64_t), pointer :: pn(:), pd(:)
      integer :: r, c
      call c_f_pointer(user, holder)
      r = int(rows) + 1
      c = int(cols) + 1
      call c_f_pointer(num, pn, [r * c])
      call c_f_pointer(den, pd, [r * c])
      stop = int(holder%call_back(int(phase), int(rows), int(cols), &
         transpose(reshape(pn, [c, r])), transpose(reshape(pd, [c, r])), &
         int(entering), int(leaving)), c_int32_t)
   end function step_trampoline

   !> Solves an exact linear program and calls callback for each tableau. status: 0 optimal,
   !> 1 infeasible, 2 unbounded. A callback that returns a value other than 0 stops the solve with an error.
   subroutine lp_solve_steps(sense, c_num, c_den, a_num, a_den, relations, b_num, b_den, callback, &
      status, err)
      integer, intent(in) :: sense
      integer(c_int64_t), intent(in) :: c_num(:), c_den(:), a_num(:,:), a_den(:,:), b_num(:), b_den(:)
      integer, intent(in) :: relations(:)
      procedure(lp_step_callback) :: callback
      integer, intent(out) :: status
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      type(step_holder), target :: holder
      integer(c_int32_t) :: code, st
      integer(c_int32_t), allocatable :: rel(:)
      integer(c_int64_t), allocatable :: an(:), ad(:)
      integer :: n, m, i, j
      status = 0
      n = size(c_num)
      m = size(b_num)
      if (size(c_den) /= n .or. size(b_den) /= m .or. any(shape(a_num) /= [m, n]) .or. &
          any(shape(a_den) /= [m, n])) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'a', 'the shape does not fit the other inputs')
         return
      end if
      if (size(relations) /= m) then
         call local_error(err, RM_LENGTH_MISMATCH, 3, 'relations', 'the shape does not fit the other inputs')
         return
      end if
      if (n < 1 .or. m < 1 .or. n > 64 .or. m > 64) then
         call local_error(err, RM_INVALID_INPUT, 1, 'n', 'n and m must be 1 to 64')
         return
      end if
      allocate(an(m*n), ad(m*n))
      do i = 1, m
         do j = 1, n
            an((i-1)*n + j) = a_num(i, j)
            ad((i-1)*n + j) = a_den(i, j)
         end do
      end do
      rel = int(relations, c_int32_t)
      holder%call_back => callback
      st = 0
      code = c_lp_solve_steps(int(sense, c_int32_t), int(n, c_size_t), int(m, c_size_t), c_num, c_den, &
         an, ad, rel, b_num, b_den, c_funloc(step_trampoline), c_loc(holder), st, detail)
      call read_error(code, detail, err)
      if (code == 0) status = int(st)
   end subroutine lp_solve_steps
