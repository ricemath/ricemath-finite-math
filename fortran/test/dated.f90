! Replays the xnpv and xirr rows of tests/fixtures/dated.tsv with the tolerance of
! tests/dated.rs (64 eps), and tests invalid input and the error of a missing root.
program dated
   use, intrinsic :: iso_fortran_env, only: real64, int64, error_unit
   use, intrinsic :: iso_c_binding, only: c_int64_t
   use ricemath_finite_math
   implicit none
   character(len=65536) :: line
   real(real64), allocatable :: v(:)
   real(real64) :: res, worst_x, worst_i, allowed, x, o(3), out(8), eps
   integer(c_int64_t), allocatable :: d(:)
   type(rm_error) :: err
   integer :: unit, stat, k, nx, ni, found, failures

   eps = epsilon(1.0_real64)
   worst_x = 0
   worst_i = 0
   nx = 0
   ni = 0
   failures = 0
   open (newunit=unit, file='../tests/fixtures/dated.tsv', status='old', action='read')
   do
      read (unit, '(a)', iostat=stat) line
      if (stat /= 0) exit
      if (line(1:5) == 'xnpv' // achar(9)) then
         call values(line(6:), v)
         k = nint(v(2))
         d = int(v(3 + k:2 + 2 * k), c_int64_t)
         call xnpv(v(1), v(3:2 + k), d, res, err)
         if (err%failed()) failures = failures + 1
         worst_x = max(worst_x, abs(res - v(3 + 2 * k)) / (v(4 + 2 * k) * eps))
         nx = nx + 1
      else if (line(1:5) == 'xirr' // achar(9)) then
         call values(line(6:), v)
         k = nint(v(1))
         d = int(v(2 + k:1 + 2 * k), c_int64_t)
         o = v(2 + 2 * k:4 + 2 * k)
         call xirr(v(2:1 + k), d, 0.1_real64, res, err)
         if (err%failed()) failures = failures + 1
         x = 1 + o(1)
         allowed = max(eps * o(2) / abs(o(3)) * x, eps * x)
         worst_i = max(worst_i, abs(res - o(1)) / allowed)
         ni = ni + 1
      end if
   end do
   close (unit)
   print '(a,i0,a,i0,a)', 'dated: ', nx, ' xnpv rows, ', ni, ' xirr rows'
   if (nx < 21 .or. ni < 18 .or. worst_x > 64 .or. worst_i > 64) failures = failures + 1

   ! One invalid input: the days are not as many as the amounts.
   call xnpv(0.05_real64, [1.0_real64, 2.0_real64], [0_c_int64_t], res, err)
   if (.not. err%failed() .or. err%kind /= RM_LENGTH_MISMATCH) failures = failures + 1
   ! A day before the first day.
   call xnpv(0.05_real64, [1.0_real64, 2.0_real64], [10_c_int64_t, 5_c_int64_t], res, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   ! All flows positive: no rate can exist.
   call xirr([1.0_real64, 2.0_real64], [0_c_int64_t, 30_c_int64_t], 0.1_real64, res, err)
   if (.not. err%failed() .or. err%kind /= RM_INVALID_INPUT) failures = failures + 1
   ! Roots of a flow with one root; a short out buffer.
   call xirr_all([-100.0_real64, 110.0_real64], [0_c_int64_t, 365_c_int64_t], -0.5_real64, &
                 2.0_real64, out, found, err)
   if (err%failed() .or. found /= 1 .or. abs(out(1) - 0.1_real64) > 1.0e-9_real64) then
      failures = failures + 1
   end if
   call xirr_all([-100.0_real64, 110.0_real64], [0_c_int64_t, 365_c_int64_t], -0.5_real64, &
                 2.0_real64, out(1:0), found, err)
   if (.not. err%failed() .or. err%kind /= RM_LENGTH_MISMATCH) failures = failures + 1

   if (failures /= 0) then
      write (error_unit, '(a,i0)') 'dated failures: ', failures
      error stop 1
   end if

contains

   subroutine values(text, v)
      character(len=*), intent(in) :: text
      real(real64), allocatable, intent(out) :: v(:)
      integer :: i, n
      n = 1
      do i = 1, len_trim(text)
         if (text(i:i) == achar(9)) n = n + 1
      end do
      allocate (v(n))
      read (text, *) v
   end subroutine values

end program dated
