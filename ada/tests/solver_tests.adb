with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Finite_Math.Solver;

package body Solver_Tests is

   use AUnit.Assertions;
   use Ricemath_Finite_Math;

   package S64 is new Ricemath_Finite_Math.Solver (Long_Float);
   package S32 is new Ricemath_Finite_Math.Solver (Float);

   Eps   : constant Long_Float := Long_Float'Epsilon;
   Calls : Natural := 0;
   Seen  : array (1 .. 12) of Long_Float := (others => 0.0);
   Bad   : Boolean := False;
   Const : Long_Float := 0.0;
   Nan   : Long_Float := 0.0;

   function Sqrt2_Residual (X : Long_Float) return Long_Float
   is (X * X - 2.0);

   function Double_Root (R : Long_Float) return Long_Float
   is (-100.0 + 230.0 / (1.0 + R) - 132.0 / ((1.0 + R) * (1.0 + R)));

   function Single_Root (R : Float) return Float
   is (-100.0 + 50.0 / (1.0 + R));

   function Positive_Bowl (R : Long_Float) return Long_Float
   is (1.0 + R * R);

   function Linear (R : Long_Float) return Long_Float
   is (R * 3.0);

   function Plateau (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      if Calls <= Seen'Last then
         Seen (Calls) := X;
      end if;
      return (if X < 4.0 then -1.0 else 0.0);
   end Plateau;

   function Fixed (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      Bad := Bad or else X /= 2.0 or else Calls > 1;
      return Const;
   end Fixed;

   function Never (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      return 0.0 * X;
   end Never;

   function Const_One_64 (R : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      Bad := Bad or else R <= -1.0 or else Calls > 100;
      return 1.0;
   end Const_One_64;

   function Const_One_32 (R : Float) return Float is
   begin
      Calls := Calls + 1;
      Bad := Bad or else R <= -1.0 or else Calls > 100;
      return 1.0;
   end Const_One_32;

   function Cubic (X : Long_Float) return Long_Float
   is ((X - 2.0) * (X - 2.0) * (X - 2.0));

   function Line_Minus_Two (X : Long_Float) return Long_Float
   is (X - 2.0);

   function Line_Plus_Two (X : Long_Float) return Long_Float
   is (X + 2.0);

   procedure Test_Simple (T : in out AUnit.Test_Cases.Test_Case'Class) is
      R : constant Long_Float :=
        S64.Refine (Sqrt2_Residual'Access, 1.0, 2.0, -1.0, 2.0);
   begin
      Assert (abs (R - 1.41421356237309505) <= 4.0 * Eps, "sqrt 2");
   end Test_Simple;

   procedure Test_Nearest (T : in out AUnit.Test_Cases.Test_Case'Class) is
      A : constant S64.Root_Result := S64.Nearest_Root (Double_Root'Access);
      B : constant S32.Root_Result := S32.Nearest_Root (Single_Root'Access);
   begin
      Assert (A.Err.Kind = Ok and then abs (A.Value - 0.1) <= 1.0e-14, "f64");
      Assert (B.Err.Kind = Ok and then abs (B.Value + 0.5) <= 1.0e-6, "f32");
   end Test_Nearest;

   procedure Test_No_Solution (T : in out AUnit.Test_Cases.Test_Case'Class) is
      A : constant S64.Root_Result := S64.Nearest_Root (Positive_Bowl'Access);
      B : constant S64.Root_Result := S64.Nearest_Root (Linear'Access);
   begin
      Assert (A.Err.Kind = No_Solution, "no sign change");
      Assert
        (Message (A.Err)
         = "no solution: the equation has no sign change on the search grid",
         "text");
      Assert (B.Err.Kind = Ok and then B.Value = 0.0, "zero at the origin");
   end Test_No_Solution;

   procedure Test_Trace (T : in out AUnit.Test_Cases.Test_Case'Class) is
      R : Long_Float;
   begin
      Calls := 0;
      R := S64.Refine (Plateau'Access, 1.0, 5.0, -1.0, 3.0);
      Assert (R = 253.0 / 56.0, "result");
      Assert (Calls = 4, "four calls");
      Assert
        (Seen (1) = 2.0
         and then Seen (2) = 11.0 / 4.0
         and then Seen (3) = 31.0 / 8.0
         and then Seen (4) = 253.0 / 56.0,
         "trace");
   end Test_Trace;

   procedure Test_Nan_And_Zero (T : in out AUnit.Test_Cases.Test_Case'Class) is
      R     : Long_Float;
      Found : Boolean;
   begin
      Nan := Fixture_Reader.Parse_Float ("NaN", Found);
      Assert (Found, "NaN parsed");
      for Pass in 1 .. 2 loop
         Calls := 0;
         Bad := False;
         Const := (if Pass = 1 then Nan else 0.0);
         R := S64.Refine (Fixed'Access, 1.0, 5.0, -1.0, 3.0);
         Assert (R = 2.0 and then Calls = 1 and then not Bad, "stops at 2");
      end loop;
   end Test_Nan_And_Zero;

   procedure Test_Tolerance (T : in out AUnit.Test_Cases.Test_Case'Class) is
      A, B, R : Long_Float;
      Fa      : constant array (1 .. 4) of Long_Float :=
        (-1.0, -2.0, 0.0, -1.0);
      Fb      : constant array (1 .. 4) of Long_Float := (1.0, 1.0, 1.0, 0.0);
   begin
      for Pair in 1 .. 2 loop
         A := (if Pair = 1 then 1.0 - 4.0 * Eps else -1.0);
         B := (if Pair = 1 then 1.0 else -1.0 + 4.0 * Eps);
         for K in Fa'Range loop
            Calls := 0;
            R := S64.Refine (Never'Access, A, B, Fa (K), Fb (K));
            Assert (Calls = 0, "no evaluation");
            Assert (R = (if abs Fa (K) <= abs Fb (K) then A else B), "end");
         end loop;
      end loop;
   end Test_Tolerance;

   procedure Test_Exact (T : in out AUnit.Test_Cases.Test_Case'Class) is
   begin
      Assert
        (S64.Refine (Line_Minus_Two'Access, 1.0, 4.0, -1.0, 2.0) = 2.0,
         "line");
      Assert
        (S64.Refine (Line_Plus_Two'Access, -4.0, 2.0, -2.0, 4.0) = -2.0,
         "line, root inside");
      Assert (S64.Refine (Cubic'Access, 1.0, 3.0, -1.0, 1.0) = 2.0, "cubic");
   end Test_Exact;

   procedure Test_Pick (T : in out AUnit.Test_Cases.Test_Case'Class) is
   begin
      Assert (S64.Pick (False, 0.0, -2.0) = -2.0, "none");
      Assert (S64.Pick (True, 2.0, -1.0) = -1.0, "smaller candidate");
      Assert (S64.Pick (True, -1.0, 2.0) = -1.0, "smaller best");
      Assert (S64.Pick (True, 1.0, -1.0) = 1.0, "tie keeps the first");
   end Test_Pick;

   procedure Test_Grid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      A : S64.Root_Result;
      B : S32.Root_Result;
   begin
      Calls := 0;
      Bad := False;
      A := S64.Nearest_Root (Const_One_64'Access);
      Assert (A.Err.Kind = No_Solution and then not Bad, "f64 no solution");
      Assert (Calls = 1 + 44 + 48, "f64 grid size");
      Calls := 0;
      B := S32.Nearest_Root (Const_One_32'Access);
      Assert (B.Err.Kind = No_Solution and then not Bad, "f32 no solution");
      Assert (Calls = 1 + 44 + 44, "f32 grid size");
   end Test_Grid;

   overriding
   procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Simple'Access, "refine simple root");
      Register_Routine (T, Test_Nearest'Access, "nearest root, both types");
      Register_Routine (T, Test_No_Solution'Access, "no solution and zero");
      Register_Routine (T, Test_Trace'Access, "Illinois and third step trace");
      Register_Routine (T, Test_Nan_And_Zero'Access, "NaN and zero stop");
      Register_Routine (T, Test_Tolerance'Access, "tolerance and ties");
      Register_Routine (T, Test_Exact'Access, "exact roots");
      Register_Routine (T, Test_Pick'Access, "pick");
      Register_Routine (T, Test_Grid'Access, "grid size, both types");
   end Register_Tests;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String
   is (AUnit.Format ("Solver"));

end Solver_Tests;
