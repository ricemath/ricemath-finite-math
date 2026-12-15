with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Cash_Flows is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   function Values_Check (Values : Vector; Least : Positive) return Error is
   begin
      if Values'Length < Least then
         return Invalid_Input_Error ("values", "has too few values");
      end if;
      for V of Values loop
         if not Finite (V) then
            return
              Invalid_Input_Error ("values", "must hold only finite values");
         end if;
      end loop;
      return (Kind => Ok);
   end Values_Check;
   function Signs (Values : Vector) return Error is
      Positive_Found, Negative_Found : Boolean := False;
   begin
      for V of Values loop
         Positive_Found := Positive_Found or V > 0.0;
         Negative_Found := Negative_Found or V < 0.0;
      end loop;
      return
        (if Positive_Found and Negative_Found
         then (Kind => Ok)
         else
           No_Solution_Error
             ("cash flows must contain both positive and negative values"));
   end Signs;
   function Npv (Rate : Real; Values : Vector) return Scalar_Result is
      E                                     : Error :=
        Rate_Check ("rate", Rate);
      Log_Rate, Term, Next, Sum, Correction : Real := 0.0;
   begin
      if E.Kind = Ok then
         E := Values_Check (Values, 1);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Log_Rate := Log_One_Plus (Rate);
      for I in Values'Range loop
         if Values (I) /= 0.0 then
            Term :=
              Values (I)
              * Math.Exp (-Real (Long_Float (I - Values'First)) * Log_Rate);
            Next := Sum + Term;
            Correction :=
              Correction
              + (if abs Sum >= abs Term
                 then (Sum - Next) + Term
                 else (Term - Next) + Sum);
            Sum := Next;
         end if;
      end loop;
      return Checked (Sum + Correction);
   end Npv;
   function Irr (Values : Vector) return Scalar_Result is
      E : Error := Values_Check (Values, 2);
      function Residual (Rate : Real) return Real is
         R    : constant Scalar_Result := Npv (Rate, Values);
         Zero : constant Real := Rate - Rate;
      begin
         return (if R.Err.Kind = Ok then R.Value else Zero / Zero);
      end Residual;
      R : Roots.Root_Result;
   begin
      if E.Kind = Ok then
         E := Signs (Values);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      R := Roots.Nearest_Root (Residual'Unrestricted_Access);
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
      E                               : Error := Values_Check (Values, 2);
      Finance_Log, Reinvest_Log, Time : Real;
      Positive_Sum, Negative_Sum      : Real := 0.0;
   begin
      if E.Kind = Ok then
         E := Rate_Check ("finance_rate", Finance_Rate);
      end if;
      if E.Kind = Ok then
         E := Rate_Check ("reinvest_rate", Reinvest_Rate);
      end if;
      if E.Kind = Ok then
         E := Signs (Values);
      end if;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      Finance_Log := Log_One_Plus (Finance_Rate);
      Reinvest_Log := Log_One_Plus (Reinvest_Rate);
      for I in Values'Range loop
         Time := Real (Long_Float (I - Values'First));
         if Values (I) > 0.0 then
            Positive_Sum :=
              Positive_Sum + Values (I) * Math.Exp (-Time * Reinvest_Log);
         elsif Values (I) < 0.0 then
            Negative_Sum :=
              Negative_Sum - Values (I) * Math.Exp (-Time * Finance_Log);
         end if;
      end loop;
      return
        Checked
          (Roots.Expm1
             ((Math.Log (Positive_Sum) - Math.Log (Negative_Sum))
              / Real (Long_Float (Values'Length - 1))
              + Reinvest_Log));
   end Mirr;
end Ricemath_Finite_Math.Cash_Flows;
