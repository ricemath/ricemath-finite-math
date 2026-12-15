with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Cash_Flows is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   use Roots;
   function Values_Check (Values : Vector; Least : Positive) return Error
   is (if Values'Length < Least
       then Invalid_Input_Error ("values", "has too few values")
       elsif (for some V of Values => not Finite (V))
       then Invalid_Input_Error ("values", "must hold only finite values")
       else (Kind => Ok));
   function Signs (Values : Vector) return Error
   is (if (for some V of Values => V > 0.0)
         and then (for some V of Values => V < 0.0)
       then (Kind => Ok)
       else
         No_Solution_Error
           ("cash flows must contain both positive and negative values"));
   function Npv (Rate : Real; Values : Vector) return Scalar_Result is
      E             : constant Error :=
        Rate_Check ("rate", Rate) and Values_Check (Values, 1);
      L, T, N, S, C : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      L := Log_One_Plus (Rate);
      for I in Values'Range loop
         if Values (I) /= 0.0 then
            T :=
              Values (I)
              * Math.Exp (-Real (Long_Float (I - Values'First)) * L);
            N := S + T;
            C := C + (if abs S >= abs T then (S - N) + T else (T - N) + S);
            S := N;
         end if;
      end loop;
      return Checked (S + C);
   end Npv;
   function Irr (Values : Vector) return Scalar_Result is
      E : constant Error := Values_Check (Values, 2) and Signs (Values);
      function Residual (Rate : Real) return Real is
         R    : constant Scalar_Result := Npv (Rate, Values);
         Zero : constant Real := Rate - Rate;
      begin
         return (if R.Err.Kind = Ok then R.Value else Zero / Zero);
      end Residual;
      R : Roots.Root_Result;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      R := Nearest_Root (Residual'Unrestricted_Access);
      return
        (if R.Err.Kind = Ok
         then Checked (R.Value)
         else
           (0.0,
            No_Solution_Error
              ("the cash flows have no root on the search grid")));
   end Irr;
   function Mirr
     (Values : Vector; Finance_Rate, Reinvest_Rate : Real) return Scalar_Result
   is
      E         : constant Error :=
        Values_Check (Values, 2)
        and Rate_Check ("finance_rate", Finance_Rate)
        and Rate_Check ("reinvest_rate", Reinvest_Rate)
        and Signs (Values);
      Lf, Lr, T : Real;
      P, N      : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Lf := Log_One_Plus (Finance_Rate);
      Lr := Log_One_Plus (Reinvest_Rate);
      for I in Values'Range loop
         T := Real (Long_Float (I - Values'First));
         if Values (I) > 0.0 then
            P := P + Values (I) * Math.Exp (-T * Lr);
         elsif Values (I) < 0.0 then
            N := N - Values (I) * Math.Exp (-T * Lf);
         end if;
      end loop;
      return
        Checked
          (Expm1
             ((Log (P) - Log (N))
              / Real (Long_Float (Values'Length - 1))
              + Lr));
   end Mirr;
end Ricemath_Finite_Math.Cash_Flows;
