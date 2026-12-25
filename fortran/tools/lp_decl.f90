   !> Result of a double linear programming solve. The arrays are empty unless status is 0.
   !> status: 0 optimal, 1 infeasible, 2 unbounded.
   type, public :: rm_lp_result
      integer :: status = 0
      real(c_double) :: objective = 0
      real(c_double), allocatable :: x(:), slack(:), dual(:), reduced_cost(:)
   end type rm_lp_result

   !> Result of an exact solve: every value is a numerator and a denominator (64 bits).
   type, public :: rm_lp_exact_result
      integer :: status = 0
      integer(c_int64_t) :: objective_num = 0, objective_den = 1
      integer(c_int64_t), allocatable :: x_num(:), x_den(:), slack_num(:), slack_den(:)
      integer(c_int64_t), allocatable :: dual_num(:), dual_den(:), rc_num(:), rc_den(:)
   end type rm_lp_exact_result

   type, bind(c) :: rm_lp_exact_out
      type(c_ptr) :: x_num, x_den, objective_num, objective_den, slack_num, slack_den
      type(c_ptr) :: dual_num, dual_den, reduced_cost_num, reduced_cost_den
   end type rm_lp_exact_out

   public :: lp_solve, lp_solve_exact
   interface lp_solve
      module procedure lp_solve_f64
   end interface lp_solve
   interface
      function c_lp_solve(sense, n, m, c, a, rel, b, status, x, obj, slack, dual, rc, detail) &
         bind(c, name="rm_finite_lp_solve") result(code)
         import
         integer(c_int32_t), value :: sense
         integer(c_size_t), value :: n, m
         real(c_double), intent(in) :: c(*), a(*), b(*)
         integer(c_int32_t), intent(in) :: rel(*)
         integer(c_int32_t), intent(out) :: status
         real(c_double), intent(inout) :: x(*), slack(*), dual(*), rc(*)
         real(c_double), intent(out) :: obj
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_lp_solve
      function c_lp_solve_exact(sense, n, m, cn, cd, an, ad, rel, bn, bd, status, out, detail) &
         bind(c, name="rm_finite_lp_solve_exact") result(code)
         import
         integer(c_int32_t), value :: sense
         integer(c_size_t), value :: n, m
         integer(c_int64_t), intent(in) :: cn(*), cd(*), an(*), ad(*), bn(*), bd(*)
         integer(c_int32_t), intent(in) :: rel(*)
         integer(c_int32_t), intent(out) :: status
         type(rm_lp_exact_out), intent(in) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_lp_solve_exact
   end interface


