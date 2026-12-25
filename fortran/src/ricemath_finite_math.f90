! Made by fortran/tools/gen.py. Do not edit.
! Finite mathematics for Fortran: a binding of the C library of ricemath-finite-math.
module ricemath_finite_math
   use, intrinsic :: iso_c_binding
   implicit none
   private

   integer, parameter, public :: RM_END = 0, RM_BEGIN = 1
   integer, parameter, public :: RM_OK = 0, RM_INVALID_INPUT = 1, RM_LENGTH_MISMATCH = 2
   integer, parameter, public :: RM_SINGULAR = 3, RM_NO_VALUE = 4, RM_NO_SOLUTION = 5
   integer, parameter, public :: RM_NULL_POINTER = 6, RM_PANIC = 7, RM_UNKNOWN_ERROR = 8
   integer, parameter, public :: RM_INVALID_STD_DEV = 16
   integer, parameter, public :: RM_NOTE_NONE = 0, RM_NOTE_NEAR_LIMIT = 1, RM_NOTE_UNAVAILABLE = 2

   !> The outcome of one call. The code is 0 on success.
   type, public :: rm_error
      integer :: code = 0
      integer :: kind = 0
      character(len=32) :: kind_name = 'ok'
      character(len=32) :: field = ''
      character(len=128) :: reason = ''
   contains
      procedure :: failed
   end type rm_error

   !> A measured input: a value with its standard deviation (zero is exact).
   type, bind(c), public :: rm_measured
      real(c_double) :: value = 0, std_dev = 0
   end type rm_measured

   type, bind(c), public :: rm_measured_f32
      real(c_float) :: value = 0, std_dev = 0
   end type rm_measured_f32

   !> The note of one output: kind, the input it names (position 0 when none) and its text.
   type, public :: rm_note
      integer :: kind = 0
      integer :: position = 0
      character(len=32) :: input = ''
      character(len=32) :: kind_name = ''
   end type rm_note

   !> A measured result: value, standard deviation, gradient in input order and the note.
   !> available is false when the output has no usable value.
   type, public :: rm_measured_result
      real(c_double) :: value = 0, std_dev = 0
      real(c_double), allocatable :: grad(:)
      type(rm_note) :: note
      logical :: available = .false.
   end type rm_measured_result

   type, public :: rm_measured_result_f32
      real(c_float) :: value = 0, std_dev = 0
      real(c_float), allocatable :: grad(:)
      type(rm_note) :: note
      logical :: available = .false.
   end type rm_measured_result_f32

   type, bind(c), public :: rm_period
      integer(c_int32_t) :: number
      real(c_double) :: payment, interest, principal, balance
   end type rm_period

   type, bind(c), public :: rm_period_f32
      integer(c_int32_t) :: number
      real(c_float) :: payment, interest, principal, balance
   end type rm_period_f32

   type, bind(c) :: rm_detail
      integer(c_int32_t) :: code, set
      integer(c_int64_t) :: expected, found, index
      real(c_double) :: expected_value, found_value
      character(kind=c_char) :: field(32), reason(128)
   end type rm_detail

   public :: library_version, error_kind, error_kind_name, status_name, note_text
   public :: fv
   public :: pv
   public :: pmt
   public :: nper
   public :: rate
   public :: ipmt
   public :: ppmt
   public :: simple_interest
   public :: compound_amount
   public :: continuous_amount
   public :: effective_rate
   public :: nominal_rate
   public :: time_to_multiple
   public :: annuity_pv
   public :: annuity_fv
   public :: growing_annuity_pv
   public :: perpetuity
   public :: growing_perpetuity
   public :: sinking_fund_payment
   public :: straight_line
   public :: declining_balance
   public :: double_declining_balance
   public :: sum_of_years_digits
   public :: balance_after
   public :: total_interest
   public :: total_paid
   public :: npv
   public :: irr
   public :: mirr
   public :: add
   public :: multiply
   public :: power
   public :: determinant
   public :: solve
   public :: inverse
   public :: is_row_stochastic
   public :: distribution_after
   public :: stationary_distribution
   public :: fundamental_matrix
   public :: expected_steps
   public :: absorption_probabilities
   public :: schedule
   public :: npv_dated
   public :: irr_dated
   public :: xnpv
   public :: xnpv_with
   public :: xirr
   public :: xirr_all
   public :: xnpv_u
   public :: xirr_u

   interface fv
      module procedure fv_f64, fv_f32
      module procedure fv_m64
      module procedure fv_m32
   end interface fv
   interface pv
      module procedure pv_f64, pv_f32
      module procedure pv_m64
      module procedure pv_m32
   end interface pv
   interface pmt
      module procedure pmt_f64, pmt_f32
      module procedure pmt_m64
      module procedure pmt_m32
   end interface pmt
   interface nper
      module procedure nper_f64, nper_f32
      module procedure nper_m64
      module procedure nper_m32
   end interface nper
   interface rate
      module procedure rate_f64, rate_f32
      module procedure rate_m64
      module procedure rate_m32
   end interface rate
   interface ipmt
      module procedure ipmt_f64, ipmt_f32
      module procedure ipmt_m64
      module procedure ipmt_m32
   end interface ipmt
   interface ppmt
      module procedure ppmt_f64, ppmt_f32
      module procedure ppmt_m64
      module procedure ppmt_m32
   end interface ppmt
   interface simple_interest
      module procedure simple_interest_f64, simple_interest_f32
      module procedure simple_interest_m64
      module procedure simple_interest_m32
   end interface simple_interest
   interface compound_amount
      module procedure compound_amount_f64, compound_amount_f32
      module procedure compound_amount_m64
      module procedure compound_amount_m32
   end interface compound_amount
   interface continuous_amount
      module procedure continuous_amount_f64, continuous_amount_f32
      module procedure continuous_amount_m64
      module procedure continuous_amount_m32
   end interface continuous_amount
   interface effective_rate
      module procedure effective_rate_f64, effective_rate_f32
      module procedure effective_rate_m64
      module procedure effective_rate_m32
   end interface effective_rate
   interface nominal_rate
      module procedure nominal_rate_f64, nominal_rate_f32
      module procedure nominal_rate_m64
      module procedure nominal_rate_m32
   end interface nominal_rate
   interface time_to_multiple
      module procedure time_to_multiple_f64, time_to_multiple_f32
      module procedure time_to_multiple_m64
      module procedure time_to_multiple_m32
   end interface time_to_multiple
   interface annuity_pv
      module procedure annuity_pv_f64, annuity_pv_f32
      module procedure annuity_pv_m64
      module procedure annuity_pv_m32
   end interface annuity_pv
   interface annuity_fv
      module procedure annuity_fv_f64, annuity_fv_f32
      module procedure annuity_fv_m64
      module procedure annuity_fv_m32
   end interface annuity_fv
   interface growing_annuity_pv
      module procedure growing_annuity_pv_f64, growing_annuity_pv_f32
      module procedure growing_annuity_pv_m64
      module procedure growing_annuity_pv_m32
   end interface growing_annuity_pv
   interface perpetuity
      module procedure perpetuity_f64, perpetuity_f32
      module procedure perpetuity_m64
      module procedure perpetuity_m32
   end interface perpetuity
   interface growing_perpetuity
      module procedure growing_perpetuity_f64, growing_perpetuity_f32
      module procedure growing_perpetuity_m64
      module procedure growing_perpetuity_m32
   end interface growing_perpetuity
   interface sinking_fund_payment
      module procedure sinking_fund_payment_f64, sinking_fund_payment_f32
      module procedure sinking_fund_payment_m64
      module procedure sinking_fund_payment_m32
   end interface sinking_fund_payment
   interface straight_line
      module procedure straight_line_f64, straight_line_f32
      module procedure straight_line_m64
      module procedure straight_line_m32
   end interface straight_line
   interface declining_balance
      module procedure declining_balance_f64, declining_balance_f32
      module procedure declining_balance_m64
      module procedure declining_balance_m32
   end interface declining_balance
   interface double_declining_balance
      module procedure double_declining_balance_f64, double_declining_balance_f32
      module procedure double_declining_balance_m64
      module procedure double_declining_balance_m32
   end interface double_declining_balance
   interface sum_of_years_digits
      module procedure sum_of_years_digits_f64, sum_of_years_digits_f32
      module procedure sum_of_years_digits_m64
      module procedure sum_of_years_digits_m32
   end interface sum_of_years_digits
   interface balance_after
      module procedure balance_after_f64, balance_after_f32
      module procedure balance_after_m64
      module procedure balance_after_m32
   end interface balance_after
   interface total_interest
      module procedure total_interest_f64, total_interest_f32
      module procedure total_interest_m64
      module procedure total_interest_m32
   end interface total_interest
   interface total_paid
      module procedure total_paid_f64, total_paid_f32
      module procedure total_paid_m64
      module procedure total_paid_m32
   end interface total_paid
   interface npv
      module procedure npv_f64, npv_f32
   end interface npv
   interface irr
      module procedure irr_f64, irr_f32
   end interface irr
   interface mirr
      module procedure mirr_f64, mirr_f32
   end interface mirr
   interface add
      module procedure add_f64, add_f32
   end interface add
   interface multiply
      module procedure multiply_f64, multiply_f32
   end interface multiply
   interface power
      module procedure power_f64, power_f32
   end interface power
   interface determinant
      module procedure determinant_f64, determinant_f32
   end interface determinant
   interface solve
      module procedure solve_f64, solve_f32
   end interface solve
   interface inverse
      module procedure inverse_f64, inverse_f32
   end interface inverse
   interface is_row_stochastic
      module procedure is_row_stochastic_f64, is_row_stochastic_f32
   end interface is_row_stochastic
   interface distribution_after
      module procedure distribution_after_f64, distribution_after_f32
   end interface distribution_after
   interface stationary_distribution
      module procedure stationary_distribution_f64, stationary_distribution_f32
   end interface stationary_distribution
   interface fundamental_matrix
      module procedure fundamental_matrix_f64, fundamental_matrix_f32
   end interface fundamental_matrix
   interface expected_steps
      module procedure expected_steps_f64, expected_steps_f32
   end interface expected_steps
   interface absorption_probabilities
      module procedure absorption_probabilities_f64, absorption_probabilities_f32
   end interface absorption_probabilities
   interface schedule
      module procedure schedule_f64, schedule_f32
   end interface schedule
   interface npv_dated
      module procedure npv_dated_f64, npv_dated_f32
   end interface npv_dated
   interface irr_dated
      module procedure irr_dated_f64, irr_dated_f32
   end interface irr_dated
   interface xnpv
      module procedure xnpv_f64, xnpv_f32
   end interface xnpv
   interface xnpv_with
      module procedure xnpv_with_f64, xnpv_with_f32
   end interface xnpv_with
   interface xirr
      module procedure xirr_f64, xirr_f32
   end interface xirr
   interface xirr_all
      module procedure xirr_all_f64, xirr_all_f32
   end interface xirr_all
   interface xnpv_u
      module procedure xnpv_u_f64, xnpv_u_f32
   end interface xnpv_u
   interface xirr_u
      module procedure xirr_u_f64, xirr_u_f32
   end interface xirr_u

   interface
      function c_fv(rate, nper, pmt, pv, when, out, detail) bind(c, &
          name="rm_finite_fv") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: nper
         real(c_double), value :: pmt
         real(c_double), value :: pv
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_fv
      function c_fv_propagate(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_fv_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_fv_propagate
      function c_fv_f32(rate, nper, pmt, pv, when, out, detail) bind(c, &
          name="rm_finite_fv_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: nper
         real(c_float), value :: pmt
         real(c_float), value :: pv
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_fv_f32
      function c_fv_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_fv_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_fv_propagate_f32
      function c_pv(rate, nper, pmt, fv, when, out, detail) bind(c, &
          name="rm_finite_pv") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: nper
         real(c_double), value :: pmt
         real(c_double), value :: fv
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pv
      function c_pv_propagate(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_pv_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pv_propagate
      function c_pv_f32(rate, nper, pmt, fv, when, out, detail) bind(c, &
          name="rm_finite_pv_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: nper
         real(c_float), value :: pmt
         real(c_float), value :: fv
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pv_f32
      function c_pv_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_pv_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pv_propagate_f32
      function c_pmt(rate, nper, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_pmt") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: nper
         real(c_double), value :: pv
         real(c_double), value :: fv
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pmt
      function c_pmt_propagate(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_pmt_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pmt_propagate
      function c_pmt_f32(rate, nper, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_pmt_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: nper
         real(c_float), value :: pv
         real(c_float), value :: fv
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pmt_f32
      function c_pmt_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_pmt_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_pmt_propagate_f32
      function c_nper(rate, pmt, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_nper") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: pmt
         real(c_double), value :: pv
         real(c_double), value :: fv
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nper
      function c_nper_propagate(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_nper_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nper_propagate
      function c_nper_f32(rate, pmt, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_nper_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: pmt
         real(c_float), value :: pv
         real(c_float), value :: fv
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nper_f32
      function c_nper_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_nper_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nper_propagate_f32
      function c_rate(nper, pmt, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_rate") result(code)
         import
         real(c_double), value :: nper
         real(c_double), value :: pmt
         real(c_double), value :: pv
         real(c_double), value :: fv
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_rate
      function c_rate_propagate(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_rate_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_rate_propagate
      function c_rate_f32(nper, pmt, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_rate_f32") result(code)
         import
         real(c_float), value :: nper
         real(c_float), value :: pmt
         real(c_float), value :: pv
         real(c_float), value :: fv
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_rate_f32
      function c_rate_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, out_note, &
          out_grad, detail) bind(c, name="rm_finite_rate_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_rate_propagate_f32
      function c_ipmt(rate, per, nper, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_ipmt") result(code)
         import
         real(c_double), value :: rate
         integer(c_int32_t), value :: per
         real(c_double), value :: nper
         real(c_double), value :: pv
         real(c_double), value :: fv
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ipmt
      function c_ipmt_propagate(value, std_dev, corr, per, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_ipmt_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: per
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ipmt_propagate
      function c_ipmt_f32(rate, per, nper, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_ipmt_f32") result(code)
         import
         real(c_float), value :: rate
         integer(c_int32_t), value :: per
         real(c_float), value :: nper
         real(c_float), value :: pv
         real(c_float), value :: fv
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ipmt_f32
      function c_ipmt_propagate_f32(value, std_dev, corr, per, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_ipmt_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: per
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ipmt_propagate_f32
      function c_ppmt(rate, per, nper, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_ppmt") result(code)
         import
         real(c_double), value :: rate
         integer(c_int32_t), value :: per
         real(c_double), value :: nper
         real(c_double), value :: pv
         real(c_double), value :: fv
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ppmt
      function c_ppmt_propagate(value, std_dev, corr, per, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_ppmt_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: per
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ppmt_propagate
      function c_ppmt_f32(rate, per, nper, pv, fv, when, out, detail) bind(c, &
          name="rm_finite_ppmt_f32") result(code)
         import
         real(c_float), value :: rate
         integer(c_int32_t), value :: per
         real(c_float), value :: nper
         real(c_float), value :: pv
         real(c_float), value :: fv
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ppmt_f32
      function c_ppmt_propagate_f32(value, std_dev, corr, per, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_ppmt_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: per
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_ppmt_propagate_f32
      function c_simple_interest(principal, rate, time, out, detail) bind(c, &
          name="rm_finite_simple_interest") result(code)
         import
         real(c_double), value :: principal
         real(c_double), value :: rate
         real(c_double), value :: time
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_simple_interest
      function c_simple_interest_propagate(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_simple_interest_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_simple_interest_propagate
      function c_simple_interest_f32(principal, rate, time, out, detail) bind(c, &
          name="rm_finite_simple_interest_f32") result(code)
         import
         real(c_float), value :: principal
         real(c_float), value :: rate
         real(c_float), value :: time
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_simple_interest_f32
      function c_simple_interest_propagate_f32(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_simple_interest_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_simple_interest_propagate_f32
      function c_compound_amount(principal, annual_rate, periods_per_year, years, out, &
          detail) bind(c, name="rm_finite_compound_amount") result(code)
         import
         real(c_double), value :: principal
         real(c_double), value :: annual_rate
         integer(c_int32_t), value :: periods_per_year
         real(c_double), value :: years
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_compound_amount
      function c_compound_amount_propagate(value, std_dev, corr, periods_per_year, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_compound_amount_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: periods_per_year
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_compound_amount_propagate
      function c_compound_amount_f32(principal, annual_rate, periods_per_year, years, out, &
          detail) bind(c, name="rm_finite_compound_amount_f32") result(code)
         import
         real(c_float), value :: principal
         real(c_float), value :: annual_rate
         integer(c_int32_t), value :: periods_per_year
         real(c_float), value :: years
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_compound_amount_f32
      function c_compound_amount_propagate_f32(value, std_dev, corr, periods_per_year, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_compound_amount_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: periods_per_year
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_compound_amount_propagate_f32
      function c_continuous_amount(principal, annual_rate, years, out, detail) bind(c, &
          name="rm_finite_continuous_amount") result(code)
         import
         real(c_double), value :: principal
         real(c_double), value :: annual_rate
         real(c_double), value :: years
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_continuous_amount
      function c_continuous_amount_propagate(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_continuous_amount_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_continuous_amount_propagate
      function c_continuous_amount_f32(principal, annual_rate, years, out, detail) bind(c, &
          name="rm_finite_continuous_amount_f32") result(code)
         import
         real(c_float), value :: principal
         real(c_float), value :: annual_rate
         real(c_float), value :: years
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_continuous_amount_f32
      function c_continuous_amount_propagate_f32(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_continuous_amount_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_continuous_amount_propagate_f32
      function c_effective_rate(nominal_rate, periods_per_year, out, detail) bind(c, &
          name="rm_finite_effective_rate") result(code)
         import
         real(c_double), value :: nominal_rate
         integer(c_int32_t), value :: periods_per_year
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_effective_rate
      function c_effective_rate_propagate(value, std_dev, corr, periods_per_year, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_effective_rate_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: periods_per_year
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_effective_rate_propagate
      function c_effective_rate_f32(nominal_rate, periods_per_year, out, detail) bind(c, &
          name="rm_finite_effective_rate_f32") result(code)
         import
         real(c_float), value :: nominal_rate
         integer(c_int32_t), value :: periods_per_year
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_effective_rate_f32
      function c_effective_rate_propagate_f32(value, std_dev, corr, periods_per_year, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_effective_rate_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: periods_per_year
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_effective_rate_propagate_f32
      function c_nominal_rate(effective_rate, periods_per_year, out, detail) bind(c, &
          name="rm_finite_nominal_rate") result(code)
         import
         real(c_double), value :: effective_rate
         integer(c_int32_t), value :: periods_per_year
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nominal_rate
      function c_nominal_rate_propagate(value, std_dev, corr, periods_per_year, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_nominal_rate_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: periods_per_year
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nominal_rate_propagate
      function c_nominal_rate_f32(effective_rate, periods_per_year, out, detail) bind(c, &
          name="rm_finite_nominal_rate_f32") result(code)
         import
         real(c_float), value :: effective_rate
         integer(c_int32_t), value :: periods_per_year
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nominal_rate_f32
      function c_nominal_rate_propagate_f32(value, std_dev, corr, periods_per_year, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_nominal_rate_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: periods_per_year
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_nominal_rate_propagate_f32
      function c_time_to_multiple(rate, multiple, out, detail) bind(c, &
          name="rm_finite_time_to_multiple") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: multiple
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_time_to_multiple
      function c_time_to_multiple_propagate(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_time_to_multiple_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_time_to_multiple_propagate
      function c_time_to_multiple_f32(rate, multiple, out, detail) bind(c, &
          name="rm_finite_time_to_multiple_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: multiple
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_time_to_multiple_f32
      function c_time_to_multiple_propagate_f32(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_time_to_multiple_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_time_to_multiple_propagate_f32
      function c_annuity_pv(rate, nper, payment, when, out, detail) bind(c, &
          name="rm_finite_annuity_pv") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: nper
         real(c_double), value :: payment
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_pv
      function c_annuity_pv_propagate(value, std_dev, corr, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_annuity_pv_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_pv_propagate
      function c_annuity_pv_f32(rate, nper, payment, when, out, detail) bind(c, &
          name="rm_finite_annuity_pv_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: nper
         real(c_float), value :: payment
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_pv_f32
      function c_annuity_pv_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_annuity_pv_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_pv_propagate_f32
      function c_annuity_fv(rate, nper, payment, when, out, detail) bind(c, &
          name="rm_finite_annuity_fv") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: nper
         real(c_double), value :: payment
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_fv
      function c_annuity_fv_propagate(value, std_dev, corr, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_annuity_fv_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_fv_propagate
      function c_annuity_fv_f32(rate, nper, payment, when, out, detail) bind(c, &
          name="rm_finite_annuity_fv_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: nper
         real(c_float), value :: payment
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_fv_f32
      function c_annuity_fv_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_annuity_fv_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_annuity_fv_propagate_f32
      function c_growing_annuity_pv(rate, growth, nper, payment, out, detail) bind(c, &
          name="rm_finite_growing_annuity_pv") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: growth
         real(c_double), value :: nper
         real(c_double), value :: payment
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_annuity_pv
      function c_growing_annuity_pv_propagate(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_growing_annuity_pv_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_annuity_pv_propagate
      function c_growing_annuity_pv_f32(rate, growth, nper, payment, out, detail) bind(c, &
          name="rm_finite_growing_annuity_pv_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: growth
         real(c_float), value :: nper
         real(c_float), value :: payment
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_annuity_pv_f32
      function c_growing_annuity_pv_propagate_f32(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_growing_annuity_pv_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_annuity_pv_propagate_f32
      function c_perpetuity(rate, payment, when, out, detail) bind(c, &
          name="rm_finite_perpetuity") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: payment
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_perpetuity
      function c_perpetuity_propagate(value, std_dev, corr, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_perpetuity_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_perpetuity_propagate
      function c_perpetuity_f32(rate, payment, when, out, detail) bind(c, &
          name="rm_finite_perpetuity_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: payment
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_perpetuity_f32
      function c_perpetuity_propagate_f32(value, std_dev, corr, when, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_perpetuity_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_perpetuity_propagate_f32
      function c_growing_perpetuity(rate, growth, payment, out, detail) bind(c, &
          name="rm_finite_growing_perpetuity") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: growth
         real(c_double), value :: payment
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_perpetuity
      function c_growing_perpetuity_propagate(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_growing_perpetuity_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_perpetuity_propagate
      function c_growing_perpetuity_f32(rate, growth, payment, out, detail) bind(c, &
          name="rm_finite_growing_perpetuity_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: growth
         real(c_float), value :: payment
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_perpetuity_f32
      function c_growing_perpetuity_propagate_f32(value, std_dev, corr, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_growing_perpetuity_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_growing_perpetuity_propagate_f32
      function c_sinking_fund_payment(rate, nper, future_value, when, out, detail) bind(c, &
          name="rm_finite_sinking_fund_payment") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: nper
         real(c_double), value :: future_value
         integer(c_int32_t), value :: when
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sinking_fund_payment
      function c_sinking_fund_payment_propagate(value, std_dev, corr, when, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_sinking_fund_payment_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sinking_fund_payment_propagate
      function c_sinking_fund_payment_f32(rate, nper, future_value, when, out, detail) bind(c, &
          name="rm_finite_sinking_fund_payment_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: nper
         real(c_float), value :: future_value
         integer(c_int32_t), value :: when
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sinking_fund_payment_f32
      function c_sinking_fund_payment_propagate_f32(value, std_dev, corr, when, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_sinking_fund_payment_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: when
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sinking_fund_payment_propagate_f32
      function c_straight_line(cost, salvage, life, out, detail) bind(c, &
          name="rm_finite_straight_line") result(code)
         import
         real(c_double), value :: cost
         real(c_double), value :: salvage
         integer(c_int32_t), value :: life
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_straight_line
      function c_straight_line_propagate(value, std_dev, corr, life, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_straight_line_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_straight_line_propagate
      function c_straight_line_f32(cost, salvage, life, out, detail) bind(c, &
          name="rm_finite_straight_line_f32") result(code)
         import
         real(c_float), value :: cost
         real(c_float), value :: salvage
         integer(c_int32_t), value :: life
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_straight_line_f32
      function c_straight_line_propagate_f32(value, std_dev, corr, life, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_straight_line_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_straight_line_propagate_f32
      function c_declining_balance(cost, salvage, life, period, out, detail) bind(c, &
          name="rm_finite_declining_balance") result(code)
         import
         real(c_double), value :: cost
         real(c_double), value :: salvage
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_declining_balance
      function c_declining_balance_propagate(value, std_dev, corr, life, period, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_declining_balance_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_declining_balance_propagate
      function c_declining_balance_f32(cost, salvage, life, period, out, detail) bind(c, &
          name="rm_finite_declining_balance_f32") result(code)
         import
         real(c_float), value :: cost
         real(c_float), value :: salvage
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_declining_balance_f32
      function c_declining_balance_propagate_f32(value, std_dev, corr, life, period, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_declining_balance_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_declining_balance_propagate_f32
      function c_double_declining_balance(cost, salvage, life, period, out, detail) bind(c, &
          name="rm_finite_double_declining_balance") result(code)
         import
         real(c_double), value :: cost
         real(c_double), value :: salvage
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_double_declining_balance
      function c_double_declining_balance_propagate(value, std_dev, corr, life, period, &
          out_value, out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_double_declining_balance_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_double_declining_balance_propagate
      function c_double_declining_balance_f32(cost, salvage, life, period, out, detail) bind(c, &
          name="rm_finite_double_declining_balance_f32") result(code)
         import
         real(c_float), value :: cost
         real(c_float), value :: salvage
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_double_declining_balance_f32
      function c_double_declining_balance_propagate_f32(value, std_dev, corr, life, period, &
          out_value, out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_double_declining_balance_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_double_declining_balance_propagate_f32
      function c_sum_of_years_digits(cost, salvage, life, period, out, detail) bind(c, &
          name="rm_finite_sum_of_years_digits") result(code)
         import
         real(c_double), value :: cost
         real(c_double), value :: salvage
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sum_of_years_digits
      function c_sum_of_years_digits_propagate(value, std_dev, corr, life, period, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_sum_of_years_digits_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sum_of_years_digits_propagate
      function c_sum_of_years_digits_f32(cost, salvage, life, period, out, detail) bind(c, &
          name="rm_finite_sum_of_years_digits_f32") result(code)
         import
         real(c_float), value :: cost
         real(c_float), value :: salvage
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sum_of_years_digits_f32
      function c_sum_of_years_digits_propagate_f32(value, std_dev, corr, life, period, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_sum_of_years_digits_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: life
         integer(c_int32_t), value :: period
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_sum_of_years_digits_propagate_f32
      function c_balance_after(rate, nper, principal, k, out, detail) bind(c, &
          name="rm_finite_balance_after") result(code)
         import
         real(c_double), value :: rate
         integer(c_int32_t), value :: nper
         real(c_double), value :: principal
         integer(c_int32_t), value :: k
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_balance_after
      function c_balance_after_propagate(value, std_dev, corr, nper, k, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_balance_after_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: nper
         integer(c_int32_t), value :: k
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_balance_after_propagate
      function c_balance_after_f32(rate, nper, principal, k, out, detail) bind(c, &
          name="rm_finite_balance_after_f32") result(code)
         import
         real(c_float), value :: rate
         integer(c_int32_t), value :: nper
         real(c_float), value :: principal
         integer(c_int32_t), value :: k
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_balance_after_f32
      function c_balance_after_propagate_f32(value, std_dev, corr, nper, k, out_value, &
          out_std_dev, out_note, out_grad, detail) bind(c, &
          name="rm_finite_balance_after_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: nper
         integer(c_int32_t), value :: k
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_balance_after_propagate_f32
      function c_total_interest(rate, nper, principal, out, detail) bind(c, &
          name="rm_finite_total_interest") result(code)
         import
         real(c_double), value :: rate
         integer(c_int32_t), value :: nper
         real(c_double), value :: principal
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_interest
      function c_total_interest_propagate(value, std_dev, corr, nper, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_total_interest_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: nper
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_interest_propagate
      function c_total_interest_f32(rate, nper, principal, out, detail) bind(c, &
          name="rm_finite_total_interest_f32") result(code)
         import
         real(c_float), value :: rate
         integer(c_int32_t), value :: nper
         real(c_float), value :: principal
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_interest_f32
      function c_total_interest_propagate_f32(value, std_dev, corr, nper, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_total_interest_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: nper
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_interest_propagate_f32
      function c_total_paid(rate, nper, principal, out, detail) bind(c, &
          name="rm_finite_total_paid") result(code)
         import
         real(c_double), value :: rate
         integer(c_int32_t), value :: nper
         real(c_double), value :: principal
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_paid
      function c_total_paid_propagate(value, std_dev, corr, nper, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, name="rm_finite_total_paid_propagate") result(code)
         import
         real(c_double), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: nper
         real(c_double), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_double), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_paid_propagate
      function c_total_paid_f32(rate, nper, principal, out, detail) bind(c, &
          name="rm_finite_total_paid_f32") result(code)
         import
         real(c_float), value :: rate
         integer(c_int32_t), value :: nper
         real(c_float), value :: principal
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_paid_f32
      function c_total_paid_propagate_f32(value, std_dev, corr, nper, out_value, out_std_dev, &
          out_note, out_grad, detail) bind(c, &
          name="rm_finite_total_paid_propagate_f32") result(code)
         import
         real(c_float), intent(in) :: value(*), std_dev(*)
         type(c_ptr), value :: corr
         integer(c_int32_t), value :: nper
         real(c_float), intent(out) :: out_value, out_std_dev
         integer(c_int32_t), intent(out) :: out_note
         real(c_float), intent(inout) :: out_grad(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_total_paid_propagate_f32
      function c_npv(rate, values, count, out, detail) bind(c, name="rm_finite_npv") result(code)
         import
         real(c_double), value :: rate
         real(c_double), intent(in) :: values(*)
         integer(c_size_t), value :: count
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_npv
      function c_npv_f32(rate, values, count, out, detail) bind(c, &
          name="rm_finite_npv_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), intent(in) :: values(*)
         integer(c_size_t), value :: count
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_npv_f32
      function c_irr(values, count, out, detail) bind(c, name="rm_finite_irr") result(code)
         import
         real(c_double), intent(in) :: values(*)
         integer(c_size_t), value :: count
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_irr
      function c_irr_f32(values, count, out, detail) bind(c, name="rm_finite_irr_f32") result(code)
         import
         real(c_float), intent(in) :: values(*)
         integer(c_size_t), value :: count
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_irr_f32
      function c_mirr(values, count, finance_rate, reinvest_rate, out, detail) bind(c, &
          name="rm_finite_mirr") result(code)
         import
         real(c_double), intent(in) :: values(*)
         integer(c_size_t), value :: count
         real(c_double), value :: finance_rate
         real(c_double), value :: reinvest_rate
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_mirr
      function c_mirr_f32(values, count, finance_rate, reinvest_rate, out, detail) bind(c, &
          name="rm_finite_mirr_f32") result(code)
         import
         real(c_float), intent(in) :: values(*)
         integer(c_size_t), value :: count
         real(c_float), value :: finance_rate
         real(c_float), value :: reinvest_rate
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_mirr_f32
      function c_add(rows, cols, a, b, out, detail) bind(c, name="rm_finite_add") result(code)
         import
         integer(c_size_t), value :: rows
         integer(c_size_t), value :: cols
         real(c_double), intent(in) :: a(*)
         real(c_double), intent(in) :: b(*)
         real(c_double), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_add
      function c_add_f32(rows, cols, a, b, out, detail) bind(c, &
          name="rm_finite_add_f32") result(code)
         import
         integer(c_size_t), value :: rows
         integer(c_size_t), value :: cols
         real(c_float), intent(in) :: a(*)
         real(c_float), intent(in) :: b(*)
         real(c_float), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_add_f32
      function c_multiply(m, k_, p, a, b, out, detail) bind(c, &
          name="rm_finite_multiply") result(code)
         import
         integer(c_size_t), value :: m
         integer(c_size_t), value :: k_
         integer(c_size_t), value :: p
         real(c_double), intent(in) :: a(*)
         real(c_double), intent(in) :: b(*)
         real(c_double), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_multiply
      function c_multiply_f32(m, k_, p, a, b, out, detail) bind(c, &
          name="rm_finite_multiply_f32") result(code)
         import
         integer(c_size_t), value :: m
         integer(c_size_t), value :: k_
         integer(c_size_t), value :: p
         real(c_float), intent(in) :: a(*)
         real(c_float), intent(in) :: b(*)
         real(c_float), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_multiply_f32
      function c_power(n, a, e, out, work, detail) bind(c, name="rm_finite_power") result(code)
         import
         integer(c_size_t), value :: n
         real(c_double), intent(in) :: a(*)
         integer(c_int32_t), value :: e
         real(c_double), intent(inout) :: out(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_power
      function c_power_f32(n, a, e, out, work, detail) bind(c, &
          name="rm_finite_power_f32") result(code)
         import
         integer(c_size_t), value :: n
         real(c_float), intent(in) :: a(*)
         integer(c_int32_t), value :: e
         real(c_float), intent(inout) :: out(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_power_f32
      function c_determinant(n, a, work, out, detail) bind(c, &
          name="rm_finite_determinant") result(code)
         import
         integer(c_size_t), value :: n
         real(c_double), intent(in) :: a(*)
         real(c_double), intent(inout) :: work(*)
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_determinant
      function c_determinant_f32(n, a, work, out, detail) bind(c, &
          name="rm_finite_determinant_f32") result(code)
         import
         integer(c_size_t), value :: n
         real(c_float), intent(in) :: a(*)
         real(c_float), intent(inout) :: work(*)
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_determinant_f32
      function c_solve(n, a, b, x, work, detail) bind(c, name="rm_finite_solve") result(code)
         import
         integer(c_size_t), value :: n
         real(c_double), intent(in) :: a(*)
         real(c_double), intent(in) :: b(*)
         real(c_double), intent(inout) :: x(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_solve
      function c_solve_f32(n, a, b, x, work, detail) bind(c, &
          name="rm_finite_solve_f32") result(code)
         import
         integer(c_size_t), value :: n
         real(c_float), intent(in) :: a(*)
         real(c_float), intent(in) :: b(*)
         real(c_float), intent(inout) :: x(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_solve_f32
      function c_inverse(n, a, out, work, detail) bind(c, name="rm_finite_inverse") result(code)
         import
         integer(c_size_t), value :: n
         real(c_double), intent(in) :: a(*)
         real(c_double), intent(inout) :: out(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_inverse
      function c_inverse_f32(n, a, out, work, detail) bind(c, &
          name="rm_finite_inverse_f32") result(code)
         import
         integer(c_size_t), value :: n
         real(c_float), intent(in) :: a(*)
         real(c_float), intent(inout) :: out(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_inverse_f32
      function c_is_row_stochastic(n, p, tol, out, detail) bind(c, &
          name="rm_finite_is_row_stochastic") result(code)
         import
         integer(c_size_t), value :: n
         real(c_double), intent(in) :: p(*)
         real(c_double), value :: tol
         integer(c_int32_t), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_is_row_stochastic
      function c_is_row_stochastic_f32(n, p, tol, out, detail) bind(c, &
          name="rm_finite_is_row_stochastic_f32") result(code)
         import
         integer(c_size_t), value :: n
         real(c_float), intent(in) :: p(*)
         real(c_float), value :: tol
         integer(c_int32_t), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_is_row_stochastic_f32
      function c_distribution_after(n, p, start, steps, out, work, detail) bind(c, &
          name="rm_finite_distribution_after") result(code)
         import
         integer(c_size_t), value :: n
         real(c_double), intent(in) :: p(*)
         real(c_double), intent(in) :: start(*)
         integer(c_int32_t), value :: steps
         real(c_double), intent(inout) :: out(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_distribution_after
      function c_distribution_after_f32(n, p, start, steps, out, work, detail) bind(c, &
          name="rm_finite_distribution_after_f32") result(code)
         import
         integer(c_size_t), value :: n
         real(c_float), intent(in) :: p(*)
         real(c_float), intent(in) :: start(*)
         integer(c_int32_t), value :: steps
         real(c_float), intent(inout) :: out(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_distribution_after_f32
      function c_stationary_distribution(n, p, out, work, detail) bind(c, &
          name="rm_finite_stationary_distribution") result(code)
         import
         integer(c_size_t), value :: n
         real(c_double), intent(in) :: p(*)
         real(c_double), intent(inout) :: out(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_stationary_distribution
      function c_stationary_distribution_f32(n, p, out, work, detail) bind(c, &
          name="rm_finite_stationary_distribution_f32") result(code)
         import
         integer(c_size_t), value :: n
         real(c_float), intent(in) :: p(*)
         real(c_float), intent(inout) :: out(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_stationary_distribution_f32
      function c_fundamental_matrix(t, q, out, work, detail) bind(c, &
          name="rm_finite_fundamental_matrix") result(code)
         import
         integer(c_size_t), value :: t
         real(c_double), intent(in) :: q(*)
         real(c_double), intent(inout) :: out(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_fundamental_matrix
      function c_fundamental_matrix_f32(t, q, out, work, detail) bind(c, &
          name="rm_finite_fundamental_matrix_f32") result(code)
         import
         integer(c_size_t), value :: t
         real(c_float), intent(in) :: q(*)
         real(c_float), intent(inout) :: out(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_fundamental_matrix_f32
      function c_expected_steps(t, q, out, work, detail) bind(c, &
          name="rm_finite_expected_steps") result(code)
         import
         integer(c_size_t), value :: t
         real(c_double), intent(in) :: q(*)
         real(c_double), intent(inout) :: out(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_expected_steps
      function c_expected_steps_f32(t, q, out, work, detail) bind(c, &
          name="rm_finite_expected_steps_f32") result(code)
         import
         integer(c_size_t), value :: t
         real(c_float), intent(in) :: q(*)
         real(c_float), intent(inout) :: out(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_expected_steps_f32
      function c_absorption_probabilities(t, a, q, r, out, work, detail) bind(c, &
          name="rm_finite_absorption_probabilities") result(code)
         import
         integer(c_size_t), value :: t
         integer(c_size_t), value :: a
         real(c_double), intent(in) :: q(*)
         real(c_double), intent(in) :: r(*)
         real(c_double), intent(inout) :: out(*)
         real(c_double), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_absorption_probabilities
      function c_absorption_probabilities_f32(t, a, q, r, out, work, detail) bind(c, &
          name="rm_finite_absorption_probabilities_f32") result(code)
         import
         integer(c_size_t), value :: t
         integer(c_size_t), value :: a
         real(c_float), intent(in) :: q(*)
         real(c_float), intent(in) :: r(*)
         real(c_float), intent(inout) :: out(*)
         real(c_float), intent(inout) :: work(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_absorption_probabilities_f32
      function c_schedule(rate, nper, principal, out, detail) bind(c, &
          name="rm_finite_schedule") result(code)
         import
         real(c_double), value :: rate
         integer(c_int32_t), value :: nper
         real(c_double), value :: principal
         type(rm_period), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_schedule
      function c_schedule_f32(rate, nper, principal, out, detail) bind(c, &
          name="rm_finite_schedule_f32") result(code)
         import
         real(c_float), value :: rate
         integer(c_int32_t), value :: nper
         real(c_float), value :: principal
         type(rm_period_f32), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_schedule_f32
      function c_npv_dated(rate, amounts, times, count, out, detail) bind(c, &
          name="rm_finite_npv_dated") result(code)
         import
         real(c_double), value :: rate
         real(c_double), intent(in) :: amounts(*)
         real(c_double), intent(in) :: times(*)
         integer(c_size_t), value :: count
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_npv_dated
      function c_npv_dated_f32(rate, amounts, times, count, out, detail) bind(c, &
          name="rm_finite_npv_dated_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), intent(in) :: amounts(*)
         real(c_float), intent(in) :: times(*)
         integer(c_size_t), value :: count
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_npv_dated_f32
      function c_irr_dated(amounts, times, count, out, detail) bind(c, &
          name="rm_finite_irr_dated") result(code)
         import
         real(c_double), intent(in) :: amounts(*)
         real(c_double), intent(in) :: times(*)
         integer(c_size_t), value :: count
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_irr_dated
      function c_irr_dated_f32(amounts, times, count, out, detail) bind(c, &
          name="rm_finite_irr_dated_f32") result(code)
         import
         real(c_float), intent(in) :: amounts(*)
         real(c_float), intent(in) :: times(*)
         integer(c_size_t), value :: count
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_irr_dated_f32
      function c_xnpv(rate, amounts, day_numbers, count, out, detail) bind(c, &
          name="rm_finite_xnpv") result(code)
         import
         real(c_double), value :: rate
         real(c_double), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xnpv
      function c_xnpv_f32(rate, amounts, day_numbers, count, out, detail) bind(c, &
          name="rm_finite_xnpv_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xnpv_f32
      function c_xnpv_with(rate, amounts, day_numbers, count, year_days, out, detail) bind(c, &
          name="rm_finite_xnpv_with") result(code)
         import
         real(c_double), value :: rate
         real(c_double), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_double), value :: year_days
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xnpv_with
      function c_xnpv_with_f32(rate, amounts, day_numbers, count, year_days, out, detail) bind(c, &
          name="rm_finite_xnpv_with_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_float), value :: year_days
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xnpv_with_f32
      function c_xirr(amounts, day_numbers, count, guess, out, detail) bind(c, &
          name="rm_finite_xirr") result(code)
         import
         real(c_double), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_double), value :: guess
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xirr
      function c_xirr_f32(amounts, day_numbers, count, guess, out, detail) bind(c, &
          name="rm_finite_xirr_f32") result(code)
         import
         real(c_float), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_float), value :: guess
         real(c_float), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xirr_f32
      function c_xirr_all(amounts, day_numbers, count, low, high, out, out_len, found, &
          detail) bind(c, name="rm_finite_xirr_all") result(code)
         import
         real(c_double), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_double), value :: low
         real(c_double), value :: high
         real(c_double), intent(inout) :: out(*)
         integer(c_size_t), value :: out_len
         integer(c_size_t), intent(inout) :: found
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xirr_all
      function c_xirr_all_f32(amounts, day_numbers, count, low, high, out, out_len, found, &
          detail) bind(c, name="rm_finite_xirr_all_f32") result(code)
         import
         real(c_float), intent(in) :: amounts(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_float), value :: low
         real(c_float), value :: high
         real(c_float), intent(inout) :: out(*)
         integer(c_size_t), value :: out_len
         integer(c_size_t), intent(inout) :: found
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xirr_all_f32
      function c_xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, count, &
          out_value, out_std_dev, detail) bind(c, name="rm_finite_xnpv_u") result(code)
         import
         real(c_double), value :: rate
         real(c_double), value :: rate_std_dev
         real(c_double), intent(in) :: amounts(*)
         real(c_double), intent(in) :: amount_std_devs(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_double), intent(inout) :: out_value
         real(c_double), intent(inout) :: out_std_dev
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xnpv_u
      function c_xnpv_u_f32(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, count, &
          out_value, out_std_dev, detail) bind(c, name="rm_finite_xnpv_u_f32") result(code)
         import
         real(c_float), value :: rate
         real(c_float), value :: rate_std_dev
         real(c_float), intent(in) :: amounts(*)
         real(c_float), intent(in) :: amount_std_devs(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_float), intent(inout) :: out_value
         real(c_float), intent(inout) :: out_std_dev
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xnpv_u_f32
      function c_xirr_u(amounts, amount_std_devs, day_numbers, count, guess, out_value, &
          out_std_dev, detail) bind(c, name="rm_finite_xirr_u") result(code)
         import
         real(c_double), intent(in) :: amounts(*)
         real(c_double), intent(in) :: amount_std_devs(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_double), value :: guess
         real(c_double), intent(inout) :: out_value
         real(c_double), intent(inout) :: out_std_dev
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xirr_u
      function c_xirr_u_f32(amounts, amount_std_devs, day_numbers, count, guess, out_value, &
          out_std_dev, detail) bind(c, name="rm_finite_xirr_u_f32") result(code)
         import
         real(c_float), intent(in) :: amounts(*)
         real(c_float), intent(in) :: amount_std_devs(*)
         integer(c_int64_t), intent(in) :: day_numbers(*)
         integer(c_size_t), value :: count
         real(c_float), value :: guess
         real(c_float), intent(inout) :: out_value
         real(c_float), intent(inout) :: out_std_dev
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_xirr_u_f32
      function c_error_kind(code) bind(c, name="rm_finite_error_kind") result(kind)
         import
         integer(c_int32_t), value :: code
         integer(c_int32_t) :: kind
      end function c_error_kind
      function c_error_kind_name(code) bind(c, name="rm_finite_error_kind_name") result(text)
         import
         integer(c_int32_t), value :: code
         type(c_ptr) :: text
      end function c_error_kind_name
      function c_status_name(status) bind(c, name="rm_finite_status_name") result(text)
         import
         integer(c_int32_t), value :: status
         type(c_ptr) :: text
      end function c_status_name
      function c_note_text(note) bind(c, name="rm_finite_math_note_text") result(text)
         import
         integer(c_int32_t), value :: note
         type(c_ptr) :: text
      end function c_note_text
      function c_version() bind(c, name="rm_finite_version") result(text)
         import
         type(c_ptr) :: text
      end function c_version
   end interface

   interface finish
      module procedure finish_f64, finish_f32
   end interface finish

   interface corr_pointer
      module procedure corr_pointer_f64, corr_pointer_f32
   end interface corr_pointer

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



   !> Bonds, day counts and the step-by-step exact simplex (written by hand; double precision only).
   public :: bond_price, bond_yield, bond_duration, zero_coupon_price, zero_coupon_yield
   public :: day_count_factor, days_between, is_leap_year, lp_solve_steps, lp_step_callback

   abstract interface
      !> Called for each tableau. num and den are (rows+1) by (cols+1); the last row is the cost row.
      !> entering and leaving are -1 when none. Return 0 to go on, any other value to stop.
      function lp_step_callback(phase, rows, cols, num, den, entering, leaving) result(stop)
         import :: c_int64_t
         integer, intent(in) :: phase, rows, cols
         integer(c_int64_t), intent(in) :: num(:,:), den(:,:)
         integer, intent(in) :: entering, leaving
         integer :: stop
      end function lp_step_callback
   end interface

   type :: step_holder
      procedure(lp_step_callback), pointer, nopass :: call_back => null()
   end type step_holder

   interface
      function c_bond_price(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, &
         yield_rate, out, detail) bind(c, name="rm_finite_bond_price") result(code)
         import
         real(c_double), value :: face, coupon_rate, redemption, next_coupon_fraction, yield_rate
         integer(c_int32_t), value :: frequency, periods
         real(c_double), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_bond_price
      function c_bond_yield(dirty_price, face, coupon_rate, frequency, periods, redemption, &
         next_coupon_fraction, out, detail) bind(c, name="rm_finite_bond_yield") result(code)
         import
         real(c_double), value :: dirty_price, face, coupon_rate, redemption, next_coupon_fraction
         integer(c_int32_t), value :: frequency, periods
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_bond_yield
      function c_bond_duration(face, coupon_rate, frequency, periods, redemption, next_coupon_fraction, &
         yield_rate, out, detail) bind(c, name="rm_finite_bond_duration") result(code)
         import
         real(c_double), value :: face, coupon_rate, redemption, next_coupon_fraction, yield_rate
         integer(c_int32_t), value :: frequency, periods
         real(c_double), intent(inout) :: out(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_bond_duration
      function c_zero_coupon_price(face, yield_rate, frequency, years, out, detail) &
         bind(c, name="rm_finite_zero_coupon_price") result(code)
         import
         real(c_double), value :: face, yield_rate, years
         integer(c_int32_t), value :: frequency
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_zero_coupon_price
      function c_zero_coupon_yield(price, face, frequency, years, out, detail) &
         bind(c, name="rm_finite_zero_coupon_yield") result(code)
         import
         real(c_double), value :: price, face, years
         integer(c_int32_t), value :: frequency
         real(c_double), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_zero_coupon_yield
      function c_day_count_factor(sy, sm, sd, ey, em, ed, convention, ny, nm, nd, frequency, out, fraction, &
         detail) bind(c, name="rm_finite_day_count_factor") result(code)
         import
         integer(c_int32_t), value :: sy, sm, sd, ey, em, ed, convention, ny, nm, nd, frequency
         real(c_double), intent(inout) :: out
         integer(c_int64_t), intent(inout) :: fraction(*)
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_day_count_factor
      function c_days_between(sy, sm, sd, ey, em, ed, out, detail) &
         bind(c, name="rm_finite_days_between") result(code)
         import
         integer(c_int32_t), value :: sy, sm, sd, ey, em, ed
         integer(c_int64_t), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_days_between
      function c_is_leap_year(year, out, detail) bind(c, name="rm_finite_is_leap_year") result(code)
         import
         integer(c_int32_t), value :: year
         integer(c_int32_t), intent(inout) :: out
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_is_leap_year
      function c_lp_solve_steps(sense, n, m, cn, cd, an, ad, rel, bn, bd, callback, user, status, detail) &
         bind(c, name="rm_finite_lp_solve_steps") result(code)
         import
         integer(c_int32_t), value :: sense
         integer(c_size_t), value :: n, m
         integer(c_int64_t), intent(in) :: cn(*), cd(*), an(*), ad(*), bn(*), bd(*)
         integer(c_int32_t), intent(in) :: rel(*)
         type(c_funptr), value :: callback
         type(c_ptr), value :: user
         integer(c_int32_t), intent(out) :: status
         type(rm_detail), intent(out) :: detail
         integer(c_int32_t) :: code
      end function c_lp_solve_steps
   end interface
   interface by_rows
      module procedure by_rows_f64, by_rows_f32
   end interface by_rows

contains

   !> True when the call gave no result.
   pure logical function failed(self)
      class(rm_error), intent(in) :: self
      failed = self%code /= 0
   end function failed

   !> The text of a note: empty without a note, else the kind and the input name.
   function note_text(note) result(text)
      type(rm_note), intent(in) :: note
      character(len=:), allocatable :: text
      text = ''
      if (note%kind == RM_NOTE_NONE) return
      text = trim(note%kind_name)
      if (len_trim(note%input) > 0) text = text // ': ' // trim(note%input)
   end function note_text

   !> Decode the note code of the C library into a note, naming the input by its position.
   subroutine read_note(code, names, note)
      integer(c_int32_t), intent(in) :: code
      character(len=*), intent(in) :: names(:)
      type(rm_note), intent(out) :: note
      if (code <= 0) return
      note%kind = int(iand(code, 255_c_int32_t))
      note%kind_name = from_c(c_note_text(code))
      if (code >= 256) then
         note%position = int(code / 256)
         if (note%position <= size(names)) note%input = names(note%position)
      end if
   end subroutine read_note

   function library_version() result(text)
      character(len=:), allocatable :: text
      text = from_c(c_version())
   end function library_version

   integer function error_kind(code)
      integer, intent(in) :: code
      error_kind = c_error_kind(int(code, c_int32_t))
   end function error_kind

   function error_kind_name(code) result(text)
      integer, intent(in) :: code
      character(len=:), allocatable :: text
      text = from_c(c_error_kind_name(int(code, c_int32_t)))
   end function error_kind_name

   function status_name(status) result(text)
      integer, intent(in) :: status
      character(len=:), allocatable :: text
      text = from_c(c_status_name(int(status, c_int32_t)))
   end function status_name

   function from_c(address) result(text)
      type(c_ptr), intent(in) :: address
      character(len=:), allocatable :: text
      character(kind=c_char), pointer :: chars(:)
      integer :: i
      text = ''
      if (.not. c_associated(address)) return
      call c_f_pointer(address, chars, [256])
      do i = 1, size(chars)
         if (chars(i) == c_null_char) exit
         text = text // chars(i)
      end do
   end function from_c

   subroutine copy_text(chars, text)
      character(kind=c_char), intent(in) :: chars(:)
      character(len=*), intent(out) :: text
      integer :: i
      text = ''
      do i = 1, min(size(chars), len(text))
         if (chars(i) == c_null_char) exit
         text(i:i) = chars(i)
      end do
   end subroutine copy_text

   subroutine read_error(code, detail, err)
      integer(c_int32_t), intent(in) :: code
      type(rm_detail), intent(in) :: detail
      type(rm_error), intent(out) :: err
      if (code == 0) return
      err%code = code
      err%kind = error_kind(err%code)
      err%kind_name = error_kind_name(err%code)
      call copy_text(detail%field, err%field)
      call copy_text(detail%reason, err%reason)
   end subroutine read_error

   !> An error that the module finds before it calls the C library.
   subroutine local_error(err, kind, position, field, reason)
      type(rm_error), intent(inout) :: err
      integer, intent(in) :: kind, position
      character(len=*), intent(in) :: field, reason
      err%code = kind + 256 * (position + 1)
      err%kind = kind
      err%kind_name = error_kind_name(err%code)
      err%field = field
      err%reason = reason
   end subroutine local_error

   !> The elements of a matrix in row order, as the C library reads them.
   pure function by_rows_f64(a) result(flat)
      real(c_double), intent(in) :: a(:, :)
      real(c_double) :: flat(size(a))
      flat = reshape(transpose(a), [size(a)])
   end function by_rows_f64

   pure function by_rows_f32(a) result(flat)
      real(c_float), intent(in) :: a(:, :)
      real(c_float) :: flat(size(a))
      flat = reshape(transpose(a), [size(a)])
   end function by_rows_f32

   !> The row-order copy of an optional correlation matrix; null means the identity.
   subroutine corr_pointer_f64(corr, n, flat, cptr, err)
      real(c_double), intent(in), optional :: corr(:, :)
      integer, intent(in) :: n
      real(c_double), intent(inout), target :: flat(:)
      type(c_ptr), intent(out) :: cptr
      type(rm_error), intent(inout) :: err
      cptr = c_null_ptr
      if (.not. present(corr)) return
      if (size(corr, 1) /= n .or. size(corr, 2) /= n) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'corr', 'needs one row for each real input')
         return
      end if
      flat = by_rows(corr)
      cptr = c_loc(flat)
   end subroutine corr_pointer_f64

   subroutine corr_pointer_f32(corr, n, flat, cptr, err)
      real(c_float), intent(in), optional :: corr(:, :)
      integer, intent(in) :: n
      real(c_float), intent(inout), target :: flat(:)
      type(c_ptr), intent(out) :: cptr
      type(rm_error), intent(inout) :: err
      cptr = c_null_ptr
      if (.not. present(corr)) return
      if (size(corr, 1) /= n .or. size(corr, 2) /= n) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'corr', 'needs one row for each real input')
         return
      end if
      flat = by_rows(corr)
      cptr = c_loc(flat)
   end subroutine corr_pointer_f32

   !> Store the outcome of a propagate call: the error, or the result with its note.
   subroutine finish_f64(code, detail, note, names, value, dev, grad, err, res)
      integer(c_int32_t), intent(in) :: code, note
      type(rm_detail), intent(in) :: detail
      character(len=*), intent(in) :: names(:)
      real(c_double), intent(in) :: value, dev, grad(:)
      type(rm_error), intent(inout) :: err
      type(rm_measured_result), intent(out) :: res
      call read_error(code, detail, err)
      if (code /= 0) return
      res%value = value
      res%std_dev = dev
      res%grad = grad
      call read_note(note, names, res%note)
      res%available = res%note%kind /= RM_NOTE_UNAVAILABLE
   end subroutine finish_f64

   subroutine finish_f32(code, detail, note, names, value, dev, grad, err, res)
      integer(c_int32_t), intent(in) :: code, note
      type(rm_detail), intent(in) :: detail
      character(len=*), intent(in) :: names(:)
      real(c_float), intent(in) :: value, dev, grad(:)
      type(rm_error), intent(inout) :: err
      type(rm_measured_result_f32), intent(out) :: res
      call read_error(code, detail, err)
      if (code /= 0) return
      res%value = value
      res%std_dev = dev
      res%grad = grad
      call read_note(note, names, res%note)
      res%available = res%note%kind /= RM_NOTE_UNAVAILABLE
   end subroutine finish_f32

   subroutine fv_f64(rate, nper, pmt, pv, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: pmt
      real(c_double), intent(in) :: pv
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_fv(rate, nper, pmt, pv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine fv_f64

   subroutine fv_m64(rate, nper, pmt, pv, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, pmt, pv
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pmt', 'pv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, pmt%value, pv%value]
      dev = [rate%std_dev, nper%std_dev, pmt%std_dev, pv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_fv_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine fv_m64

   subroutine fv_f32(rate, nper, pmt, pv, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: pmt
      real(c_float), intent(in) :: pv
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_fv_f32(rate, nper, pmt, pv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine fv_f32

   subroutine fv_m32(rate, nper, pmt, pv, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, pmt, pv
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pmt', 'pv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, pmt%value, pv%value]
      dev = [rate%std_dev, nper%std_dev, pmt%std_dev, pv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_fv_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine fv_m32

   subroutine pv_f64(rate, nper, pmt, fv, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: pmt
      real(c_double), intent(in) :: fv
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_pv(rate, nper, pmt, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine pv_f64

   subroutine pv_m64(rate, nper, pmt, fv, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, pmt, fv
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pmt', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, pmt%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pmt%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_pv_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine pv_m64

   subroutine pv_f32(rate, nper, pmt, fv, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: pmt
      real(c_float), intent(in) :: fv
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_pv_f32(rate, nper, pmt, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine pv_f32

   subroutine pv_m32(rate, nper, pmt, fv, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, pmt, fv
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pmt', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, pmt%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pmt%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_pv_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine pv_m32

   subroutine pmt_f64(rate, nper, pv, fv, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: pv
      real(c_double), intent(in) :: fv
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_pmt(rate, nper, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine pmt_f64

   subroutine pmt_m64(rate, nper, pv, fv, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, pv, fv
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, pv%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_pmt_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine pmt_m64

   subroutine pmt_f32(rate, nper, pv, fv, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: pv
      real(c_float), intent(in) :: fv
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_pmt_f32(rate, nper, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine pmt_f32

   subroutine pmt_m32(rate, nper, pv, fv, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, pv, fv
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, pv%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_pmt_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine pmt_m32

   subroutine nper_f64(rate, pmt, pv, fv, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: pmt
      real(c_double), intent(in) :: pv
      real(c_double), intent(in) :: fv
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_nper(rate, pmt, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine nper_f64

   subroutine nper_m64(rate, pmt, pv, fv, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, pmt, pv, fv
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'pmt', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, pmt%value, pv%value, fv%value]
      dev = [rate%std_dev, pmt%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_nper_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine nper_m64

   subroutine nper_f32(rate, pmt, pv, fv, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: pmt
      real(c_float), intent(in) :: pv
      real(c_float), intent(in) :: fv
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_nper_f32(rate, pmt, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine nper_f32

   subroutine nper_m32(rate, pmt, pv, fv, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, pmt, pv, fv
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'pmt', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, pmt%value, pv%value, fv%value]
      dev = [rate%std_dev, pmt%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_nper_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine nper_m32

   subroutine rate_f64(nper, pmt, pv, fv, res, err, when)
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: pmt
      real(c_double), intent(in) :: pv
      real(c_double), intent(in) :: fv
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_rate(nper, pmt, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine rate_f64

   subroutine rate_m64(nper, pmt, pv, fv, res, err, when, corr)
      type(rm_measured), intent(in) :: nper, pmt, pv, fv
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'nper', 'pmt', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [nper%value, pmt%value, pv%value, fv%value]
      dev = [nper%std_dev, pmt%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_rate_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine rate_m64

   subroutine rate_f32(nper, pmt, pv, fv, res, err, when)
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: pmt
      real(c_float), intent(in) :: pv
      real(c_float), intent(in) :: fv
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_rate_f32(nper, pmt, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine rate_f32

   subroutine rate_m32(nper, pmt, pv, fv, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: nper, pmt, pv, fv
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'nper', 'pmt', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [nper%value, pmt%value, pv%value, fv%value]
      dev = [nper%std_dev, pmt%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_rate_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine rate_m32

   subroutine ipmt_f64(rate, per, nper, pv, fv, res, err, when)
      real(c_double), intent(in) :: rate
      integer, intent(in) :: per
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: pv
      real(c_double), intent(in) :: fv
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'per', &
            'must be 0 or more')
         return
      end if
      code = c_ipmt(rate, int(per, c_int32_t), nper, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine ipmt_f64

   subroutine ipmt_m64(rate, per, nper, pv, fv, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, pv, fv
      integer, intent(in) :: per
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'per', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, nper%value, pv%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_ipmt_propagate(value, dev, cptr, int(per, c_int32_t), timing, out_v, out_s, note, &
          grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine ipmt_m64

   subroutine ipmt_f32(rate, per, nper, pv, fv, res, err, when)
      real(c_float), intent(in) :: rate
      integer, intent(in) :: per
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: pv
      real(c_float), intent(in) :: fv
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'per', &
            'must be 0 or more')
         return
      end if
      code = c_ipmt_f32(rate, int(per, c_int32_t), nper, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine ipmt_f32

   subroutine ipmt_m32(rate, per, nper, pv, fv, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, pv, fv
      integer, intent(in) :: per
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'per', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, nper%value, pv%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_ipmt_propagate_f32(value, dev, cptr, int(per, c_int32_t), timing, out_v, out_s, &
          note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine ipmt_m32

   subroutine ppmt_f64(rate, per, nper, pv, fv, res, err, when)
      real(c_double), intent(in) :: rate
      integer, intent(in) :: per
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: pv
      real(c_double), intent(in) :: fv
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'per', &
            'must be 0 or more')
         return
      end if
      code = c_ppmt(rate, int(per, c_int32_t), nper, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine ppmt_f64

   subroutine ppmt_m64(rate, per, nper, pv, fv, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, pv, fv
      integer, intent(in) :: per
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'per', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, nper%value, pv%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_ppmt_propagate(value, dev, cptr, int(per, c_int32_t), timing, out_v, out_s, note, &
          grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine ppmt_m64

   subroutine ppmt_f32(rate, per, nper, pv, fv, res, err, when)
      real(c_float), intent(in) :: rate
      integer, intent(in) :: per
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: pv
      real(c_float), intent(in) :: fv
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'per', &
            'must be 0 or more')
         return
      end if
      code = c_ppmt_f32(rate, int(per, c_int32_t), nper, pv, fv, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine ppmt_f32

   subroutine ppmt_m32(rate, per, nper, pv, fv, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, pv, fv
      integer, intent(in) :: per
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'nper', 'pv', 'fv']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      if (per < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'per', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, nper%value, pv%value, fv%value]
      dev = [rate%std_dev, nper%std_dev, pv%std_dev, fv%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_ppmt_propagate_f32(value, dev, cptr, int(per, c_int32_t), timing, out_v, out_s, &
          note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine ppmt_m32

   subroutine simple_interest_f64(principal, rate, time, res, err)
      real(c_double), intent(in) :: principal
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: time
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_simple_interest(principal, rate, time, res, detail)
      call read_error(code, detail, err)
   end subroutine simple_interest_f64

   subroutine simple_interest_m64(principal, rate, time, res, err, corr)
      type(rm_measured), intent(in) :: principal, rate, time
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_double), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'principal', 'rate', 'time']
      value = [principal%value, rate%value, time%value]
      dev = [principal%std_dev, rate%std_dev, time%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_simple_interest_propagate(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine simple_interest_m64

   subroutine simple_interest_f32(principal, rate, time, res, err)
      real(c_float), intent(in) :: principal
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: time
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_simple_interest_f32(principal, rate, time, res, detail)
      call read_error(code, detail, err)
   end subroutine simple_interest_f32

   subroutine simple_interest_m32(principal, rate, time, res, err, corr)
      type(rm_measured_f32), intent(in) :: principal, rate, time
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_float), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'principal', 'rate', 'time']
      value = [principal%value, rate%value, time%value]
      dev = [principal%std_dev, rate%std_dev, time%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_simple_interest_propagate_f32(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine simple_interest_m32

   subroutine compound_amount_f64(principal, annual_rate, periods_per_year, years, res, err)
      real(c_double), intent(in) :: principal
      real(c_double), intent(in) :: annual_rate
      integer, intent(in) :: periods_per_year
      real(c_double), intent(in) :: years
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      code = c_compound_amount(principal, annual_rate, int(periods_per_year, c_int32_t), years, &
          res, detail)
      call read_error(code, detail, err)
   end subroutine compound_amount_f64

   subroutine compound_amount_m64(principal, annual_rate, periods_per_year, years, res, err, corr)
      type(rm_measured), intent(in) :: principal, annual_rate, years
      integer, intent(in) :: periods_per_year
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_double), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'principal', &
          'annual_rate', 'years']
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      value = [principal%value, annual_rate%value, years%value]
      dev = [principal%std_dev, annual_rate%std_dev, years%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_compound_amount_propagate(value, dev, cptr, int(periods_per_year, c_int32_t), &
          out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine compound_amount_m64

   subroutine compound_amount_f32(principal, annual_rate, periods_per_year, years, res, err)
      real(c_float), intent(in) :: principal
      real(c_float), intent(in) :: annual_rate
      integer, intent(in) :: periods_per_year
      real(c_float), intent(in) :: years
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      code = c_compound_amount_f32(principal, annual_rate, int(periods_per_year, c_int32_t), &
          years, res, detail)
      call read_error(code, detail, err)
   end subroutine compound_amount_f32

   subroutine compound_amount_m32(principal, annual_rate, periods_per_year, years, res, err, corr)
      type(rm_measured_f32), intent(in) :: principal, annual_rate, years
      integer, intent(in) :: periods_per_year
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_float), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'principal', &
          'annual_rate', 'years']
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      value = [principal%value, annual_rate%value, years%value]
      dev = [principal%std_dev, annual_rate%std_dev, years%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_compound_amount_propagate_f32(value, dev, cptr, int(periods_per_year, c_int32_t), &
          out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine compound_amount_m32

   subroutine continuous_amount_f64(principal, annual_rate, years, res, err)
      real(c_double), intent(in) :: principal
      real(c_double), intent(in) :: annual_rate
      real(c_double), intent(in) :: years
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_continuous_amount(principal, annual_rate, years, res, detail)
      call read_error(code, detail, err)
   end subroutine continuous_amount_f64

   subroutine continuous_amount_m64(principal, annual_rate, years, res, err, corr)
      type(rm_measured), intent(in) :: principal, annual_rate, years
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_double), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'principal', &
          'annual_rate', 'years']
      value = [principal%value, annual_rate%value, years%value]
      dev = [principal%std_dev, annual_rate%std_dev, years%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_continuous_amount_propagate(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine continuous_amount_m64

   subroutine continuous_amount_f32(principal, annual_rate, years, res, err)
      real(c_float), intent(in) :: principal
      real(c_float), intent(in) :: annual_rate
      real(c_float), intent(in) :: years
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_continuous_amount_f32(principal, annual_rate, years, res, detail)
      call read_error(code, detail, err)
   end subroutine continuous_amount_f32

   subroutine continuous_amount_m32(principal, annual_rate, years, res, err, corr)
      type(rm_measured_f32), intent(in) :: principal, annual_rate, years
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_float), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'principal', &
          'annual_rate', 'years']
      value = [principal%value, annual_rate%value, years%value]
      dev = [principal%std_dev, annual_rate%std_dev, years%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_continuous_amount_propagate_f32(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine continuous_amount_m32

   subroutine effective_rate_f64(nominal_rate, periods_per_year, res, err)
      real(c_double), intent(in) :: nominal_rate
      integer, intent(in) :: periods_per_year
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      code = c_effective_rate(nominal_rate, int(periods_per_year, c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine effective_rate_f64

   subroutine effective_rate_m64(nominal_rate, periods_per_year, res, err, corr)
      type(rm_measured), intent(in) :: nominal_rate
      integer, intent(in) :: periods_per_year
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(1), dev(1), grad(1), out_v, out_s
      real(c_double), target :: flat(1)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(1) = [character(len=16) :: 'nominal_rate']
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      value = [nominal_rate%value]
      dev = [nominal_rate%std_dev]
      call corr_pointer(corr, 1, flat, cptr, err)
      if (err%failed()) return
      code = c_effective_rate_propagate(value, dev, cptr, int(periods_per_year, c_int32_t), &
          out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine effective_rate_m64

   subroutine effective_rate_f32(nominal_rate, periods_per_year, res, err)
      real(c_float), intent(in) :: nominal_rate
      integer, intent(in) :: periods_per_year
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      code = c_effective_rate_f32(nominal_rate, int(periods_per_year, c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine effective_rate_f32

   subroutine effective_rate_m32(nominal_rate, periods_per_year, res, err, corr)
      type(rm_measured_f32), intent(in) :: nominal_rate
      integer, intent(in) :: periods_per_year
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(1), dev(1), grad(1), out_v, out_s
      real(c_float), target :: flat(1)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(1) = [character(len=16) :: 'nominal_rate']
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      value = [nominal_rate%value]
      dev = [nominal_rate%std_dev]
      call corr_pointer(corr, 1, flat, cptr, err)
      if (err%failed()) return
      code = c_effective_rate_propagate_f32(value, dev, cptr, int(periods_per_year, c_int32_t), &
          out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine effective_rate_m32

   subroutine nominal_rate_f64(effective_rate, periods_per_year, res, err)
      real(c_double), intent(in) :: effective_rate
      integer, intent(in) :: periods_per_year
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      code = c_nominal_rate(effective_rate, int(periods_per_year, c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine nominal_rate_f64

   subroutine nominal_rate_m64(effective_rate, periods_per_year, res, err, corr)
      type(rm_measured), intent(in) :: effective_rate
      integer, intent(in) :: periods_per_year
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(1), dev(1), grad(1), out_v, out_s
      real(c_double), target :: flat(1)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(1) = [character(len=16) :: 'effective_rate']
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      value = [effective_rate%value]
      dev = [effective_rate%std_dev]
      call corr_pointer(corr, 1, flat, cptr, err)
      if (err%failed()) return
      code = c_nominal_rate_propagate(value, dev, cptr, int(periods_per_year, c_int32_t), out_v, &
          out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine nominal_rate_m64

   subroutine nominal_rate_f32(effective_rate, periods_per_year, res, err)
      real(c_float), intent(in) :: effective_rate
      integer, intent(in) :: periods_per_year
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      code = c_nominal_rate_f32(effective_rate, int(periods_per_year, c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine nominal_rate_f32

   subroutine nominal_rate_m32(effective_rate, periods_per_year, res, err, corr)
      type(rm_measured_f32), intent(in) :: effective_rate
      integer, intent(in) :: periods_per_year
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(1), dev(1), grad(1), out_v, out_s
      real(c_float), target :: flat(1)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(1) = [character(len=16) :: 'effective_rate']
      if (periods_per_year < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'periods_per_year', &
            'must be 0 or more')
         return
      end if
      value = [effective_rate%value]
      dev = [effective_rate%std_dev]
      call corr_pointer(corr, 1, flat, cptr, err)
      if (err%failed()) return
      code = c_nominal_rate_propagate_f32(value, dev, cptr, int(periods_per_year, c_int32_t), &
          out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine nominal_rate_m32

   subroutine time_to_multiple_f64(rate, multiple, res, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: multiple
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_time_to_multiple(rate, multiple, res, detail)
      call read_error(code, detail, err)
   end subroutine time_to_multiple_f64

   subroutine time_to_multiple_m64(rate, multiple, res, err, corr)
      type(rm_measured), intent(in) :: rate, multiple
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'multiple']
      value = [rate%value, multiple%value]
      dev = [rate%std_dev, multiple%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_time_to_multiple_propagate(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine time_to_multiple_m64

   subroutine time_to_multiple_f32(rate, multiple, res, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: multiple
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_time_to_multiple_f32(rate, multiple, res, detail)
      call read_error(code, detail, err)
   end subroutine time_to_multiple_f32

   subroutine time_to_multiple_m32(rate, multiple, res, err, corr)
      type(rm_measured_f32), intent(in) :: rate, multiple
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'multiple']
      value = [rate%value, multiple%value]
      dev = [rate%std_dev, multiple%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_time_to_multiple_propagate_f32(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine time_to_multiple_m32

   subroutine annuity_pv_f64(rate, nper, payment, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: payment
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_annuity_pv(rate, nper, payment, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine annuity_pv_f64

   subroutine annuity_pv_m64(rate, nper, payment, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, payment
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_double), target :: flat(9)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'nper', 'payment']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, payment%value]
      dev = [rate%std_dev, nper%std_dev, payment%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_annuity_pv_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine annuity_pv_m64

   subroutine annuity_pv_f32(rate, nper, payment, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: payment
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_annuity_pv_f32(rate, nper, payment, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine annuity_pv_f32

   subroutine annuity_pv_m32(rate, nper, payment, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, payment
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_float), target :: flat(9)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'nper', 'payment']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, payment%value]
      dev = [rate%std_dev, nper%std_dev, payment%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_annuity_pv_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine annuity_pv_m32

   subroutine annuity_fv_f64(rate, nper, payment, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: payment
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_annuity_fv(rate, nper, payment, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine annuity_fv_f64

   subroutine annuity_fv_m64(rate, nper, payment, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, payment
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_double), target :: flat(9)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'nper', 'payment']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, payment%value]
      dev = [rate%std_dev, nper%std_dev, payment%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_annuity_fv_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine annuity_fv_m64

   subroutine annuity_fv_f32(rate, nper, payment, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: payment
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_annuity_fv_f32(rate, nper, payment, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine annuity_fv_f32

   subroutine annuity_fv_m32(rate, nper, payment, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, payment
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_float), target :: flat(9)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'nper', 'payment']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, payment%value]
      dev = [rate%std_dev, nper%std_dev, payment%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_annuity_fv_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine annuity_fv_m32

   subroutine growing_annuity_pv_f64(rate, growth, nper, payment, res, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: growth
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: payment
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_growing_annuity_pv(rate, growth, nper, payment, res, detail)
      call read_error(code, detail, err)
   end subroutine growing_annuity_pv_f64

   subroutine growing_annuity_pv_m64(rate, growth, nper, payment, res, err, corr)
      type(rm_measured), intent(in) :: rate, growth, nper, payment
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_double), target :: flat(16)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'growth', 'nper', &
          'payment']
      value = [rate%value, growth%value, nper%value, payment%value]
      dev = [rate%std_dev, growth%std_dev, nper%std_dev, payment%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_growing_annuity_pv_propagate(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine growing_annuity_pv_m64

   subroutine growing_annuity_pv_f32(rate, growth, nper, payment, res, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: growth
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: payment
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_growing_annuity_pv_f32(rate, growth, nper, payment, res, detail)
      call read_error(code, detail, err)
   end subroutine growing_annuity_pv_f32

   subroutine growing_annuity_pv_m32(rate, growth, nper, payment, res, err, corr)
      type(rm_measured_f32), intent(in) :: rate, growth, nper, payment
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(4), dev(4), grad(4), out_v, out_s
      real(c_float), target :: flat(16)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(4) = [character(len=16) :: 'rate', 'growth', 'nper', &
          'payment']
      value = [rate%value, growth%value, nper%value, payment%value]
      dev = [rate%std_dev, growth%std_dev, nper%std_dev, payment%std_dev]
      call corr_pointer(corr, 4, flat, cptr, err)
      if (err%failed()) return
      code = c_growing_annuity_pv_propagate_f32(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine growing_annuity_pv_m32

   subroutine perpetuity_f64(rate, payment, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: payment
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_perpetuity(rate, payment, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine perpetuity_f64

   subroutine perpetuity_m64(rate, payment, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, payment
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'payment']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, payment%value]
      dev = [rate%std_dev, payment%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_perpetuity_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine perpetuity_m64

   subroutine perpetuity_f32(rate, payment, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: payment
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_perpetuity_f32(rate, payment, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine perpetuity_f32

   subroutine perpetuity_m32(rate, payment, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, payment
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'payment']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, payment%value]
      dev = [rate%std_dev, payment%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_perpetuity_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine perpetuity_m32

   subroutine growing_perpetuity_f64(rate, growth, payment, res, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: growth
      real(c_double), intent(in) :: payment
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_growing_perpetuity(rate, growth, payment, res, detail)
      call read_error(code, detail, err)
   end subroutine growing_perpetuity_f64

   subroutine growing_perpetuity_m64(rate, growth, payment, res, err, corr)
      type(rm_measured), intent(in) :: rate, growth, payment
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_double), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'growth', 'payment']
      value = [rate%value, growth%value, payment%value]
      dev = [rate%std_dev, growth%std_dev, payment%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_growing_perpetuity_propagate(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine growing_perpetuity_m64

   subroutine growing_perpetuity_f32(rate, growth, payment, res, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: growth
      real(c_float), intent(in) :: payment
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_growing_perpetuity_f32(rate, growth, payment, res, detail)
      call read_error(code, detail, err)
   end subroutine growing_perpetuity_f32

   subroutine growing_perpetuity_m32(rate, growth, payment, res, err, corr)
      type(rm_measured_f32), intent(in) :: rate, growth, payment
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_float), target :: flat(9)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'growth', 'payment']
      value = [rate%value, growth%value, payment%value]
      dev = [rate%std_dev, growth%std_dev, payment%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_growing_perpetuity_propagate_f32(value, dev, cptr, out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine growing_perpetuity_m32

   subroutine sinking_fund_payment_f64(rate, nper, future_value, res, err, when)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: nper
      real(c_double), intent(in) :: future_value
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_sinking_fund_payment(rate, nper, future_value, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine sinking_fund_payment_f64

   subroutine sinking_fund_payment_m64(rate, nper, future_value, res, err, when, corr)
      type(rm_measured), intent(in) :: rate, nper, future_value
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_double), target :: flat(9)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'nper', &
          'future_value']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, future_value%value]
      dev = [rate%std_dev, nper%std_dev, future_value%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_sinking_fund_payment_propagate(value, dev, cptr, timing, out_v, out_s, note, grad, &
          detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine sinking_fund_payment_m64

   subroutine sinking_fund_payment_f32(rate, nper, future_value, res, err, when)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: nper
      real(c_float), intent(in) :: future_value
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      integer(c_int32_t) :: timing
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      res = 0
      code = c_sinking_fund_payment_f32(rate, nper, future_value, timing, res, detail)
      call read_error(code, detail, err)
   end subroutine sinking_fund_payment_f32

   subroutine sinking_fund_payment_m32(rate, nper, future_value, res, err, when, corr)
      type(rm_measured_f32), intent(in) :: rate, nper, future_value
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      integer, intent(in), optional :: when
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(3), dev(3), grad(3), out_v, out_s
      real(c_float), target :: flat(9)
      type(c_ptr) :: cptr
      integer(c_int32_t) :: timing
      character(len=16), parameter :: names(3) = [character(len=16) :: 'rate', 'nper', &
          'future_value']
      timing = RM_END
      if (present(when)) timing = int(when, c_int32_t)
      value = [rate%value, nper%value, future_value%value]
      dev = [rate%std_dev, nper%std_dev, future_value%std_dev]
      call corr_pointer(corr, 3, flat, cptr, err)
      if (err%failed()) return
      code = c_sinking_fund_payment_propagate_f32(value, dev, cptr, timing, out_v, out_s, note, &
          grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine sinking_fund_payment_m32

   subroutine straight_line_f64(cost, salvage, life, res, err)
      real(c_double), intent(in) :: cost
      real(c_double), intent(in) :: salvage
      integer, intent(in) :: life
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      code = c_straight_line(cost, salvage, int(life, c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine straight_line_f64

   subroutine straight_line_m64(cost, salvage, life, res, err, corr)
      type(rm_measured), intent(in) :: cost, salvage
      integer, intent(in) :: life
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_straight_line_propagate(value, dev, cptr, int(life, c_int32_t), out_v, out_s, &
          note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine straight_line_m64

   subroutine straight_line_f32(cost, salvage, life, res, err)
      real(c_float), intent(in) :: cost
      real(c_float), intent(in) :: salvage
      integer, intent(in) :: life
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      code = c_straight_line_f32(cost, salvage, int(life, c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine straight_line_f32

   subroutine straight_line_m32(cost, salvage, life, res, err, corr)
      type(rm_measured_f32), intent(in) :: cost, salvage
      integer, intent(in) :: life
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_straight_line_propagate_f32(value, dev, cptr, int(life, c_int32_t), out_v, out_s, &
          note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine straight_line_m32

   subroutine declining_balance_f64(cost, salvage, life, period, res, err)
      real(c_double), intent(in) :: cost
      real(c_double), intent(in) :: salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'period', &
            'must be 0 or more')
         return
      end if
      code = c_declining_balance(cost, salvage, int(life, c_int32_t), int(period, c_int32_t), &
          res, detail)
      call read_error(code, detail, err)
   end subroutine declining_balance_f64

   subroutine declining_balance_m64(cost, salvage, life, period, res, err, corr)
      type(rm_measured), intent(in) :: cost, salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'period', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_declining_balance_propagate(value, dev, cptr, int(life, c_int32_t), int(period, &
          c_int32_t), out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine declining_balance_m64

   subroutine declining_balance_f32(cost, salvage, life, period, res, err)
      real(c_float), intent(in) :: cost
      real(c_float), intent(in) :: salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'period', &
            'must be 0 or more')
         return
      end if
      code = c_declining_balance_f32(cost, salvage, int(life, c_int32_t), int(period, c_int32_t), &
          res, detail)
      call read_error(code, detail, err)
   end subroutine declining_balance_f32

   subroutine declining_balance_m32(cost, salvage, life, period, res, err, corr)
      type(rm_measured_f32), intent(in) :: cost, salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'period', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_declining_balance_propagate_f32(value, dev, cptr, int(life, c_int32_t), &
          int(period, c_int32_t), out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine declining_balance_m32

   subroutine double_declining_balance_f64(cost, salvage, life, period, res, err)
      real(c_double), intent(in) :: cost
      real(c_double), intent(in) :: salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'period', &
            'must be 0 or more')
         return
      end if
      code = c_double_declining_balance(cost, salvage, int(life, c_int32_t), int(period, &
          c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine double_declining_balance_f64

   subroutine double_declining_balance_m64(cost, salvage, life, period, res, err, corr)
      type(rm_measured), intent(in) :: cost, salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'period', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_double_declining_balance_propagate(value, dev, cptr, int(life, c_int32_t), &
          int(period, c_int32_t), out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine double_declining_balance_m64

   subroutine double_declining_balance_f32(cost, salvage, life, period, res, err)
      real(c_float), intent(in) :: cost
      real(c_float), intent(in) :: salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'period', &
            'must be 0 or more')
         return
      end if
      code = c_double_declining_balance_f32(cost, salvage, int(life, c_int32_t), int(period, &
          c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine double_declining_balance_f32

   subroutine double_declining_balance_m32(cost, salvage, life, period, res, err, corr)
      type(rm_measured_f32), intent(in) :: cost, salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'period', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_double_declining_balance_propagate_f32(value, dev, cptr, int(life, c_int32_t), &
          int(period, c_int32_t), out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine double_declining_balance_m32

   subroutine sum_of_years_digits_f64(cost, salvage, life, period, res, err)
      real(c_double), intent(in) :: cost
      real(c_double), intent(in) :: salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'period', &
            'must be 0 or more')
         return
      end if
      code = c_sum_of_years_digits(cost, salvage, int(life, c_int32_t), int(period, c_int32_t), &
          res, detail)
      call read_error(code, detail, err)
   end subroutine sum_of_years_digits_f64

   subroutine sum_of_years_digits_m64(cost, salvage, life, period, res, err, corr)
      type(rm_measured), intent(in) :: cost, salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'period', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_sum_of_years_digits_propagate(value, dev, cptr, int(life, c_int32_t), int(period, &
          c_int32_t), out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine sum_of_years_digits_m64

   subroutine sum_of_years_digits_f32(cost, salvage, life, period, res, err)
      real(c_float), intent(in) :: cost
      real(c_float), intent(in) :: salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'period', &
            'must be 0 or more')
         return
      end if
      code = c_sum_of_years_digits_f32(cost, salvage, int(life, c_int32_t), int(period, &
          c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine sum_of_years_digits_f32

   subroutine sum_of_years_digits_m32(cost, salvage, life, period, res, err, corr)
      type(rm_measured_f32), intent(in) :: cost, salvage
      integer, intent(in) :: life
      integer, intent(in) :: period
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'cost', 'salvage']
      if (life < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'life', &
            'must be 0 or more')
         return
      end if
      if (period < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'period', &
            'must be 0 or more')
         return
      end if
      value = [cost%value, salvage%value]
      dev = [cost%std_dev, salvage%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_sum_of_years_digits_propagate_f32(value, dev, cptr, int(life, c_int32_t), &
          int(period, c_int32_t), out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine sum_of_years_digits_m32

   subroutine balance_after_f64(rate, nper, principal, k, res, err)
      real(c_double), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_double), intent(in) :: principal
      integer, intent(in) :: k
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      if (k < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'k', &
            'must be 0 or more')
         return
      end if
      code = c_balance_after(rate, int(nper, c_int32_t), principal, int(k, c_int32_t), res, detail)
      call read_error(code, detail, err)
   end subroutine balance_after_f64

   subroutine balance_after_m64(rate, nper, principal, k, res, err, corr)
      type(rm_measured), intent(in) :: rate, principal
      integer, intent(in) :: nper
      integer, intent(in) :: k
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'principal']
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'nper', &
            'must be 0 or more')
         return
      end if
      if (k < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'k', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, principal%value]
      dev = [rate%std_dev, principal%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_balance_after_propagate(value, dev, cptr, int(nper, c_int32_t), int(k, c_int32_t), &
          out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine balance_after_m64

   subroutine balance_after_f32(rate, nper, principal, k, res, err)
      real(c_float), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_float), intent(in) :: principal
      integer, intent(in) :: k
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      if (k < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'k', &
            'must be 0 or more')
         return
      end if
      code = c_balance_after_f32(rate, int(nper, c_int32_t), principal, int(k, c_int32_t), res, &
          detail)
      call read_error(code, detail, err)
   end subroutine balance_after_f32

   subroutine balance_after_m32(rate, nper, principal, k, res, err, corr)
      type(rm_measured_f32), intent(in) :: rate, principal
      integer, intent(in) :: nper
      integer, intent(in) :: k
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'principal']
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'nper', &
            'must be 0 or more')
         return
      end if
      if (k < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'k', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, principal%value]
      dev = [rate%std_dev, principal%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_balance_after_propagate_f32(value, dev, cptr, int(nper, c_int32_t), int(k, &
          c_int32_t), out_v, out_s, note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine balance_after_m32

   subroutine total_interest_f64(rate, nper, principal, res, err)
      real(c_double), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_double), intent(in) :: principal
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      code = c_total_interest(rate, int(nper, c_int32_t), principal, res, detail)
      call read_error(code, detail, err)
   end subroutine total_interest_f64

   subroutine total_interest_m64(rate, nper, principal, res, err, corr)
      type(rm_measured), intent(in) :: rate, principal
      integer, intent(in) :: nper
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'principal']
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'nper', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, principal%value]
      dev = [rate%std_dev, principal%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_total_interest_propagate(value, dev, cptr, int(nper, c_int32_t), out_v, out_s, &
          note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine total_interest_m64

   subroutine total_interest_f32(rate, nper, principal, res, err)
      real(c_float), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_float), intent(in) :: principal
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      code = c_total_interest_f32(rate, int(nper, c_int32_t), principal, res, detail)
      call read_error(code, detail, err)
   end subroutine total_interest_f32

   subroutine total_interest_m32(rate, nper, principal, res, err, corr)
      type(rm_measured_f32), intent(in) :: rate, principal
      integer, intent(in) :: nper
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'principal']
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'nper', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, principal%value]
      dev = [rate%std_dev, principal%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_total_interest_propagate_f32(value, dev, cptr, int(nper, c_int32_t), out_v, out_s, &
          note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine total_interest_m32

   subroutine total_paid_f64(rate, nper, principal, res, err)
      real(c_double), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_double), intent(in) :: principal
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      code = c_total_paid(rate, int(nper, c_int32_t), principal, res, detail)
      call read_error(code, detail, err)
   end subroutine total_paid_f64

   subroutine total_paid_m64(rate, nper, principal, res, err, corr)
      type(rm_measured), intent(in) :: rate, principal
      integer, intent(in) :: nper
      type(rm_measured_result), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_double), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_double) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_double), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'principal']
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'nper', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, principal%value]
      dev = [rate%std_dev, principal%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_total_paid_propagate(value, dev, cptr, int(nper, c_int32_t), out_v, out_s, note, &
          grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine total_paid_m64

   subroutine total_paid_f32(rate, nper, principal, res, err)
      real(c_float), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_float), intent(in) :: principal
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      code = c_total_paid_f32(rate, int(nper, c_int32_t), principal, res, detail)
      call read_error(code, detail, err)
   end subroutine total_paid_f32

   subroutine total_paid_m32(rate, nper, principal, res, err, corr)
      type(rm_measured_f32), intent(in) :: rate, principal
      integer, intent(in) :: nper
      type(rm_measured_result_f32), intent(out) :: res
      type(rm_error), intent(out) :: err
      real(c_float), intent(in), optional :: corr(:,:)
      type(rm_detail) :: detail
      integer(c_int32_t) :: code, note
      real(c_float) :: value(2), dev(2), grad(2), out_v, out_s
      real(c_float), target :: flat(4)
      type(c_ptr) :: cptr
      character(len=16), parameter :: names(2) = [character(len=16) :: 'rate', 'principal']
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 0, 'nper', &
            'must be 0 or more')
         return
      end if
      value = [rate%value, principal%value]
      dev = [rate%std_dev, principal%std_dev]
      call corr_pointer(corr, 2, flat, cptr, err)
      if (err%failed()) return
      code = c_total_paid_propagate_f32(value, dev, cptr, int(nper, c_int32_t), out_v, out_s, &
          note, grad, detail)
      call finish(code, detail, note, names, out_v, out_s, grad, err, res)
   end subroutine total_paid_m32

   subroutine npv_f64(rate, values, res, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: values(:)
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_npv(rate, values, int(size(values), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine npv_f64

   subroutine npv_f32(rate, values, res, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: values(:)
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_npv_f32(rate, values, int(size(values), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine npv_f32

   subroutine irr_f64(values, res, err)
      real(c_double), intent(in) :: values(:)
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_irr(values, int(size(values), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine irr_f64

   subroutine irr_f32(values, res, err)
      real(c_float), intent(in) :: values(:)
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_irr_f32(values, int(size(values), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine irr_f32

   subroutine mirr_f64(values, finance_rate, reinvest_rate, res, err)
      real(c_double), intent(in) :: values(:)
      real(c_double), intent(in) :: finance_rate
      real(c_double), intent(in) :: reinvest_rate
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_mirr(values, int(size(values), c_size_t), finance_rate, reinvest_rate, res, detail)
      call read_error(code, detail, err)
   end subroutine mirr_f64

   subroutine mirr_f32(values, finance_rate, reinvest_rate, res, err)
      real(c_float), intent(in) :: values(:)
      real(c_float), intent(in) :: finance_rate
      real(c_float), intent(in) :: reinvest_rate
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      code = c_mirr_f32(values, int(size(values), c_size_t), finance_rate, reinvest_rate, res, &
          detail)
      call read_error(code, detail, err)
   end subroutine mirr_f32

   subroutine add_f64(a, b, res, err)
      real(c_double), intent(in) :: a(:,:)
      real(c_double), intent(in) :: b(:,:)
      real(c_double), allocatable, intent(out) :: res(:,:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer :: stat
      if (any(shape(b) /= shape(a))) then
         call local_error(err, RM_LENGTH_MISMATCH, 3, 'b', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)*size(a,2)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      flat = 0
      code = c_add(int(size(a,1), c_size_t), int(size(a,2), c_size_t), by_rows(a), by_rows(b), &
          flat, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(a,2), size(a,1)]))
   end subroutine add_f64

   subroutine add_f32(a, b, res, err)
      real(c_float), intent(in) :: a(:,:)
      real(c_float), intent(in) :: b(:,:)
      real(c_float), allocatable, intent(out) :: res(:,:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer :: stat
      if (any(shape(b) /= shape(a))) then
         call local_error(err, RM_LENGTH_MISMATCH, 3, 'b', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)*size(a,2)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      flat = 0
      code = c_add_f32(int(size(a,1), c_size_t), int(size(a,2), c_size_t), by_rows(a), &
          by_rows(b), flat, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(a,2), size(a,1)]))
   end subroutine add_f32

   subroutine multiply_f64(a, b, res, err)
      real(c_double), intent(in) :: a(:,:)
      real(c_double), intent(in) :: b(:,:)
      real(c_double), allocatable, intent(out) :: res(:,:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer :: stat
      if (size(b,1) /= size(a,2)) then
         call local_error(err, RM_LENGTH_MISMATCH, 4, 'b', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)*size(b,2)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      flat = 0
      code = c_multiply(int(size(a,1), c_size_t), int(size(a,2), c_size_t), int(size(b,2), &
          c_size_t), by_rows(a), by_rows(b), flat, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(b,2), size(a,1)]))
   end subroutine multiply_f64

   subroutine multiply_f32(a, b, res, err)
      real(c_float), intent(in) :: a(:,:)
      real(c_float), intent(in) :: b(:,:)
      real(c_float), allocatable, intent(out) :: res(:,:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer :: stat
      if (size(b,1) /= size(a,2)) then
         call local_error(err, RM_LENGTH_MISMATCH, 4, 'b', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)*size(b,2)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      flat = 0
      code = c_multiply_f32(int(size(a,1), c_size_t), int(size(a,2), c_size_t), int(size(b,2), &
          c_size_t), by_rows(a), by_rows(b), flat, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(b,2), size(a,1)]))
   end subroutine multiply_f32

   subroutine power_f64(a, e, res, err)
      real(c_double), intent(in) :: a(:,:)
      integer, intent(in) :: e
      real(c_double), allocatable, intent(out) :: res(:,:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      if (e < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'e', &
            'must be 0 or more')
         return
      end if
      allocate(flat(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_power(int(size(a,1), c_size_t), by_rows(a), int(e, c_int32_t), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(a,1), size(a,1)]))
   end subroutine power_f64

   subroutine power_f32(a, e, res, err)
      real(c_float), intent(in) :: a(:,:)
      integer, intent(in) :: e
      real(c_float), allocatable, intent(out) :: res(:,:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      if (e < 0) then
         call local_error(err, RM_INVALID_INPUT, 2, 'e', &
            'must be 0 or more')
         return
      end if
      allocate(flat(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_power_f32(int(size(a,1), c_size_t), by_rows(a), int(e, c_int32_t), flat, work, &
          detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(a,1), size(a,1)]))
   end subroutine power_f32

   subroutine determinant_f64(a, res, err)
      real(c_double), intent(in) :: a(:,:)
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      res = 0
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(work(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      code = c_determinant(int(size(a,1), c_size_t), by_rows(a), work, res, detail)
      call read_error(code, detail, err)
   end subroutine determinant_f64

   subroutine determinant_f32(a, res, err)
      real(c_float), intent(in) :: a(:,:)
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      res = 0
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(work(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      code = c_determinant_f32(int(size(a,1), c_size_t), by_rows(a), work, res, detail)
      call read_error(code, detail, err)
   end subroutine determinant_f32

   subroutine solve_f64(a, b, res, err)
      real(c_double), intent(in) :: a(:,:)
      real(c_double), intent(in) :: b(:)
      real(c_double), allocatable, intent(out) :: res(:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      if (size(b) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'b', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_solve(int(size(a,1), c_size_t), by_rows(a), b, flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine solve_f64

   subroutine solve_f32(a, b, res, err)
      real(c_float), intent(in) :: a(:,:)
      real(c_float), intent(in) :: b(:)
      real(c_float), allocatable, intent(out) :: res(:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      if (size(b) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'b', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_solve_f32(int(size(a,1), c_size_t), by_rows(a), b, flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine solve_f32

   subroutine inverse_f64(a, res, err)
      real(c_double), intent(in) :: a(:,:)
      real(c_double), allocatable, intent(out) :: res(:,:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_inverse(int(size(a,1), c_size_t), by_rows(a), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(a,1), size(a,1)]))
   end subroutine inverse_f64

   subroutine inverse_f32(a, res, err)
      real(c_float), intent(in) :: a(:,:)
      real(c_float), allocatable, intent(out) :: res(:,:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(a,2) /= size(a,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'a', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(size(a,1)*size(a,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_inverse_f32(int(size(a,1), c_size_t), by_rows(a), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(a,1), size(a,1)]))
   end subroutine inverse_f32

   subroutine is_row_stochastic_f64(p, tol, res, err)
      real(c_double), intent(in) :: p(:,:)
      real(c_double), intent(in) :: tol
      logical, intent(out) :: res
      integer(c_int32_t) :: flag
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = .false.
      flag = 0
      if (size(p,2) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'p', &
            'the shape does not fit the other inputs')
         return
      end if
      code = c_is_row_stochastic(int(size(p,1), c_size_t), by_rows(p), tol, flag, detail)
      call read_error(code, detail, err)
      res = flag == 1
   end subroutine is_row_stochastic_f64

   subroutine is_row_stochastic_f32(p, tol, res, err)
      real(c_float), intent(in) :: p(:,:)
      real(c_float), intent(in) :: tol
      logical, intent(out) :: res
      integer(c_int32_t) :: flag
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = .false.
      flag = 0
      if (size(p,2) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'p', &
            'the shape does not fit the other inputs')
         return
      end if
      code = c_is_row_stochastic_f32(int(size(p,1), c_size_t), by_rows(p), tol, flag, detail)
      call read_error(code, detail, err)
      res = flag == 1
   end subroutine is_row_stochastic_f32

   subroutine distribution_after_f64(p, start, steps, res, err)
      real(c_double), intent(in) :: p(:,:)
      real(c_double), intent(in) :: start(:)
      integer, intent(in) :: steps
      real(c_double), allocatable, intent(out) :: res(:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(p,2) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'p', &
            'the shape does not fit the other inputs')
         return
      end if
      if (size(start) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'start', &
            'the shape does not fit the other inputs')
         return
      end if
      if (steps < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'steps', &
            'must be 0 or more')
         return
      end if
      allocate(flat(size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_distribution_after(int(size(p,1), c_size_t), by_rows(p), start, int(steps, &
          c_int32_t), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine distribution_after_f64

   subroutine distribution_after_f32(p, start, steps, res, err)
      real(c_float), intent(in) :: p(:,:)
      real(c_float), intent(in) :: start(:)
      integer, intent(in) :: steps
      real(c_float), allocatable, intent(out) :: res(:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(p,2) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'p', &
            'the shape does not fit the other inputs')
         return
      end if
      if (size(start) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'start', &
            'the shape does not fit the other inputs')
         return
      end if
      if (steps < 0) then
         call local_error(err, RM_INVALID_INPUT, 3, 'steps', &
            'must be 0 or more')
         return
      end if
      allocate(flat(size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_distribution_after_f32(int(size(p,1), c_size_t), by_rows(p), start, int(steps, &
          c_int32_t), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine distribution_after_f32

   subroutine stationary_distribution_f64(p, res, err)
      real(c_double), intent(in) :: p(:,:)
      real(c_double), allocatable, intent(out) :: res(:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(p,2) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'p', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(p,1)*size(p,1)+size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_stationary_distribution(int(size(p,1), c_size_t), by_rows(p), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine stationary_distribution_f64

   subroutine stationary_distribution_f32(p, res, err)
      real(c_float), intent(in) :: p(:,:)
      real(c_float), allocatable, intent(out) :: res(:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(p,2) /= size(p,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'p', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(p,1)*size(p,1)+size(p,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_stationary_distribution_f32(int(size(p,1), c_size_t), by_rows(p), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine stationary_distribution_f32

   subroutine fundamental_matrix_f64(q, res, err)
      real(c_double), intent(in) :: q(:,:)
      real(c_double), allocatable, intent(out) :: res(:,:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(q,2) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'q', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(q,1)*size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(q,1)*size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_fundamental_matrix(int(size(q,1), c_size_t), by_rows(q), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(q,1), size(q,1)]))
   end subroutine fundamental_matrix_f64

   subroutine fundamental_matrix_f32(q, res, err)
      real(c_float), intent(in) :: q(:,:)
      real(c_float), allocatable, intent(out) :: res(:,:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(q,2) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'q', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(q,1)*size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(q,1)*size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_fundamental_matrix_f32(int(size(q,1), c_size_t), by_rows(q), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(q,1), size(q,1)]))
   end subroutine fundamental_matrix_f32

   subroutine expected_steps_f64(q, res, err)
      real(c_double), intent(in) :: q(:,:)
      real(c_double), allocatable, intent(out) :: res(:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(q,2) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'q', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(q,1)*size(q,1)+size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_expected_steps(int(size(q,1), c_size_t), by_rows(q), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine expected_steps_f64

   subroutine expected_steps_f32(q, res, err)
      real(c_float), intent(in) :: q(:,:)
      real(c_float), allocatable, intent(out) :: res(:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(q,2) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'q', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(2*size(q,1)*size(q,1)+size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_expected_steps_f32(int(size(q,1), c_size_t), by_rows(q), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = flat
   end subroutine expected_steps_f32

   subroutine absorption_probabilities_f64(q, r, res, err)
      real(c_double), intent(in) :: q(:,:)
      real(c_double), intent(in) :: r(:,:)
      real(c_double), allocatable, intent(out) :: res(:,:)
      real(c_double), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_double), allocatable :: work(:)
      integer :: stat
      if (size(q,2) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'q', &
            'the shape does not fit the other inputs')
         return
      end if
      if (size(r,1) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 3, 'r', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(q,1)*size(r,2)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(3*size(q,1)*size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_absorption_probabilities(int(size(q,1), c_size_t), int(size(r,2), c_size_t), &
          by_rows(q), by_rows(r), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(r,2), size(q,1)]))
   end subroutine absorption_probabilities_f64

   subroutine absorption_probabilities_f32(q, r, res, err)
      real(c_float), intent(in) :: q(:,:)
      real(c_float), intent(in) :: r(:,:)
      real(c_float), allocatable, intent(out) :: res(:,:)
      real(c_float), allocatable :: flat(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      real(c_float), allocatable :: work(:)
      integer :: stat
      if (size(q,2) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'q', &
            'the shape does not fit the other inputs')
         return
      end if
      if (size(r,1) /= size(q,1)) then
         call local_error(err, RM_LENGTH_MISMATCH, 3, 'r', &
            'the shape does not fit the other inputs')
         return
      end if
      allocate(flat(size(q,1)*size(r,2)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      allocate(work(3*size(q,1)*size(q,1)), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      work = 0
      flat = 0
      code = c_absorption_probabilities_f32(int(size(q,1), c_size_t), int(size(r,2), c_size_t), &
          by_rows(q), by_rows(r), flat, work, detail)
      call read_error(code, detail, err)
      if (code == 0) res = transpose(reshape(flat, [size(r,2), size(q,1)]))
   end subroutine absorption_probabilities_f32

   subroutine schedule_f64(rate, nper, principal, res, err)
      real(c_double), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_double), intent(in) :: principal
      type(rm_period), allocatable, intent(out) :: res(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer :: stat
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      allocate(res(nper), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      code = c_schedule(rate, int(nper, c_int32_t), principal, res, detail)
      call read_error(code, detail, err)
      if (code /= 0) deallocate(res)
   end subroutine schedule_f64

   subroutine schedule_f32(rate, nper, principal, res, err)
      real(c_float), intent(in) :: rate
      integer, intent(in) :: nper
      real(c_float), intent(in) :: principal
      type(rm_period_f32), allocatable, intent(out) :: res(:)
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer :: stat
      if (nper < 0) then
         call local_error(err, RM_INVALID_INPUT, 1, 'nper', &
            'must be 0 or more')
         return
      end if
      allocate(res(nper), stat=stat)
      if (stat /= 0) then
         call local_error(err, RM_UNKNOWN_ERROR, -1, '', &
            'not enough memory')
         return
      end if
      code = c_schedule_f32(rate, int(nper, c_int32_t), principal, res, detail)
      call read_error(code, detail, err)
      if (code /= 0) deallocate(res)
   end subroutine schedule_f32

   subroutine npv_dated_f64(rate, amounts, times, res, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: amounts(:)
      real(c_double), intent(in) :: times(:)
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(times) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'times', &
            'must have as many values as the amounts')
         return
      end if
      code = c_npv_dated(rate, amounts, times, int(size(amounts), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine npv_dated_f64

   subroutine npv_dated_f32(rate, amounts, times, res, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: amounts(:)
      real(c_float), intent(in) :: times(:)
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(times) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'times', &
            'must have as many values as the amounts')
         return
      end if
      code = c_npv_dated_f32(rate, amounts, times, int(size(amounts), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine npv_dated_f32

   subroutine irr_dated_f64(amounts, times, res, err)
      real(c_double), intent(in) :: amounts(:)
      real(c_double), intent(in) :: times(:)
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(times) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'times', &
            'must have as many values as the amounts')
         return
      end if
      code = c_irr_dated(amounts, times, int(size(amounts), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine irr_dated_f64

   subroutine irr_dated_f32(amounts, times, res, err)
      real(c_float), intent(in) :: amounts(:)
      real(c_float), intent(in) :: times(:)
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(times) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'times', &
            'must have as many values as the amounts')
         return
      end if
      code = c_irr_dated_f32(amounts, times, int(size(amounts), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine irr_dated_f32

   subroutine xnpv_f64(rate, amounts, day_numbers, res, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xnpv(rate, amounts, day_numbers, int(size(amounts), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine xnpv_f64

   subroutine xnpv_f32(rate, amounts, day_numbers, res, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xnpv_f32(rate, amounts, day_numbers, int(size(amounts), c_size_t), res, detail)
      call read_error(code, detail, err)
   end subroutine xnpv_f32

   subroutine xnpv_with_f64(rate, amounts, day_numbers, year_days, res, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_double), intent(in) :: year_days
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xnpv_with(rate, amounts, day_numbers, int(size(amounts), c_size_t), year_days, &
          res, detail)
      call read_error(code, detail, err)
   end subroutine xnpv_with_f64

   subroutine xnpv_with_f32(rate, amounts, day_numbers, year_days, res, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_float), intent(in) :: year_days
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xnpv_with_f32(rate, amounts, day_numbers, int(size(amounts), c_size_t), year_days, &
          res, detail)
      call read_error(code, detail, err)
   end subroutine xnpv_with_f32

   subroutine xirr_f64(amounts, day_numbers, guess, res, err)
      real(c_double), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_double), intent(in) :: guess
      real(c_double), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xirr(amounts, day_numbers, int(size(amounts), c_size_t), guess, res, detail)
      call read_error(code, detail, err)
   end subroutine xirr_f64

   subroutine xirr_f32(amounts, day_numbers, guess, res, err)
      real(c_float), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_float), intent(in) :: guess
      real(c_float), intent(out) :: res
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      res = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xirr_f32(amounts, day_numbers, int(size(amounts), c_size_t), guess, res, detail)
      call read_error(code, detail, err)
   end subroutine xirr_f32

   subroutine xirr_all_f64(amounts, day_numbers, low, high, res, found, err)
      real(c_double), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_double), intent(in) :: low
      real(c_double), intent(in) :: high
      real(c_double), intent(inout) :: res(:)
      integer, intent(out) :: found
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer(c_size_t) :: found_c
      found = 0
      found_c = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xirr_all(amounts, day_numbers, int(size(amounts), c_size_t), low, high, res, &
          int(size(res), c_size_t), found_c, detail)
      call read_error(code, detail, err)
      found = int(found_c)
   end subroutine xirr_all_f64

   subroutine xirr_all_f32(amounts, day_numbers, low, high, res, found, err)
      real(c_float), intent(in) :: amounts(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_float), intent(in) :: low
      real(c_float), intent(in) :: high
      real(c_float), intent(inout) :: res(:)
      integer, intent(out) :: found
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      integer(c_size_t) :: found_c
      found = 0
      found_c = 0
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xirr_all_f32(amounts, day_numbers, int(size(amounts), c_size_t), low, high, res, &
          int(size(res), c_size_t), found_c, detail)
      call read_error(code, detail, err)
      found = int(found_c)
   end subroutine xirr_all_f32

   subroutine xnpv_u_f64(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, value, &
       std_dev, err)
      real(c_double), intent(in) :: rate
      real(c_double), intent(in) :: rate_std_dev
      real(c_double), intent(in) :: amounts(:)
      real(c_double), intent(in) :: amount_std_devs(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_double), intent(out) :: value
      real(c_double), intent(out) :: std_dev
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      value = 0
      std_dev = 0
      if (size(amount_std_devs) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'amount_std_devs', &
            'must have as many values as the amounts')
         return
      end if
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 3, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xnpv_u(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, &
          int(size(amounts), c_size_t), value, std_dev, detail)
      call read_error(code, detail, err)
   end subroutine xnpv_u_f64

   subroutine xnpv_u_f32(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, value, &
       std_dev, err)
      real(c_float), intent(in) :: rate
      real(c_float), intent(in) :: rate_std_dev
      real(c_float), intent(in) :: amounts(:)
      real(c_float), intent(in) :: amount_std_devs(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_float), intent(out) :: value
      real(c_float), intent(out) :: std_dev
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      value = 0
      std_dev = 0
      if (size(amount_std_devs) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 2, 'amount_std_devs', &
            'must have as many values as the amounts')
         return
      end if
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 3, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xnpv_u_f32(rate, rate_std_dev, amounts, amount_std_devs, day_numbers, &
          int(size(amounts), c_size_t), value, std_dev, detail)
      call read_error(code, detail, err)
   end subroutine xnpv_u_f32

   subroutine xirr_u_f64(amounts, amount_std_devs, day_numbers, guess, value, std_dev, err)
      real(c_double), intent(in) :: amounts(:)
      real(c_double), intent(in) :: amount_std_devs(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_double), intent(in) :: guess
      real(c_double), intent(out) :: value
      real(c_double), intent(out) :: std_dev
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      value = 0
      std_dev = 0
      if (size(amount_std_devs) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'amount_std_devs', &
            'must have as many values as the amounts')
         return
      end if
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xirr_u(amounts, amount_std_devs, day_numbers, int(size(amounts), c_size_t), guess, &
          value, std_dev, detail)
      call read_error(code, detail, err)
   end subroutine xirr_u_f64

   subroutine xirr_u_f32(amounts, amount_std_devs, day_numbers, guess, value, std_dev, err)
      real(c_float), intent(in) :: amounts(:)
      real(c_float), intent(in) :: amount_std_devs(:)
      integer(c_int64_t), intent(in) :: day_numbers(:)
      real(c_float), intent(in) :: guess
      real(c_float), intent(out) :: value
      real(c_float), intent(out) :: std_dev
      type(rm_error), intent(out) :: err
      type(rm_detail) :: detail
      integer(c_int32_t) :: code
      value = 0
      std_dev = 0
      if (size(amount_std_devs) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 0, 'amount_std_devs', &
            'must have as many values as the amounts')
         return
      end if
      if (size(day_numbers) /= size(amounts)) then
         call local_error(err, RM_LENGTH_MISMATCH, 1, 'day_numbers', &
            'must have as many values as the amounts')
         return
      end if
      code = c_xirr_u_f32(amounts, amount_std_devs, day_numbers, int(size(amounts), c_size_t), &
          guess, value, std_dev, detail)
      call read_error(code, detail, err)
   end subroutine xirr_u_f32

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

end module ricemath_finite_math
