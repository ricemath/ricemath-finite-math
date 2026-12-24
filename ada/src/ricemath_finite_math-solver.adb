with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Finite_Math.Solver
  with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
is

   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   U0        : constant Long_Float := 1.0e-3;
   Growth    : constant Long_Float := 1.25;
   U_Max_Pos : constant Long_Float := 14.0;
   U_Max_Neg : constant Long_Float := 40.0;
   No_Sign   : constant String :=
     "the equation has no sign change on the search grid";

   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);

   function Is_Nan (X : Real) return Boolean
   is (not (X >= Real'First or else X <= Real'Last));

   function Expm1 (X : Real) return Real is
      U : constant Real := Elementary.Exp (X);
   begin
      if U = 1.0 then
         return X;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      elsif not Finite (U) then
         return U;
      end if;
      return (U - 1.0) * X / Elementary.Log (U);
   end Expm1;

   function Pick (Have_Best : Boolean; Best, R : Real) return Real
   is (if Have_Best and then abs Best <= abs R then Best else R);

   function Refine (F : Residual; Lo, Hi, F_Lo, F_Hi : Real) return Real is
      Half          : constant Real := 0.5;
      A             : Real := Lo;
      B             : Real := Hi;
      Fa            : Real := F_Lo;
      Fb            : Real := F_Hi;
      Side          : Integer := 0;
      Last          : Real := B - A;
      Big, Mid, Sec : Real;
      X, Fx         : Real;
   begin
      for Step in 1 .. 4000 loop
         Big := (if abs A > abs B then abs A else abs B);
         exit when B - A <= 4.0 * Real'Model_Epsilon * Big;
         Mid := A + (B - A) * Half;
         exit when Mid <= A or else Mid >= B;
         Sec := (A * Fb - B * Fa) / (Fb - Fa);
         X := (if Sec > A and then Sec < B then Sec else Mid);
         if Step mod 3 = 0 then
            if B - A > Last * Half then
               X := Mid;
            end if;
            Last := B - A;
         end if;
         Fx := F (X);
         if Fx = 0.0 or else Is_Nan (Fx) then
            return X;
         end if;
         if (Fx < 0.0) = (Fa < 0.0) then
            A := X;
            Fa := Fx;
            if Side = -1 then
               Fb := Fb * Half;
            end if;
            Side := -1;
         else
            B := X;
            Fb := Fx;
            if Side = 1 then
               Fa := Fa * Half;
            end if;
            Side := 1;
         end if;
      end loop;
      return (if abs Fa <= abs Fb then A else B);
   end Refine;

   procedure Search_Side
     (F         : Residual;
      Positive  : Boolean;
      F0        : Real;
      Have_Best : in out Boolean;
      Best      : in out Real)
   is
      Sign   : constant Long_Float := (if Positive then 1.0 else -1.0);
      Limit  : constant Long_Float :=
        (if Positive then U_Max_Pos else U_Max_Neg);
      R_Prev : Real := 0.0;
      F_Prev : Real := F0;
      U      : Long_Float := U0;
      R, Fr  : Real;
   begin
      while U <= Limit * Growth loop
         R := Expm1 (Real (Sign * Long_Float'Min (U, Limit)));
         exit when R <= -1.0;
         Fr := F (R);
         if Fr = 0.0 then
            Best := Pick (Have_Best, Best, R);
            Have_Best := True;
            exit;
         end if;
         if Finite (Fr)
           and then Finite (F_Prev)
           and then (Fr < 0.0) /= (F_Prev < 0.0)
         then
            Best :=
              Pick
                (Have_Best,
                 Best,
                 (if R_Prev < R
                  then Refine (F, R_Prev, R, F_Prev, Fr)
                  else Refine (F, R, R_Prev, Fr, F_Prev)));
            Have_Best := True;
            exit;
         end if;
         exit when U >= Limit;
         R_Prev := R;
         F_Prev := Fr;
         U := U * Growth;
      end loop;
   end Search_Side;

   function Nearest_Root (F : Residual) return Root_Result is
      F0        : constant Real := F (0.0);
      Have_Best : Boolean := False;
      Best      : Real := 0.0;
   begin
      if F0 = 0.0 then
         return (Value => 0.0, Err => (Kind => Ok));
      end if;
      Search_Side (F, True, F0, Have_Best, Best);
      Search_Side (F, False, F0, Have_Best, Best);
      if Have_Best then
         return (Value => Best, Err => (Kind => Ok));
      end if;
      return (Value => 0.0, Err => No_Solution_Error (No_Sign));
   end Nearest_Root;

end Ricemath_Finite_Math.Solver;
