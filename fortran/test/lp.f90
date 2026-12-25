! Replays tests/data/simplex_cases.tsv through lp_solve and lp_solve_exact, plus one invalid input.
program lp
   use, intrinsic :: iso_fortran_env, only: int64, real64, error_unit
   use ricemath_finite_math
   implicit none
   integer :: failures, unit, ios, count
   character(len=4096) :: line
   integer :: starts(12), stops(12), nf, i
   failures = 0
   count = 0
   open (newunit=unit, file='../tests/data/simplex_cases.tsv', status='old', action='read')
   do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      nf = 0
      starts(1) = 1
      do i = 1, len_trim(line)
         if (line(i:i) == achar(9)) then
            nf = nf + 1
            stops(nf) = i - 1
            starts(nf + 1) = i + 1
         end if
      end do
      nf = nf + 1
      stops(nf) = len_trim(line)
      call one_case(line, starts, stops)
      count = count + 1
   end do
   close (unit)
   call check('case count', count >= 120)
   call bad_input()
   if (failures /= 0) then
      write (error_unit, '(a,i0)') 'lp failures: ', failures
      error stop 1
   end if
   print '(a,i0,a)', 'fortran linear programming: ', count, ' cases ok'

contains

   subroutine check(name, ok)
      character(len=*), intent(in) :: name
      logical, intent(in) :: ok
      if (.not. ok) then
         failures = failures + 1
         write (error_unit, '(2a)') 'FAILED: ', name
      end if
   end subroutine check

   subroutine fraction(token, num, den)
      character(len=*), intent(in) :: token
      integer(int64), intent(out) :: num, den
      integer :: slash
      slash = index(token, '/')
      if (slash == 0) then
         read (token, *) num
         den = 1
      else
         read (token(:slash - 1), *) num
         read (token(slash + 1:), *) den
      end if
   end subroutine fraction

   subroutine tokens(text, num, den)
      character(len=*), intent(in) :: text
      integer(int64), allocatable, intent(out) :: num(:), den(:)
      integer :: i, n, s
      logical :: inside
      n = 0
      inside = .false.
      do i = 1, len(text)
         if (text(i:i) /= ' ' .and. .not. inside) n = n + 1
         inside = text(i:i) /= ' '
      end do
      allocate (num(n), den(n))
      n = 0
      s = 0
      inside = .false.
      do i = 1, len(text) + 1
         if (i <= len(text)) then
            if (text(i:i) /= ' ' .and. .not. inside) s = i
            if (text(i:i) /= ' ') then
               inside = .true.
               cycle
            end if
         end if
         if (inside) then
            n = n + 1
            call fraction(text(s:i - 1), num(n), den(n))
            inside = .false.
         end if
      end do
   end subroutine tokens

   subroutine one_case(row, st, sp)
      character(len=*), intent(in) :: row
      integer, intent(in) :: st(:), sp(:)
      integer(int64), allocatable :: cn(:), cd(:), an(:), ad(:), bn(:), bd(:), wn(:), wd(:)
      integer(int64), allocatable :: amn(:, :), amd(:, :)
      real(real64), allocatable :: cf(:), bf(:), af(:, :)
      integer, allocatable :: rel(:)
      type(rm_lp_exact_result) :: ex
      type(rm_lp_result) :: db
      type(rm_error) :: err
      integer :: sense, m, n, j, p
      logical :: opt, binary
      sense = 0
      if (row(st(2):sp(2)) /= 'max') sense = 1
      opt = row(st(1):sp(1)) == 'opt'
      call tokens(row(st(5):sp(5)), cn, cd)
      call tokens(row(st(6):sp(6)), an, ad)
      call tokens(row(st(8):sp(8)), bn, bd)
      if (opt) then
         call tokens(row(st(9):sp(9)), wn, wd)
      else
         wn = [0_int64]
         wd = [1_int64]
      end if
      n = size(cn)
      m = size(bn)
      allocate (rel(m))
      p = st(7)
      do j = 1, m
         do while (row(p:p) == ' ')
            p = p + 1
         end do
         if (row(p:p + 1) == '<=') then
            rel(j) = -1
         else if (row(p:p) == '=') then
            rel(j) = 0
         else
            rel(j) = 1
         end if
         p = p + 1 + merge(1, 0, row(p:p) /= '=')
      end do
      amn = transpose(reshape(an, [n, m]))
      amd = transpose(reshape(ad, [n, m]))
      call lp_solve_exact(sense, cn, cd, amn, amd, rel, bn, bd, ex, err)
      call check('exact call', .not. err%failed())
      if (opt) then
         call check('exact status', ex%status == 0)
         if (ex%status == 0) call check('exact objective', &
            ex%objective_num * wd(1) == wn(1) * ex%objective_den)
      else if (row(st(1):sp(1)) == 'infeasible') then
         call check('infeasible', ex%status == 1)
      else
         call check('unbounded', ex%status == 2)
      end if
      binary = all(iand(cd, cd - 1) == 0) .and. all(iand(ad, ad - 1) == 0) .and. all(iand(bd, bd - 1) == 0)
      if (.not. binary) return
      cf = real(cn, real64) / real(cd, real64)
      bf = real(bn, real64) / real(bd, real64)
      af = real(amn, real64) / real(amd, real64)
      call lp_solve(sense, cf, af, rel, bf, db, err)
      call check('double call', .not. err%failed())
      call check('double status', db%status == ex%status)
      if (opt .and. db%status == 0) call check('double objective', &
         abs(db%objective - real(wn(1), real64) / real(wd(1), real64)) <= &
         1.0e-9_real64 + 1.0e-9_real64 * abs(real(wn(1), real64) / real(wd(1), real64)))
   end subroutine one_case

   subroutine bad_input()
      type(rm_lp_result) :: res
      type(rm_error) :: err
      call lp_solve(0, [1.0_real64, 2.0_real64], reshape([1.0_real64], [1, 1]), [-1], [1.0_real64], res, err)
      call check('wrong shape', err%kind == RM_LENGTH_MISMATCH)
   end subroutine bad_input

end program lp
