
   !> Solves a linear program in doubles. sense: 0 maximize, 1 minimize. relations: -1 <=, 0 =, 1 >=.
   !> a is m by n. The result arrays are allocated only when the status is 0 (optimal).
   subroutine lp_solve_f64(sense, c, a, relations, b, res, err)
      integer, intent(in) :: sense
      real(c_double), intent(in) :: c(:), a(:,:), b(:)
      integer, intent(in) :: relations(:)
      type(rm_lp_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, status
      integer(c_int32_t), allocatable :: rel(:)
      real(c_double) :: obj
      real(c_double), allocatable :: x(:), slack(:), dual(:), rc(:)
      integer :: n, m
      n = size(c)
      m = size(b)
      if (size(a,1) /= m .or. size(a,2) /= n) then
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
      rel = int(relations, c_int32_t)
      allocate(x(n), slack(m), dual(m), rc(n))
      x = 0; slack = 0; dual = 0; rc = 0
      code = c_lp_solve(int(sense, c_int32_t), int(n, c_size_t), int(m, c_size_t), c, by_rows(a), rel, b, &
         status, x, obj, slack, dual, rc, detail)
      call read_error(code, detail, err)
      if (code /= 0) return
      res%status = int(status)
      if (status == 0) then
         res%objective = obj
         call move_alloc(x, res%x)
         call move_alloc(slack, res%slack)
         call move_alloc(dual, res%dual)
         call move_alloc(rc, res%reduced_cost)
      end if
   end subroutine lp_solve_f64

   !> Solves a linear program in exact fractions (64-bit numerator and denominator arrays).
   subroutine lp_solve_exact(sense, c_num, c_den, a_num, a_den, relations, b_num, b_den, res, err)
      integer, intent(in) :: sense
      integer(c_int64_t), intent(in) :: c_num(:), c_den(:), a_num(:,:), a_den(:,:), b_num(:), b_den(:)
      integer, intent(in) :: relations(:)
      type(rm_lp_exact_result), intent(out), target :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      type(rm_lp_exact_out) :: out
      integer(c_int32_t) :: code, status
      integer(c_int32_t), allocatable :: rel(:)
      integer(c_int64_t), allocatable :: an(:), ad(:)
      integer(c_int64_t), allocatable, target :: xn(:), xd(:), sn(:), sd(:), dn(:), dd(:), rn(:), rd(:)
      integer(c_int64_t), target :: on, od
      integer :: n, m, i, j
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
      allocate(xn(n), xd(n), rn(n), rd(n), sn(m), sd(m), dn(m), dd(m))
      xn = 0; xd = 1; rn = 0; rd = 1; sn = 0; sd = 1; dn = 0; dd = 1; on = 0; od = 1
      out%x_num = c_loc(xn); out%x_den = c_loc(xd)
      out%objective_num = c_loc(on); out%objective_den = c_loc(od)
      out%slack_num = c_loc(sn); out%slack_den = c_loc(sd)
      out%dual_num = c_loc(dn); out%dual_den = c_loc(dd)
      out%reduced_cost_num = c_loc(rn); out%reduced_cost_den = c_loc(rd)
      code = c_lp_solve_exact(int(sense, c_int32_t), int(n, c_size_t), int(m, c_size_t), c_num, c_den, &
         an, ad, rel, b_num, b_den, status, out, detail)
      call read_error(code, detail, err)
      if (code /= 0) return
      res%status = int(status)
      if (status == 0) then
         res%objective_num = on
         res%objective_den = od
         call move_alloc(xn, res%x_num); call move_alloc(xd, res%x_den)
         call move_alloc(sn, res%slack_num); call move_alloc(sd, res%slack_den)
         call move_alloc(dn, res%dual_num); call move_alloc(dd, res%dual_den)
         call move_alloc(rn, res%rc_num); call move_alloc(rd, res%rc_den)
      end if
   end subroutine lp_solve_exact
