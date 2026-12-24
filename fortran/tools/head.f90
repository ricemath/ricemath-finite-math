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
!@PUBLIC

!@GENERICS

   interface
!@INTERFACES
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

!@PROCEDURES

end module ricemath_finite_math
