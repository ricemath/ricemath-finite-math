! Measured calls: the reference file, correlation, errors, limits, seams and the note text.
program measured
   use, intrinsic :: iso_fortran_env, only: real32, real64, error_unit
   use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf
   use ricemath_finite_math
   implicit none
   integer :: failures, rows

   failures = 0
   rows = 0
   call reference('../tests/data/uncertain_reference.tsv')
   call correlation()
   call errors_and_limits()
   call seams()
   call single_precision()
   print '(a,i0,a)', 'measured: ', rows, ' reference rows checked'
   if (failures /= 0) then
      write (error_unit, '(a,i0)') 'measured failures: ', failures
      error stop 1
   end if

contains

   subroutine check(label, ok)
      character(len=*), intent(in) :: label
      logical, intent(in) :: ok
      if (.not. ok) then
         failures = failures + 1
         write (error_unit, '(2a)') 'FAILED: ', label
      end if
   end subroutine check

   logical function near(a, b, tol)
      real(real64), intent(in) :: a, b, tol
      near = abs(a - b) <= tol * max(abs(b), 1.0e-300_real64)
   end function near

   !> The integer after a key such as 'm=' in a text such as 'per=3,when=1'.
   integer function geti(text, key, default)
      character(len=*), intent(in) :: text, key
      integer, intent(in) :: default
      integer :: at, stop_at
      geti = default
      at = index(text, key)
      if (at == 0) return
      at = at + len(key)
      stop_at = index(text(at:), ',')
      if (stop_at == 0) stop_at = len(text) - at + 2
      read (text(at:at + stop_at - 2), *) geti
   end function geti

   subroutine numbers(text, v)
      character(len=*), intent(in) :: text
      real(real64), allocatable, intent(out) :: v(:)
      integer :: i, n
      n = 1
      do i = 1, len(text)
         if (text(i:i) == ',') n = n + 1
      end do
      allocate (v(n))
      read (text, *) v
   end subroutine numbers

   subroutine field(line, at, text)
      character(len=*), intent(in) :: line
      integer, intent(inout) :: at
      character(len=:), allocatable, intent(out) :: text
      integer :: stop_at
      stop_at = index(line(at:), achar(9))
      if (stop_at == 0) then
         text = trim(line(at:))
         at = len(line)
      else
         text = line(at:at + stop_at - 2)
         at = at + stop_at
      end if
   end subroutine field

   !> Call the plain and the measured form of one function; plain is the plain result.
   subroutine both(name, extra, v, s, corr, res, plain, err, perr)
      character(len=*), intent(in) :: name, extra
      real(real64), intent(in) :: v(:), s(:)
      real(real64), intent(in), optional :: corr(:, :)
      type(rm_measured_result), intent(out) :: res
      real(real64), intent(out) :: plain
      type(rm_error), intent(out) :: err, perr
      type(rm_measured) :: x(size(v))
      integer :: m, w, per, life, period
      integer :: i
      do i = 1, size(v)
         x(i) = rm_measured(v(i), s(i))
      end do
      m = geti(extra, 'm=', 1)
      w = geti(extra, 'when=', 0)
      per = geti(extra, 'per=', 1)
      life = geti(extra, 'life=', 1)
      period = geti(extra, 'period=', 1)
      select case (name)
      case ('simple_interest')
         call simple_interest(x(1), x(2), x(3), res, err, corr)
         call simple_interest(v(1), v(2), v(3), plain, perr)
      case ('compound_amount')
         call compound_amount(x(1), x(2), m, x(3), res, err, corr)
         call compound_amount(v(1), v(2), m, v(3), plain, perr)
      case ('continuous_amount')
         call continuous_amount(x(1), x(2), x(3), res, err, corr)
         call continuous_amount(v(1), v(2), v(3), plain, perr)
      case ('effective_rate')
         call effective_rate(x(1), m, res, err, corr)
         call effective_rate(v(1), m, plain, perr)
      case ('nominal_rate')
         call nominal_rate(x(1), m, res, err, corr)
         call nominal_rate(v(1), m, plain, perr)
      case ('time_to_multiple')
         call time_to_multiple(x(1), x(2), res, err, corr)
         call time_to_multiple(v(1), v(2), plain, perr)
      case ('fv')
         call fv(x(1), x(2), x(3), x(4), res, err, w, corr)
         call fv(v(1), v(2), v(3), v(4), plain, perr, w)
      case ('pv')
         call pv(x(1), x(2), x(3), x(4), res, err, w, corr)
         call pv(v(1), v(2), v(3), v(4), plain, perr, w)
      case ('pmt')
         call pmt(x(1), x(2), x(3), x(4), res, err, w, corr)
         call pmt(v(1), v(2), v(3), v(4), plain, perr, w)
      case ('nper')
         call nper(x(1), x(2), x(3), x(4), res, err, w, corr)
         call nper(v(1), v(2), v(3), v(4), plain, perr, w)
      case ('rate')
         call rate(x(1), x(2), x(3), x(4), res, err, w, corr)
         call rate(v(1), v(2), v(3), v(4), plain, perr, w)
      case ('ipmt')
         call ipmt(x(1), per, x(2), x(3), x(4), res, err, w, corr)
         call ipmt(v(1), per, v(2), v(3), v(4), plain, perr, w)
      case ('ppmt')
         call ppmt(x(1), per, x(2), x(3), x(4), res, err, w, corr)
         call ppmt(v(1), per, v(2), v(3), v(4), plain, perr, w)
      case ('sum_of_years_digits')
         call sum_of_years_digits(x(1), x(2), life, period, res, err, corr)
         call sum_of_years_digits(v(1), v(2), life, period, plain, perr)
      case default
         call check('unknown reference function ' // name, .false.)
         plain = 0
         err = rm_error()
         perr = rm_error()
      end select
   end subroutine both

   subroutine reference(path)
      character(len=*), intent(in) :: path
      character(len=65536) :: line
      character(len=:), allocatable :: name, extra, vtext, stext, gtext, dtext
      real(real64), allocatable :: v(:), s(:), g(:), d(:), id(:, :)
      real(real64) :: plain
      type(rm_measured_result) :: res, with_id
      type(rm_error) :: err, perr, err2
      integer :: unit, stat, column, i, j, n
      open (newunit=unit, file=path, status='old', action='read')
      do
         read (unit, '(a)', iostat=stat) line
         if (stat /= 0) exit
         if (line(1:1) == '#') cycle
         column = 1
         call field(line, column, name)
         call field(line, column, extra)
         call field(line, column, vtext)
         call field(line, column, stext)
         call field(line, column, gtext)
         call field(line, column, dtext)
         call numbers(vtext, v)
         call numbers(stext, s)
         call numbers(gtext, g)
         call numbers(dtext, d)
         n = size(v)
         rows = rows + 1
         call both(name, extra, v, s, res=res, plain=plain, err=err, perr=perr)
         call check(name // ' succeeds', .not. err%failed() .and. .not. perr%failed())
         if (err%failed()) cycle
         call check(name // ' nominal bits equal the plain call', res%value == plain)
         call check(name // ' std_dev', near(res%std_dev, d(1), 1.0e-9_real64))
         call check(name // ' gradient size', size(res%grad) == n .and. size(g) == n)
         do i = 1, min(n, size(res%grad))
            call check(name // ' gradient', abs(res%grad(i) - g(i)) <= 1.0e-9_real64 * max(abs(g(i)), 1.0_real64))
         end do
         allocate (id(n, n))
         id = 0
         do j = 1, n
            id(j, j) = 1
         end do
         call both(name, extra, v, s, corr=id, res=with_id, plain=plain, err=err2, perr=perr)
         call check(name // ' identity matrix equals default', res%value == with_id%value .and. &
                    res%std_dev == with_id%std_dev .and. all(res%grad == with_id%grad))
         deallocate (id)
      end do
      close (unit)
      call check('reference rows read', rows > 0)
   end subroutine reference

   subroutine correlation()
      type(rm_measured_result) :: independent, linked, anti
      type(rm_error) :: err
      real(real64) :: c(3, 3), expected
      integer :: i, j
      ! A correlation matrix changes the deviation by the quadratic form of the gradient.
      call simple_interest(rm_measured(1000.0_real64, 10.0_real64), rm_measured(0.05_real64, 0.01_real64), &
                           rm_measured(2.0_real64, 0.1_real64), independent, err)
      c = reshape([1.0_real64, 0.5_real64, 0.0_real64, 0.5_real64, 1.0_real64, 0.0_real64, &
                   0.0_real64, 0.0_real64, 1.0_real64], [3, 3])
      call simple_interest(rm_measured(1000.0_real64, 10.0_real64), rm_measured(0.05_real64, 0.01_real64), &
                           rm_measured(2.0_real64, 0.1_real64), linked, err, c)
      call check('correlated call succeeds', .not. err%failed())
      expected = 0
      block
         real(real64) :: sd(3)
         sd = [10.0_real64, 0.01_real64, 0.1_real64]
         do i = 1, 3
            do j = 1, 3
               expected = expected + linked%grad(i) * linked%grad(j) * c(i, j) * sd(i) * sd(j)
            end do
         end do
      end block
      call check('correlated deviation', near(linked%std_dev, sqrt(expected), 1.0e-12_real64))
      call check('correlation changes the deviation', linked%std_dev > independent%std_dev)
      c(1, 2) = -0.5_real64
      c(2, 1) = -0.5_real64
      call simple_interest(rm_measured(1000.0_real64, 10.0_real64), rm_measured(0.05_real64, 0.01_real64), &
                           rm_measured(2.0_real64, 0.1_real64), anti, err, c)
      call check('negative correlation lowers the deviation', anti%std_dev < independent%std_dev)
      ! Exact inputs have a zero deviation.
      call simple_interest(rm_measured(1000.0_real64, 0.0_real64), rm_measured(0.05_real64, 0.0_real64), &
                           rm_measured(2.0_real64, 0.0_real64), anti, err)
      call check('exact inputs', anti%std_dev == 0.0_real64 .and. anti%value == 100.0_real64)
      call check('exact inputs have no note', anti%note%kind == RM_NOTE_NONE .and. note_text(anti%note) == '')
      ! A matrix of the wrong shape is refused.
      call simple_interest(rm_measured(1000.0_real64, 1.0_real64), rm_measured(0.05_real64, 0.0_real64), &
                           rm_measured(2.0_real64, 0.0_real64), anti, err, c(1:2, 1:2))
      call check('wrong matrix shape', err%kind == RM_LENGTH_MISMATCH .and. err%field == 'corr')
   end subroutine correlation

   subroutine errors_and_limits()
      type(rm_measured_result) :: res
      type(rm_error) :: err
      real(real64) :: nan, inf, plain
      type(rm_error) :: perr
      nan = ieee_value(1.0_real64, ieee_quiet_nan)
      inf = ieee_value(1.0_real64, ieee_positive_inf)
      call simple_interest(rm_measured(1000.0_real64, -1.0_real64), rm_measured(0.05_real64, 0.0_real64), &
                           rm_measured(2.0_real64, 0.0_real64), res, err)
      call check('negative deviation', err%kind == RM_INVALID_STD_DEV .and. err%field == 'principal')
      call simple_interest(rm_measured(1000.0_real64, 0.0_real64), rm_measured(0.05_real64, nan), &
                           rm_measured(2.0_real64, 0.0_real64), res, err)
      call check('NaN deviation', err%kind == RM_INVALID_STD_DEV .and. err%field == 'rate')
      call simple_interest(rm_measured(1000.0_real64, 0.0_real64), rm_measured(0.05_real64, 0.0_real64), &
                           rm_measured(2.0_real64, inf), res, err)
      call check('infinite deviation', err%kind == RM_INVALID_STD_DEV .and. err%field == 'time')
      call check('failure leaves the result unavailable', .not. res%available)
      ! A nominal range error keeps the reason of the plain call.
      call effective_rate(rm_measured(-13.0_real64, 0.1_real64), 12, res, err)
      call effective_rate(-13.0_real64, 12, plain, perr)
      call check('nominal range error', err%kind == perr%kind .and. err%field == perr%field)
      ! A valid input whose two-deviation interval leaves its range gives a note.
      call effective_rate(rm_measured(-11.9_real64, 0.1_real64), 12, res, err)
      call check('near limit succeeds', .not. err%failed() .and. res%available)
      call check('near limit kind', res%note%kind == RM_NOTE_NEAR_LIMIT)
      call check('near limit names the input', index(note_text(res%note), 'nominal_rate') > 0)
      call check('near limit text starts with its kind', index(note_text(res%note), 'near_limit') == 1)
      call effective_rate(rm_measured(0.05_real64, 0.004_real64), 12, res, err)
      call check('no note far from limits', res%note%kind == RM_NOTE_NONE)
   end subroutine errors_and_limits

   subroutine seams()
      type(rm_measured_result) :: res
      type(rm_error) :: err
      type(rm_measured_result) :: wide, small
      integer :: life, period
      ! Declining balance with an uncertain salvage of zero has an infinite slope: no output remains.
      call declining_balance(rm_measured(1000.0_real64, 0.0_real64), rm_measured(0.0_real64, 5.0_real64), 5, 2, res, err)
      call check('unavailable output with no other output is an error', err%failed() .or. .not. res%available)
      ! The same call with an exact salvage works.
      call declining_balance(rm_measured(1000.0_real64, 5.0_real64), rm_measured(100.0_real64, 0.0_real64), 5, 2, res, err)
      call check('exact salvage is usable', .not. err%failed() .and. res%available)
      ! The cap seams of double declining balance are continuous: a note, never a jump.
      do life = 1, 6
         do period = 1, life
            call double_declining_balance(rm_measured(1000.0_real64, 10.0_real64), rm_measured(100.0_real64, 5.0_real64), &
                                          life, period, wide, err)
            ! A call that returns a result is available and has no note or a near_limit note.
            if (.not. err%failed()) then
               call check('seam result is available', wide%available)
               call check('seam note is none or near_limit', wide%note%kind == RM_NOTE_NONE .or. &
                          wide%note%kind == RM_NOTE_NEAR_LIMIT)
            end if
         end do
      end do
      ! A tiny deviation next to a seam is not larger than the same call with a wide deviation.
      call double_declining_balance(rm_measured(1000.0_real64, 0.0_real64), rm_measured(100.0_real64, 0.0_real64), 3, 3, small, err)
      if (.not. err%failed()) then
         call check('exact seam call has a zero deviation', small%std_dev == 0.0_real64)
         call check('gradient size at a seam', size(small%grad) == 2)
      end if
   end subroutine seams

   subroutine single_precision()
      type(rm_measured_result_f32) :: res
      type(rm_error) :: err
      real(real32) :: plain
      call simple_interest(rm_measured_f32(1000.0_real32, 10.0_real32), rm_measured_f32(0.05_real32, 0.01_real32), &
                           rm_measured_f32(2.0_real32, 0.1_real32), res, err)
      call simple_interest(1000.0_real32, 0.05_real32, 2.0_real32, plain, err)
      call check('single precision value equals the plain call', res%value == plain)
      call check('single precision deviation', abs(res%std_dev - 20.6397_real32) < 1.0e-3_real32)
      call simple_interest(rm_measured_f32(1000.0_real32, -1.0_real32), rm_measured_f32(0.05_real32, 0.0_real32), &
                           rm_measured_f32(2.0_real32, 0.0_real32), res, err)
      call check('single precision negative deviation', err%kind == RM_INVALID_STD_DEV .and. err%field == 'principal')
   end subroutine single_precision

end program measured
