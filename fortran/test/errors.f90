! Rejected input gives an error value and the program goes on. Also edge cases of the module.
program errors
   use, intrinsic :: iso_fortran_env, only: real32, real64
   use ricemath_finite_math
   implicit none
   real(real64) :: res, a(2, 2), none(0, 0)
   real(real64), allocatable :: out(:, :), flat(:)
   real(real32) :: res32
   type(rm_period), allocatable :: plan(:)
   type(rm_error) :: err
   integer :: failures

   failures = 0
   a = reshape([1.0_real64, 3.0_real64, 2.0_real64, 4.0_real64], [2, 2])

   call pmt(-2.0_real64, 60.0_real64, 10000.0_real64, 0.0_real64, res, err)
   call check('bad rate', err%kind == RM_INVALID_INPUT .and. err%field == 'rate')
   call pmt(-2.0_real32, 60.0_real32, 10000.0_real32, 0.0_real32, res32, err)
   call check('bad rate, 32 bits', err%kind == RM_INVALID_INPUT .and. err%failed())
   call pmt(0.0_real64, 1.0_real64, 100.0_real64, 0.0_real64, res, err, 7)
   call check('bad when', err%kind == RM_INVALID_INPUT .and. err%field == 'when')
   call total_interest(0.1_real64, -1, 100.0_real64, res, err)
   call check('negative count', err%kind == RM_INVALID_INPUT .and. err%field == 'nper')
   call schedule(0.1_real64, -1, 100.0_real64, plan, err)
   call check('negative schedule', err%failed() .and. .not. allocated(plan))
   call schedule(-2.0_real64, 3, 100.0_real64, plan, err)
   call check('bad schedule', err%failed() .and. .not. allocated(plan))
   call inverse(none, out, err)
   call check('empty matrix', err%failed() .and. .not. allocated(out))
   call irr([real(real64) ::], res, err)
   call check('empty values', err%failed())
   call solve(a, [1.0_real64], flat, err)
   call check('wrong length', err%kind == RM_LENGTH_MISMATCH .and. err%field == 'b')
   call check('wrong length code', err%code == RM_LENGTH_MISMATCH + 256 * 3)
   call check('kind of code', error_kind(err%code) == RM_LENGTH_MISMATCH)

   call multiply(a, a, out, err)
   call check('success clears', .not. err%failed() .and. err%code == 0 .and. err%field == '')
   call check('matrix order', all(out == reshape([7.0_real64, 15.0_real64, 10.0_real64, &
      22.0_real64], [2, 2])))
   call check('version', len(library_version()) > 0)
   call check('status name', len(status_name(RM_SINGULAR)) > 0)

   if (failures /= 0) error stop 1
   print '(a)', 'errors: all checks passed'

contains

   subroutine check(label, ok)
      character(len=*), intent(in) :: label
      logical, intent(in) :: ok
      if (ok) return
      failures = failures + 1
      print '(2a)', 'FAILED: ', label
   end subroutine check

end program errors
