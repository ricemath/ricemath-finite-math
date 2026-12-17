! Made by fortran/tools/gen.py. Do not edit.
select case (name)
case ('fv')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: nper
            real(real32) :: pmt
            real(real32) :: pv
            real(real32) :: res
            rate = real(v(1), real32)
            nper = real(v(2), real32)
            pmt = real(v(3), real32)
            pv = real(v(4), real32)
            at = 5
            call fv(rate, nper, pmt, pv, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: nper
            real(real64) :: pmt
            real(real64) :: pv
            real(real64) :: res
            rate = real(v(1), real64)
            nper = real(v(2), real64)
            pmt = real(v(3), real64)
            pv = real(v(4), real64)
            at = 5
            call fv(rate, nper, pmt, pv, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('pv')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: nper
            real(real32) :: pmt
            real(real32) :: fv
            real(real32) :: res
            rate = real(v(1), real32)
            nper = real(v(2), real32)
            pmt = real(v(3), real32)
            fv = real(v(4), real32)
            at = 5
            call pv(rate, nper, pmt, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: nper
            real(real64) :: pmt
            real(real64) :: fv
            real(real64) :: res
            rate = real(v(1), real64)
            nper = real(v(2), real64)
            pmt = real(v(3), real64)
            fv = real(v(4), real64)
            at = 5
            call pv(rate, nper, pmt, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('pmt')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: nper
            real(real32) :: pv
            real(real32) :: fv
            real(real32) :: res
            rate = real(v(1), real32)
            nper = real(v(2), real32)
            pv = real(v(3), real32)
            fv = real(v(4), real32)
            at = 5
            call pmt(rate, nper, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: nper
            real(real64) :: pv
            real(real64) :: fv
            real(real64) :: res
            rate = real(v(1), real64)
            nper = real(v(2), real64)
            pv = real(v(3), real64)
            fv = real(v(4), real64)
            at = 5
            call pmt(rate, nper, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('nper')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: pmt
            real(real32) :: pv
            real(real32) :: fv
            real(real32) :: res
            rate = real(v(1), real32)
            pmt = real(v(2), real32)
            pv = real(v(3), real32)
            fv = real(v(4), real32)
            at = 5
            call nper(rate, pmt, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: pmt
            real(real64) :: pv
            real(real64) :: fv
            real(real64) :: res
            rate = real(v(1), real64)
            pmt = real(v(2), real64)
            pv = real(v(3), real64)
            fv = real(v(4), real64)
            at = 5
            call nper(rate, pmt, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('rate')
   if (single) then
         block
            integer :: at
            real(real32) :: nper
            real(real32) :: pmt
            real(real32) :: pv
            real(real32) :: fv
            real(real32) :: res
            nper = real(v(1), real32)
            pmt = real(v(2), real32)
            pv = real(v(3), real32)
            fv = real(v(4), real32)
            at = 5
            call rate(nper, pmt, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: nper
            real(real64) :: pmt
            real(real64) :: pv
            real(real64) :: fv
            real(real64) :: res
            nper = real(v(1), real64)
            pmt = real(v(2), real64)
            pv = real(v(3), real64)
            fv = real(v(4), real64)
            at = 5
            call rate(nper, pmt, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('ipmt')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            integer :: per
            real(real32) :: nper
            real(real32) :: pv
            real(real32) :: fv
            real(real32) :: res
            rate = real(v(1), real32)
            per = nint(v(2))
            nper = real(v(3), real32)
            pv = real(v(4), real32)
            fv = real(v(5), real32)
            at = 6
            call ipmt(rate, per, nper, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            integer :: per
            real(real64) :: nper
            real(real64) :: pv
            real(real64) :: fv
            real(real64) :: res
            rate = real(v(1), real64)
            per = nint(v(2))
            nper = real(v(3), real64)
            pv = real(v(4), real64)
            fv = real(v(5), real64)
            at = 6
            call ipmt(rate, per, nper, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('ppmt')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            integer :: per
            real(real32) :: nper
            real(real32) :: pv
            real(real32) :: fv
            real(real32) :: res
            rate = real(v(1), real32)
            per = nint(v(2))
            nper = real(v(3), real32)
            pv = real(v(4), real32)
            fv = real(v(5), real32)
            at = 6
            call ppmt(rate, per, nper, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            integer :: per
            real(real64) :: nper
            real(real64) :: pv
            real(real64) :: fv
            real(real64) :: res
            rate = real(v(1), real64)
            per = nint(v(2))
            nper = real(v(3), real64)
            pv = real(v(4), real64)
            fv = real(v(5), real64)
            at = 6
            call ppmt(rate, per, nper, pv, fv, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('simple_interest')
   if (single) then
         block
            integer :: at
            real(real32) :: principal
            real(real32) :: rate
            real(real32) :: time
            real(real32) :: res
            principal = real(v(1), real32)
            rate = real(v(2), real32)
            time = real(v(3), real32)
            at = 4
            call simple_interest(principal, rate, time, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: principal
            real(real64) :: rate
            real(real64) :: time
            real(real64) :: res
            principal = real(v(1), real64)
            rate = real(v(2), real64)
            time = real(v(3), real64)
            at = 4
            call simple_interest(principal, rate, time, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('compound_amount')
   if (single) then
         block
            integer :: at
            real(real32) :: principal
            real(real32) :: annual_rate
            integer :: periods_per_year
            real(real32) :: years
            real(real32) :: res
            principal = real(v(1), real32)
            annual_rate = real(v(2), real32)
            periods_per_year = nint(v(3))
            years = real(v(4), real32)
            at = 5
            call compound_amount(principal, annual_rate, periods_per_year, years, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: principal
            real(real64) :: annual_rate
            integer :: periods_per_year
            real(real64) :: years
            real(real64) :: res
            principal = real(v(1), real64)
            annual_rate = real(v(2), real64)
            periods_per_year = nint(v(3))
            years = real(v(4), real64)
            at = 5
            call compound_amount(principal, annual_rate, periods_per_year, years, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('continuous_amount')
   if (single) then
         block
            integer :: at
            real(real32) :: principal
            real(real32) :: annual_rate
            real(real32) :: years
            real(real32) :: res
            principal = real(v(1), real32)
            annual_rate = real(v(2), real32)
            years = real(v(3), real32)
            at = 4
            call continuous_amount(principal, annual_rate, years, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: principal
            real(real64) :: annual_rate
            real(real64) :: years
            real(real64) :: res
            principal = real(v(1), real64)
            annual_rate = real(v(2), real64)
            years = real(v(3), real64)
            at = 4
            call continuous_amount(principal, annual_rate, years, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('effective_rate')
   if (single) then
         block
            integer :: at
            real(real32) :: nominal_rate
            integer :: periods_per_year
            real(real32) :: res
            nominal_rate = real(v(1), real32)
            periods_per_year = nint(v(2))
            at = 3
            call effective_rate(nominal_rate, periods_per_year, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: nominal_rate
            integer :: periods_per_year
            real(real64) :: res
            nominal_rate = real(v(1), real64)
            periods_per_year = nint(v(2))
            at = 3
            call effective_rate(nominal_rate, periods_per_year, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('nominal_rate')
   if (single) then
         block
            integer :: at
            real(real32) :: effective_rate
            integer :: periods_per_year
            real(real32) :: res
            effective_rate = real(v(1), real32)
            periods_per_year = nint(v(2))
            at = 3
            call nominal_rate(effective_rate, periods_per_year, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: effective_rate
            integer :: periods_per_year
            real(real64) :: res
            effective_rate = real(v(1), real64)
            periods_per_year = nint(v(2))
            at = 3
            call nominal_rate(effective_rate, periods_per_year, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('time_to_multiple')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: multiple
            real(real32) :: res
            rate = real(v(1), real32)
            multiple = real(v(2), real32)
            at = 3
            call time_to_multiple(rate, multiple, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: multiple
            real(real64) :: res
            rate = real(v(1), real64)
            multiple = real(v(2), real64)
            at = 3
            call time_to_multiple(rate, multiple, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('annuity_pv')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: nper
            real(real32) :: payment
            real(real32) :: res
            rate = real(v(1), real32)
            nper = real(v(2), real32)
            payment = real(v(3), real32)
            at = 4
            call annuity_pv(rate, nper, payment, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: nper
            real(real64) :: payment
            real(real64) :: res
            rate = real(v(1), real64)
            nper = real(v(2), real64)
            payment = real(v(3), real64)
            at = 4
            call annuity_pv(rate, nper, payment, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('annuity_fv')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: nper
            real(real32) :: payment
            real(real32) :: res
            rate = real(v(1), real32)
            nper = real(v(2), real32)
            payment = real(v(3), real32)
            at = 4
            call annuity_fv(rate, nper, payment, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: nper
            real(real64) :: payment
            real(real64) :: res
            rate = real(v(1), real64)
            nper = real(v(2), real64)
            payment = real(v(3), real64)
            at = 4
            call annuity_fv(rate, nper, payment, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('growing_annuity_pv')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: growth
            real(real32) :: nper
            real(real32) :: payment
            real(real32) :: res
            rate = real(v(1), real32)
            growth = real(v(2), real32)
            nper = real(v(3), real32)
            payment = real(v(4), real32)
            at = 5
            call growing_annuity_pv(rate, growth, nper, payment, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: growth
            real(real64) :: nper
            real(real64) :: payment
            real(real64) :: res
            rate = real(v(1), real64)
            growth = real(v(2), real64)
            nper = real(v(3), real64)
            payment = real(v(4), real64)
            at = 5
            call growing_annuity_pv(rate, growth, nper, payment, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('perpetuity')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: payment
            real(real32) :: res
            rate = real(v(1), real32)
            payment = real(v(2), real32)
            at = 3
            call perpetuity(rate, payment, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: payment
            real(real64) :: res
            rate = real(v(1), real64)
            payment = real(v(2), real64)
            at = 3
            call perpetuity(rate, payment, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('growing_perpetuity')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: growth
            real(real32) :: payment
            real(real32) :: res
            rate = real(v(1), real32)
            growth = real(v(2), real32)
            payment = real(v(3), real32)
            at = 4
            call growing_perpetuity(rate, growth, payment, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: growth
            real(real64) :: payment
            real(real64) :: res
            rate = real(v(1), real64)
            growth = real(v(2), real64)
            payment = real(v(3), real64)
            at = 4
            call growing_perpetuity(rate, growth, payment, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('sinking_fund_payment')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32) :: nper
            real(real32) :: future_value
            real(real32) :: res
            rate = real(v(1), real32)
            nper = real(v(2), real32)
            future_value = real(v(3), real32)
            at = 4
            call sinking_fund_payment(rate, nper, future_value, res, err, timing)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64) :: nper
            real(real64) :: future_value
            real(real64) :: res
            rate = real(v(1), real64)
            nper = real(v(2), real64)
            future_value = real(v(3), real64)
            at = 4
            call sinking_fund_payment(rate, nper, future_value, res, err, timing)
            y = [real(res, real64)]
         end block
   end if
case ('straight_line')
   if (single) then
         block
            integer :: at
            real(real32) :: cost
            real(real32) :: salvage
            integer :: life
            real(real32) :: res
            cost = real(v(1), real32)
            salvage = real(v(2), real32)
            life = nint(v(3))
            at = 4
            call straight_line(cost, salvage, life, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: cost
            real(real64) :: salvage
            integer :: life
            real(real64) :: res
            cost = real(v(1), real64)
            salvage = real(v(2), real64)
            life = nint(v(3))
            at = 4
            call straight_line(cost, salvage, life, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('declining_balance')
   if (single) then
         block
            integer :: at
            real(real32) :: cost
            real(real32) :: salvage
            integer :: life
            integer :: period
            real(real32) :: res
            cost = real(v(1), real32)
            salvage = real(v(2), real32)
            life = nint(v(3))
            period = nint(v(4))
            at = 5
            call declining_balance(cost, salvage, life, period, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: cost
            real(real64) :: salvage
            integer :: life
            integer :: period
            real(real64) :: res
            cost = real(v(1), real64)
            salvage = real(v(2), real64)
            life = nint(v(3))
            period = nint(v(4))
            at = 5
            call declining_balance(cost, salvage, life, period, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('double_declining_balance')
   if (single) then
         block
            integer :: at
            real(real32) :: cost
            real(real32) :: salvage
            integer :: life
            integer :: period
            real(real32) :: res
            cost = real(v(1), real32)
            salvage = real(v(2), real32)
            life = nint(v(3))
            period = nint(v(4))
            at = 5
            call double_declining_balance(cost, salvage, life, period, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: cost
            real(real64) :: salvage
            integer :: life
            integer :: period
            real(real64) :: res
            cost = real(v(1), real64)
            salvage = real(v(2), real64)
            life = nint(v(3))
            period = nint(v(4))
            at = 5
            call double_declining_balance(cost, salvage, life, period, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('sum_of_years_digits')
   if (single) then
         block
            integer :: at
            real(real32) :: cost
            real(real32) :: salvage
            integer :: life
            integer :: period
            real(real32) :: res
            cost = real(v(1), real32)
            salvage = real(v(2), real32)
            life = nint(v(3))
            period = nint(v(4))
            at = 5
            call sum_of_years_digits(cost, salvage, life, period, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: cost
            real(real64) :: salvage
            integer :: life
            integer :: period
            real(real64) :: res
            cost = real(v(1), real64)
            salvage = real(v(2), real64)
            life = nint(v(3))
            period = nint(v(4))
            at = 5
            call sum_of_years_digits(cost, salvage, life, period, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('balance_after')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            integer :: nper
            real(real32) :: principal
            integer :: k
            real(real32) :: res
            rate = real(v(1), real32)
            nper = nint(v(2))
            principal = real(v(3), real32)
            k = nint(v(4))
            at = 5
            call balance_after(rate, nper, principal, k, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            integer :: nper
            real(real64) :: principal
            integer :: k
            real(real64) :: res
            rate = real(v(1), real64)
            nper = nint(v(2))
            principal = real(v(3), real64)
            k = nint(v(4))
            at = 5
            call balance_after(rate, nper, principal, k, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('total_interest')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            integer :: nper
            real(real32) :: principal
            real(real32) :: res
            rate = real(v(1), real32)
            nper = nint(v(2))
            principal = real(v(3), real32)
            at = 4
            call total_interest(rate, nper, principal, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            integer :: nper
            real(real64) :: principal
            real(real64) :: res
            rate = real(v(1), real64)
            nper = nint(v(2))
            principal = real(v(3), real64)
            at = 4
            call total_interest(rate, nper, principal, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('total_paid')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            integer :: nper
            real(real32) :: principal
            real(real32) :: res
            rate = real(v(1), real32)
            nper = nint(v(2))
            principal = real(v(3), real32)
            at = 4
            call total_paid(rate, nper, principal, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            integer :: nper
            real(real64) :: principal
            real(real64) :: res
            rate = real(v(1), real64)
            nper = nint(v(2))
            principal = real(v(3), real64)
            at = 4
            call total_paid(rate, nper, principal, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('npv')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            real(real32), allocatable :: values(:)
            real(real32) :: res
            rate = real(v(1), real32)
            values = real(v(2:), real32)
            at = 2
            call npv(rate, values, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            real(real64), allocatable :: values(:)
            real(real64) :: res
            rate = real(v(1), real64)
            values = real(v(2:), real64)
            at = 2
            call npv(rate, values, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('irr')
   if (single) then
         block
            integer :: at
            real(real32), allocatable :: values(:)
            real(real32) :: res
            values = real(v(1:), real32)
            at = 1
            call irr(values, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64), allocatable :: values(:)
            real(real64) :: res
            values = real(v(1:), real64)
            at = 1
            call irr(values, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('mirr')
   if (single) then
         block
            integer :: at
            real(real32) :: finance_rate
            real(real32) :: reinvest_rate
            real(real32), allocatable :: values(:)
            real(real32) :: res
            finance_rate = real(v(1), real32)
            reinvest_rate = real(v(2), real32)
            values = real(v(3:), real32)
            at = 3
            call mirr(values, finance_rate, reinvest_rate, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            real(real64) :: finance_rate
            real(real64) :: reinvest_rate
            real(real64), allocatable :: values(:)
            real(real64) :: res
            finance_rate = real(v(1), real64)
            reinvest_rate = real(v(2), real64)
            values = real(v(3:), real64)
            at = 3
            call mirr(values, finance_rate, reinvest_rate, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('add')
   if (single) then
         block
            integer :: at
            integer :: d_rows
            integer :: d_cols
            real(real32), allocatable :: a(:,:)
            real(real32), allocatable :: b(:,:)
            real(real32), allocatable :: res(:,:)
            d_rows = nint(v(1))
            d_cols = nint(v(2))
            at = 3
            a = transpose(reshape(real(v(at:at+d_rows*d_cols-1), real32), [d_cols, d_rows]))
            at = at + d_rows*d_cols
            b = transpose(reshape(real(v(at:at+d_rows*d_cols-1), real32), [d_cols, d_rows]))
            at = at + d_rows*d_cols
            call add(a, b, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_rows
            integer :: d_cols
            real(real64), allocatable :: a(:,:)
            real(real64), allocatable :: b(:,:)
            real(real64), allocatable :: res(:,:)
            d_rows = nint(v(1))
            d_cols = nint(v(2))
            at = 3
            a = transpose(reshape(real(v(at:at+d_rows*d_cols-1), real64), [d_cols, d_rows]))
            at = at + d_rows*d_cols
            b = transpose(reshape(real(v(at:at+d_rows*d_cols-1), real64), [d_cols, d_rows]))
            at = at + d_rows*d_cols
            call add(a, b, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   end if
case ('multiply')
   if (single) then
         block
            integer :: at
            integer :: d_m
            integer :: d_k
            integer :: d_p
            real(real32), allocatable :: a(:,:)
            real(real32), allocatable :: b(:,:)
            real(real32), allocatable :: res(:,:)
            d_m = nint(v(1))
            d_k = nint(v(2))
            d_p = nint(v(3))
            at = 4
            a = transpose(reshape(real(v(at:at+d_m*d_k-1), real32), [d_k, d_m]))
            at = at + d_m*d_k
            b = transpose(reshape(real(v(at:at+d_k*d_p-1), real32), [d_p, d_k]))
            at = at + d_k*d_p
            call multiply(a, b, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_m
            integer :: d_k
            integer :: d_p
            real(real64), allocatable :: a(:,:)
            real(real64), allocatable :: b(:,:)
            real(real64), allocatable :: res(:,:)
            d_m = nint(v(1))
            d_k = nint(v(2))
            d_p = nint(v(3))
            at = 4
            a = transpose(reshape(real(v(at:at+d_m*d_k-1), real64), [d_k, d_m]))
            at = at + d_m*d_k
            b = transpose(reshape(real(v(at:at+d_k*d_p-1), real64), [d_p, d_k]))
            at = at + d_k*d_p
            call multiply(a, b, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   end if
case ('power')
   if (single) then
         block
            integer :: at
            integer :: d_n
            integer :: e
            real(real32), allocatable :: a(:,:)
            real(real32), allocatable :: res(:,:)
            d_n = nint(v(1))
            e = nint(v(2))
            at = 3
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real32), [d_n, d_n]))
            at = at + d_n*d_n
            call power(a, e, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_n
            integer :: e
            real(real64), allocatable :: a(:,:)
            real(real64), allocatable :: res(:,:)
            d_n = nint(v(1))
            e = nint(v(2))
            at = 3
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real64), [d_n, d_n]))
            at = at + d_n*d_n
            call power(a, e, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   end if
case ('determinant')
   if (single) then
         block
            integer :: at
            integer :: d_n
            real(real32), allocatable :: a(:,:)
            real(real32) :: res
            d_n = nint(v(1))
            at = 2
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real32), [d_n, d_n]))
            at = at + d_n*d_n
            call determinant(a, res, err)
            y = [real(res, real64)]
         end block
   else
         block
            integer :: at
            integer :: d_n
            real(real64), allocatable :: a(:,:)
            real(real64) :: res
            d_n = nint(v(1))
            at = 2
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real64), [d_n, d_n]))
            at = at + d_n*d_n
            call determinant(a, res, err)
            y = [real(res, real64)]
         end block
   end if
case ('solve')
   if (single) then
         block
            integer :: at
            integer :: d_n
            real(real32), allocatable :: a(:,:)
            real(real32), allocatable :: b(:)
            real(real32), allocatable :: res(:)
            d_n = nint(v(1))
            at = 2
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real32), [d_n, d_n]))
            at = at + d_n*d_n
            b = real(v(at:at+d_n-1), real32)
            at = at + d_n
            call solve(a, b, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_n
            real(real64), allocatable :: a(:,:)
            real(real64), allocatable :: b(:)
            real(real64), allocatable :: res(:)
            d_n = nint(v(1))
            at = 2
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real64), [d_n, d_n]))
            at = at + d_n*d_n
            b = real(v(at:at+d_n-1), real64)
            at = at + d_n
            call solve(a, b, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   end if
case ('inverse')
   if (single) then
         block
            integer :: at
            integer :: d_n
            real(real32), allocatable :: a(:,:)
            real(real32), allocatable :: res(:,:)
            d_n = nint(v(1))
            at = 2
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real32), [d_n, d_n]))
            at = at + d_n*d_n
            call inverse(a, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_n
            real(real64), allocatable :: a(:,:)
            real(real64), allocatable :: res(:,:)
            d_n = nint(v(1))
            at = 2
            a = transpose(reshape(real(v(at:at+d_n*d_n-1), real64), [d_n, d_n]))
            at = at + d_n*d_n
            call inverse(a, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   end if
case ('is_row_stochastic')
   if (single) then
         block
            integer :: at
            integer :: d_n
            real(real32) :: tol
            real(real32), allocatable :: p(:,:)
            logical :: res
            d_n = nint(v(1))
            tol = real(v(2), real32)
            at = 3
            p = transpose(reshape(real(v(at:at+d_n*d_n-1), real32), [d_n, d_n]))
            at = at + d_n*d_n
            call is_row_stochastic(p, tol, res, err)
            y = [merge(1.0_real64, 0.0_real64, res)]
         end block
   else
         block
            integer :: at
            integer :: d_n
            real(real64) :: tol
            real(real64), allocatable :: p(:,:)
            logical :: res
            d_n = nint(v(1))
            tol = real(v(2), real64)
            at = 3
            p = transpose(reshape(real(v(at:at+d_n*d_n-1), real64), [d_n, d_n]))
            at = at + d_n*d_n
            call is_row_stochastic(p, tol, res, err)
            y = [merge(1.0_real64, 0.0_real64, res)]
         end block
   end if
case ('distribution_after')
   if (single) then
         block
            integer :: at
            integer :: d_n
            integer :: steps
            real(real32), allocatable :: p(:,:)
            real(real32), allocatable :: start(:)
            real(real32), allocatable :: res(:)
            d_n = nint(v(1))
            steps = nint(v(2))
            at = 3
            p = transpose(reshape(real(v(at:at+d_n*d_n-1), real32), [d_n, d_n]))
            at = at + d_n*d_n
            start = real(v(at:at+d_n-1), real32)
            at = at + d_n
            call distribution_after(p, start, steps, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_n
            integer :: steps
            real(real64), allocatable :: p(:,:)
            real(real64), allocatable :: start(:)
            real(real64), allocatable :: res(:)
            d_n = nint(v(1))
            steps = nint(v(2))
            at = 3
            p = transpose(reshape(real(v(at:at+d_n*d_n-1), real64), [d_n, d_n]))
            at = at + d_n*d_n
            start = real(v(at:at+d_n-1), real64)
            at = at + d_n
            call distribution_after(p, start, steps, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   end if
case ('stationary_distribution')
   if (single) then
         block
            integer :: at
            integer :: d_n
            real(real32), allocatable :: p(:,:)
            real(real32), allocatable :: res(:)
            d_n = nint(v(1))
            at = 2
            p = transpose(reshape(real(v(at:at+d_n*d_n-1), real32), [d_n, d_n]))
            at = at + d_n*d_n
            call stationary_distribution(p, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_n
            real(real64), allocatable :: p(:,:)
            real(real64), allocatable :: res(:)
            d_n = nint(v(1))
            at = 2
            p = transpose(reshape(real(v(at:at+d_n*d_n-1), real64), [d_n, d_n]))
            at = at + d_n*d_n
            call stationary_distribution(p, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   end if
case ('fundamental_matrix')
   if (single) then
         block
            integer :: at
            integer :: d_t
            real(real32), allocatable :: q(:,:)
            real(real32), allocatable :: res(:,:)
            d_t = nint(v(1))
            at = 2
            q = transpose(reshape(real(v(at:at+d_t*d_t-1), real32), [d_t, d_t]))
            at = at + d_t*d_t
            call fundamental_matrix(q, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_t
            real(real64), allocatable :: q(:,:)
            real(real64), allocatable :: res(:,:)
            d_t = nint(v(1))
            at = 2
            q = transpose(reshape(real(v(at:at+d_t*d_t-1), real64), [d_t, d_t]))
            at = at + d_t*d_t
            call fundamental_matrix(q, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   end if
case ('expected_steps')
   if (single) then
         block
            integer :: at
            integer :: d_t
            real(real32), allocatable :: q(:,:)
            real(real32), allocatable :: res(:)
            d_t = nint(v(1))
            at = 2
            q = transpose(reshape(real(v(at:at+d_t*d_t-1), real32), [d_t, d_t]))
            at = at + d_t*d_t
            call expected_steps(q, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_t
            real(real64), allocatable :: q(:,:)
            real(real64), allocatable :: res(:)
            d_t = nint(v(1))
            at = 2
            q = transpose(reshape(real(v(at:at+d_t*d_t-1), real64), [d_t, d_t]))
            at = at + d_t*d_t
            call expected_steps(q, res, err)
            if (.not. err%failed()) y = real(reshape(res, [size(res)]), real64)
         end block
   end if
case ('absorption_probabilities')
   if (single) then
         block
            integer :: at
            integer :: d_t
            integer :: d_a
            real(real32), allocatable :: q(:,:)
            real(real32), allocatable :: r(:,:)
            real(real32), allocatable :: res(:,:)
            d_t = nint(v(1))
            d_a = nint(v(2))
            at = 3
            q = transpose(reshape(real(v(at:at+d_t*d_t-1), real32), [d_t, d_t]))
            at = at + d_t*d_t
            r = transpose(reshape(real(v(at:at+d_t*d_a-1), real32), [d_a, d_t]))
            at = at + d_t*d_a
            call absorption_probabilities(q, r, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   else
         block
            integer :: at
            integer :: d_t
            integer :: d_a
            real(real64), allocatable :: q(:,:)
            real(real64), allocatable :: r(:,:)
            real(real64), allocatable :: res(:,:)
            d_t = nint(v(1))
            d_a = nint(v(2))
            at = 3
            q = transpose(reshape(real(v(at:at+d_t*d_t-1), real64), [d_t, d_t]))
            at = at + d_t*d_t
            r = transpose(reshape(real(v(at:at+d_t*d_a-1), real64), [d_a, d_t]))
            at = at + d_t*d_a
            call absorption_probabilities(q, r, res, err)
            if (.not. err%failed()) y = real(reshape(transpose(res), [size(res)]), real64)
         end block
   end if
case ('schedule')
   if (single) then
         block
            integer :: at
            real(real32) :: rate
            integer :: nper
            real(real32) :: principal
            type(rm_period_f32), allocatable :: res(:)
            integer :: number
            rate = real(v(1), real32)
            nper = nint(v(2))
            principal = real(v(3), real32)
            at = 4
            call schedule(rate, nper, principal, res, err)
            number = nint(v(4))
            if (.not. err%failed()) y = real([res(number)%payment, res(number)%interest, &
               res(number)%principal, res(number)%balance], real64)
         end block
   else
         block
            integer :: at
            real(real64) :: rate
            integer :: nper
            real(real64) :: principal
            type(rm_period), allocatable :: res(:)
            integer :: number
            rate = real(v(1), real64)
            nper = nint(v(2))
            principal = real(v(3), real64)
            at = 4
            call schedule(rate, nper, principal, res, err)
            number = nint(v(4))
            if (.not. err%failed()) y = real([res(number)%payment, res(number)%interest, &
               res(number)%principal, res(number)%balance], real64)
         end block
   end if
case default
   known = .false.
end select
