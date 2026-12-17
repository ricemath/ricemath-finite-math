! Replays every reference case of tests/fixtures through the module.
program replay
   use, intrinsic :: iso_fortran_env, only: real32, real64, error_unit
   use ricemath_finite_math
   implicit none
   integer :: failures

   failures = 0
   call run_file('../tests/fixtures/finite.tsv', .false.)
   call run_file('../tests/fixtures/finite_f32.tsv', .true.)
   if (failures /= 0) then
      write (error_unit, '(a,i0)') 'replay failures: ', failures
      error stop 1
   end if

contains

   !> Give the next tab-separated field.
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

   subroutine numbers(text, v)
      character(len=*), intent(in) :: text
      real(real64), allocatable, intent(out) :: v(:)
      integer :: i, n
      if (text == '-') then
         allocate (v(0))
         return
      end if
      n = 1
      do i = 1, len(text)
         if (text(i:i) == ',') n = n + 1
      end do
      allocate (v(n))
      read (text, *) v
   end subroutine numbers

   !> The matrix of a row, which holds it in row order. A row with too few values gives a
   !> matrix of one row, so that the shape is wrong as the row intends.
   function table(v, first, rows, cols) result(a)
      real(real64), intent(in) :: v(:)
      integer, intent(in) :: first, rows, cols
      real(real64), allocatable :: a(:, :)
      if (first + rows * cols - 1 > size(v)) then
         a = reshape(v(first:), [1, size(v) - first + 1])
      else
         a = transpose(reshape(v(first:first + rows * cols - 1), [cols, rows]))
      end if
   end function table

   subroutine run_file(path, single)
      character(len=*), intent(in) :: path
      logical, intent(in) :: single
      character(len=65536) :: line
      character(len=:), allocatable :: name, id, when_text, args, o, scales, k_text, skip, x_text
      real(real64), allocatable :: v(:), want(:), scale(:), x(:), y(:)
      real(real64) :: k, unit_size, bound
      type(rm_error) :: err
      integer :: unit, stat, column, timing, i, rows
      logical :: known, ok

      unit_size = epsilon(1.0_real64)
      if (single) unit_size = real(epsilon(1.0_real32), real64)
      rows = 0
      open (newunit=unit, file=path, status='old', action='read')
      do
         read (unit, '(a)', iostat=stat) line
         if (stat /= 0) exit
         if (line(1:1) == '#' .or. line(1:9) == 'function' // achar(9)) cycle
         column = 1
         call field(line, column, name)
         call field(line, column, id)
         call field(line, column, when_text)
         call field(line, column, args)
         call field(line, column, o)
         call field(line, column, scales)
         call field(line, column, k_text)
         call field(line, column, skip)
         call field(line, column, x_text)
         call numbers(args, v)
         timing = merge(RM_BEGIN, RM_END, when_text == 'begin')
         rows = rows + 1
         known = .true.
         err = rm_error()
         if (allocated(y)) deallocate (y)
         include 'cases.inc'
         if (.not. known) then
            ok = .false.
         else if (index(o, 'err:') == 1) then
            ok = err%failed()
            if (ok) ok = tag(err) == o(5:)
         else
            ok = .not. err%failed() .and. allocated(y)
            if (ok) then
               call numbers(o, want)
               call numbers(scales, scale)
               call numbers(x_text, x)
               read (k_text, *) k
               ok = size(y) == size(want)
            end if
            if (ok) then
               do i = 1, size(y)
                  bound = k * unit_size * scale(min(i, size(scale)))
                  ok = ok .and. abs(y(i) - want(i)) <= bound
                  if (size(x) >= i) then
                     ok = ok .and. abs(y(i) - x(i)) <= bound + abs(x(i) - want(i))
                  end if
               end do
            end if
         end if
         if (.not. ok) then
            failures = failures + 1
            if (failures <= 20) write (error_unit, '(*(a,1x))') path, name, 'case', id, &
               o(:min(len(o), 60)), trim(err%kind_name), trim(err%field)
         end if
      end do
      close (unit)
      print '(a,a,i0,a)', path, ': ', rows, ' cases replayed'
      if (rows == 0) failures = failures + 1
   end subroutine run_file

   !> The error of a call, in the words of the reference files.
   function tag(err) result(text)
      type(rm_error), intent(in) :: err
      character(len=:), allocatable :: text
      select case (err%kind)
      case (RM_INVALID_INPUT)
         text = 'InvalidInput:' // trim(err%field)
      case (RM_LENGTH_MISMATCH)
         text = 'LengthMismatch:' // trim(err%field)
      case (RM_SINGULAR)
         text = 'Singular'
      case (RM_NO_VALUE)
         text = 'NoValue'
      case (RM_NO_SOLUTION)
         text = 'NoSolution'
      case default
         text = trim(err%kind_name)
      end select
   end function tag

end program replay
