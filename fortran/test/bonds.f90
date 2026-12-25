! Replays tests/fixtures/bonds.tsv and daycount.tsv with the tolerances of tests/bonds.rs and
! tests/daycount.rs, runs lp_solve_steps, and gives one invalid input for each function.
program bonds
   use, intrinsic :: iso_fortran_env, only: real64, int64
   use, intrinsic :: iso_c_binding, only: c_int64_t
   use ricemath_finite_math
   implicit none
   character(len=4096) :: line
   real(real64), allocatable :: v(:)
   real(real64) :: p(3), d(4), y, z, eps, worst_p, worst_d, worst_y, worst_z, scale, f, o
   integer(c_int64_t) :: fr(2), days
   type(rm_error) :: err
   integer :: steps, unit, stat, failures, np, nz, nd, ni, status
   logical :: leap

   eps = epsilon(1.0_real64)
   failures = 0
   worst_p = 0; worst_d = 0; worst_y = 0; worst_z = 0
   np = 0; nz = 0; nd = 0; ni = 0
   open (newunit=unit, file='../tests/fixtures/bonds.tsv', status='old', action='read')
   do
      read (unit, '(a)', iostat=stat) line
      if (stat /= 0) exit
      if (line(1:6) == 'price' // achar(9)) then
         call values(line(7:), v)
         call bond_price(v(1), v(2), nint(v(3)), nint(v(4)), v(5), v(6), v(7), p, err)
         if (err%failed()) failures = failures + 1
         worst_p = max(worst_p, rel(p(1), v(8)), rel(p(2), v(9)), rel(p(3), v(10)))
         call bond_duration(v(1), v(2), nint(v(3)), nint(v(4)), v(5), v(6), v(7), d, err)
         if (err%failed()) failures = failures + 1
         worst_d = max(worst_d, rel(d(1), v(11)), rel(d(2), v(12)), rel(d(3), v(13)), rel(d(4), v(14)))
         np = np + 1
      else if (line(1:6) == 'yield' // achar(9)) then
         call values(line(7:), v)
         call bond_yield(v(7), v(1), v(2), nint(v(3)), nint(v(4)), v(5), v(6), y, err)
         if (err%failed()) failures = failures + 1
         call bond_duration(v(1), v(2), nint(v(3)), nint(v(4)), v(5), v(6), v(8), d, err)
         scale = abs(v(8)) + 1 / d(2)
         worst_y = max(worst_y, abs(y - v(8)) / (eps * scale))
      else if (line(1:5) == 'zero' // achar(9)) then
         call values(line(6:), v)
         call zero_coupon_price(v(1), v(4), nint(v(2)), v(3), z, err)
         if (err%failed()) failures = failures + 1
         worst_z = max(worst_z, rel(z, v(5)))
         call zero_coupon_yield(v(5), v(1), nint(v(2)), v(3), z, err)
         if (err%failed()) failures = failures + 1
         worst_z = max(worst_z, abs(z - v(6)) / (eps * (abs(v(6)) + 1 / v(3))))
         nz = nz + 1
      end if
   end do
   close (unit)
   print '(a,i0,a,i0,a)', 'bonds: ', np, ' price rows, ', nz, ' zero rows'
   if (np < 150 .or. nz < 50) failures = failures + 1
   if (worst_p > 16 .or. worst_y > 16 .or. worst_z > 16 .or. worst_d > 256) failures = failures + 1

   open (newunit=unit, file='../tests/fixtures/daycount.tsv', status='old', action='read')
   do
      read (unit, '(a)', iostat=stat) line
      if (stat /= 0) exit
      if (line(1:5) == 'pair' // achar(9)) then
         call values(line(6:), v, 7)
         call days_between(nint(v(1:3)), nint(v(4:6)), days, err)
         if (err%failed() .or. days /= nint(v(7), int64)) failures = failures + 1
         nd = nd + 1
      else if (line(1:5) == 'icma' // achar(9)) then
         call values(line(6:), v, 10)
         call day_count_factor(nint(v(1:3)), nint(v(4:6)), 6, nint(v(7:9)), nint(v(10)), f, fr, err)
         if (err%failed()) failures = failures + 1
         o = fraction_value(line(6:))
         if (abs(f - o) > 4 * eps * abs(o)) failures = failures + 1
         ni = ni + 1
      end if
   end do
   close (unit)
   print '(a,i0,a,i0,a)', 'daycount: ', nd, ' pair rows, ', ni, ' icma rows'
   if (nd < 1000 .or. ni < 100) failures = failures + 1

   ! Known values.
   call is_leap_year(2024, leap, err)
   if (err%failed() .or. .not. leap) failures = failures + 1
   call is_leap_year(1900, leap, err)
   if (err%failed() .or. leap) failures = failures + 1
   call day_count_factor([2024, 1, 1], [2024, 7, 1], 3, [2024, 1, 1], 0, f, fr, err)
   if (err%failed() .or. abs(f - 182.0_real64 / 365) > 4 * eps) failures = failures + 1

   ! One invalid input for each function.
   call bond_price(100.0_real64, 0.05_real64, 1, 1, 100.0_real64, 1.0_real64, 0.0_real64, p, err)
   if (err%failed()) failures = failures + 1
   call bond_price(100.0_real64, 0.05_real64, 0, 1, 100.0_real64, 1.0_real64, 0.0_real64, p, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call bond_price(100.0_real64, 0.05_real64, -1, 1, 100.0_real64, 1.0_real64, 0.0_real64, p, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call bond_duration(100.0_real64, 0.05_real64, 0, 1, 100.0_real64, 1.0_real64, 0.0_real64, d, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call bond_yield(100.0_real64, 100.0_real64, 0.05_real64, 0, 1, 100.0_real64, 1.0_real64, y, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call zero_coupon_price(1000.0_real64, 0.01_real64, 0, 1.0_real64, z, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call zero_coupon_yield(900.0_real64, 1000.0_real64, 0, 1.0_real64, z, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call days_between([2024, 2, 30], [2024, 3, 1], days, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call day_count_factor([2024, 13, 1], [2024, 3, 1], 0, [2024, 1, 1], 0, f, fr, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   call is_leap_year(2024, leap, err)

   ! lp_solve_steps: maximize x + y for x <= 3, y <= 2; the callback counts the tableaus.
   block
      steps = 0
      call lp_solve_steps(0, [1_int64, 1_int64], [1_int64, 1_int64], &
         reshape([1_int64, 0_int64, 0_int64, 1_int64], [2, 2]), reshape([1_int64, 1_int64, 1_int64, 1_int64], [2, 2]), &
         [-1, -1], [3_int64, 2_int64], [1_int64, 1_int64], count_steps, status, err)
      if (err%failed() .or. status /= 0 .or. steps < 2) failures = failures + 1
      ! A callback that stops the solve gives an error.
      call lp_solve_steps(0, [1_int64, 1_int64], [1_int64, 1_int64], &
         reshape([1_int64, 0_int64, 0_int64, 1_int64], [2, 2]), reshape([1_int64, 1_int64, 1_int64, 1_int64], [2, 2]), &
         [-1, -1], [3_int64, 2_int64], [1_int64, 1_int64], stop_now, status, err)
      if (.not. err%failed()) failures = failures + 1
      ! Invalid input: the shapes do not fit.
      call lp_solve_steps(0, [1_int64, 1_int64], [1_int64], &
         reshape([1_int64, 0_int64, 0_int64, 1_int64], [2, 2]), reshape([1_int64, 1_int64, 1_int64, 1_int64], [2, 2]), &
         [-1, -1], [3_int64, 2_int64], [1_int64, 1_int64], count_steps, status, err)
      if (.not. err%failed() .or. err%kind /= RM_LENGTH_MISMATCH) failures = failures + 1
   end block

   if (failures /= 0) then
      print '(a,i0)', 'bonds failures: ', failures
      error stop 1
   end if

contains

   function count_steps(phase, rows, cols, num, den, entering, leaving) result(halt)
      integer, intent(in) :: phase, rows, cols, entering, leaving
      integer(c_int64_t), intent(in) :: num(:,:), den(:,:)
      integer :: halt
      if (size(num, 1) /= rows + 1 .or. size(den, 2) /= cols + 1) failures = failures + 1
      steps = steps + 1
      halt = 0
      if (phase < 0 .and. entering < -1 .and. leaving < -1) halt = 1
   end function count_steps
   function stop_now(phase, rows, cols, num, den, entering, leaving) result(halt)
      integer, intent(in) :: phase, rows, cols, entering, leaving
      integer(c_int64_t), intent(in) :: num(:,:), den(:,:)
      integer :: halt
      halt = 1
      if (phase < -100) halt = rows + cols + size(num) + size(den) + entering + leaving
      halt = max(halt, 1)
   end function stop_now

   function rel(y, o) result(r)
      real(real64), intent(in) :: y, o
      real(real64) :: r
      r = abs(y - o) / max(abs(o), 1.0e-300_real64) / epsilon(1.0_real64)
   end function rel

   !> Reads the numbers of a row; the first n fields only when n is given (a fraction follows).
   subroutine values(text, v, n)
      character(len=*), intent(in) :: text
      real(real64), allocatable, intent(out) :: v(:)
      integer, intent(in), optional :: n
      integer :: i, count
      character(len=len(text)) :: copy
      copy = text
      count = 1
      do i = 1, len_trim(copy)
         if (copy(i:i) == achar(9)) count = count + 1
      end do
      if (present(n)) count = n
      allocate (v(count))
      v = 0
      do i = 1, len(copy)
         if (copy(i:i) == achar(9)) copy(i:i) = ' '
      end do
      read (copy, *) v
   end subroutine values

   !> The last field of an icma row: a number.
   function fraction_value(text) result(r)
      character(len=*), intent(in) :: text
      real(real64) :: r
      integer :: at, slash
      character(len=64) :: last
      at = index(text, achar(9), back=.true.)
      last = text(at + 1:)
      slash = index(last, '/')
      if (slash > 0) then
         r = tonum(last(:slash - 1)) / tonum(last(slash + 1:))
      else
         r = tonum(last)
      end if
   end function fraction_value

   function tonum(text) result(r)
      character(len=*), intent(in) :: text
      real(real64) :: r
      read (text, *) r
   end function tonum

end program bonds
