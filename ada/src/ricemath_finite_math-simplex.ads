with Ada.Numerics.Big_Numbers.Big_Integers;

package Ricemath_Finite_Math.Simplex
  with SPARK_Mode => Off  --  Big integers are outside SPARK.
is
   --  Exact linear programming: max or min c'x with a*x (<=, >=, =) b,
   --  x >= 0.
   --  A port of the Rust module simplex. A fraction part above 127 bits is
   --  No_Value, as the 128-bit integers of the Rust crate overflow.

   Max_Dim : constant := 64;

   type Frac is private;
   --  A fraction in lowest terms with a positive denominator. Default is 0.

   Zero : constant Frac;
   One  : constant Frac;

   type Frac_Vector is array (Natural range <>) of Frac;
   type Relation is (Less_Equal, Greater_Equal, Equal);
   type Relation_Vector is array (Natural range <>) of Relation;
   type Sense is (Maximize, Minimize);
   type Lp_Status is (Optimal, Infeasible, Unbounded);

   procedure Make
     (Num, Den : Long_Long_Integer; F : out Frac; Err : out Error);
   --  Invalid_Input "den" when Den is 0.

   function From_Int (N : Long_Long_Integer) return Frac;

   procedure From_Float (X : Long_Float; F : out Frac; Err : out Error);
   --  Exact value of X. Invalid_Input "x" for NaN or infinity; No_Value when
   --  the value needs more than 127 bits.

   function To_Float (F : Frac) return Long_Float;
   function Image (F : Frac) return String;
   --  "p/q", or "p" when the denominator is 1.
   function Compare (A, B : Frac) return Integer;
   --  -1, 0 or 1.
   function Sign (F : Frac) return Integer;
   function Add_Exact (A, B : Frac) return Frac;
   function Mul_Exact (A, B : Frac) return Frac;
   --  Exact sum and product. Constraint_Error above 127 bits.

   type Result_Array is array (0 .. Max_Dim - 1) of Frac;
   type Basis_Array is array (0 .. Max_Dim - 1) of Natural;

   type Lp_Result is record
      Status             : Lp_Status := Infeasible;
      N, M               : Natural := 0;
      X                  : Result_Array;
      Objective          : Frac;
      Slack              : Result_Array;
      Dual               : Result_Array;
      Reduced_Cost       : Result_Array;
      Basis              : Basis_Array := [others => 0];
      Pivots             : Natural := 0;
      Alternative_Optima : Boolean := False;
   end record;
   --  X and Reduced_Cost have N valid entries; Slack, Dual and Basis have M.
   --  For Infeasible and Unbounded only Status and Pivots are meaningful.

   type Tableau (M, Last : Natural) is limited private;
   function Rows (T : Tableau) return Natural;
   function Cols (T : Tableau) return Natural;
   function Phase (T : Tableau) return Positive;
   function Cell (T : Tableau; I, J : Natural) return Frac;
   --  0 <= I <= Rows (the last row is the cost row), 0 <= J <= Cols.
   function Basic (T : Tableau; I : Natural) return Natural;

   No_Index : constant := -1;
   type Step_Callback is
     access procedure (T : Tableau; Entering, Leaving : Integer);
   --  Entering and Leaving are indexes, or No_Index. The last call has both
   --  No_Index. The callback must not raise an exception.

   procedure Solve
     (Kind      : Sense;
      C, A      : Frac_Vector;
      Relations : Relation_Vector;
      B         : Frac_Vector;
      Result    : out Lp_Result;
      Err       : out Error;
      On_Step   : Step_Callback := null);
   --  n = C'Length and m = B'Length, 1 to 64. A is row-major with m*n entries.
   --  Invalid_Input "c" or "b"; Length_Mismatch "a" or "relations";
   --  No_Value on
   --  overflow or after 200000 pivots.

private
   package Big renames Ada.Numerics.Big_Numbers.Big_Integers;

   type Frac is record
      Num : Big.Big_Integer := Big.To_Big_Integer (0);
      Den : Big.Big_Integer := Big.To_Big_Integer (1);
   end record;

   Zero : constant Frac := (others => <>);
   One  : constant Frac :=
     (Num => Big.To_Big_Integer (1), Den => Big.To_Big_Integer (1));

   type Matrix is array (Natural range <>, Natural range <>) of Frac;
   type Int_Vector is array (Natural range <>) of Natural;

   type Tableau (M, Last : Natural) is limited record
      Ph    : Positive := 1;
      Cells : Matrix (0 .. M, 0 .. Last);
      Bas   : Int_Vector (0 .. M);
   end record;
end Ricemath_Finite_Math.Simplex;
