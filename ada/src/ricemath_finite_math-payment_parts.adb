with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;
with Ricemath_Finite_Math.Tvm;

package body Ricemath_Finite_Math.Payment_Parts is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);
   package Timing is new Ricemath_Finite_Math.Types (Real);
   package Plain_Tvm is new Ricemath_Finite_Math.Tvm (Real);
   use Roots;
   use Timing;
   function Input_Error
     (Rate : Real; Per : Count; Nper, Pv, Fv : Real) return Error is
   begin
      return
        Rate_Check ("rate", Rate)
        and Term_Check (Nper, True)
        and Finite_Check ("pv", Pv)
        and Finite_Check ("fv", Fv)
        and Count_Check ("per", Per)
        and (if Long_Float (Per) > Long_Float (Nper)
             then Invalid_Input_Error ("per", "must not exceed nper")
             else (Kind => Ok));
   end Input_Error;
   --  The level payment, with the checks already done by the caller.
   function Payment
     (Rate, Nper, Pv, Fv : Real; W : When_Kind) return Scalar_Result
   is
      C : Real;
      X : Real;
   begin
      if Rate = 0.0 then
         return Checked (-(Fv + Pv) / Nper);
      end if;
      C := 1.0 + Rate * Factor (W);
      X := Nper * Log_One_Plus (Rate);
      if X = 0.0 then
         return Checked (-(Fv + Pv) / (C * Nper));
      elsif X > 0.0 then
         return
           Checked (-(Fv * Math.Exp (-X) + Pv) * Rate / (C * (-Expm1 (-X))));
      else
         return Checked (-(Fv + Pv * Math.Exp (X)) * Rate / (C * Expm1 (X)));
      end if;
   end Payment;
   function Ipmt
     (Rate : Real; Per : Numbers.Count; Nper, Pv, Fv : Real; W : When_Kind)
      return Scalar_Result
   is
      E                                                              :
        constant Error := Input_Error (Rate, Per, Nper, Pv, Fv);
      Log_Rate, X, S, Before, Denominator, Present, Future, Interest : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      elsif Rate = 0.0 or else (W = Begin_Of_Period and then Per = 1) then
         return Checked (0.0);
      end if;
      Log_Rate := Log_One_Plus (Rate);
      X := Nper * Log_Rate;
      Before := Real (Per - 1);
      S := Before * Log_Rate;
      --  Eliminate the payment before the balance: the ratios are
      --  (g**n-g**(per-1))/(g**n-1) and (g**(per-1)-1)/(g**n-1).
      if Rate > 0.0 then
         Denominator := -Expm1 (-X);
         Present := -Expm1 ((Before - Nper) * Log_Rate) / Denominator;
         Future :=
           Math.Exp ((Before - Nper) * Log_Rate) * (-Expm1 (-S)) / Denominator;
      else
         Denominator := Expm1 (X);
         Present :=
           Math.Exp (S) * Expm1 ((Nper - Before) * Log_Rate) / Denominator;
         Future := Expm1 (S) / Denominator;
      end if;
      Interest := Rate * (Fv * Future - Pv * Present);
      return
        Checked
          (if W = Begin_Of_Period then Interest / (1.0 + Rate) else Interest);
   end Ipmt;
   --  Rate < 0 and 1+Rate exact: integer powers of 1+Rate, no log/exp trip.
   function Exact_Principal
     (Rate, Pv, Fv, X : Real; Per : Count; W : When_Kind) return Scalar_Result
   is
      Base      : Real := 1.0 + Rate;
      Exponent  : Count := Per - 1;
      Growth    : Real := 1.0;
      Initial   : Real;
      Principal : Real;
   begin
      while Exponent /= 0 loop
         if Exponent mod 2 /= 0 then
            Growth := Growth * Base;
         end if;
         Exponent := Exponent / 2;
         if Exponent /= 0 then
            Base := Base * Base;
         end if;
      end loop;
      --  Divide the rate first so tiny amounts meet no tiny rate product.
      Initial := Rate / Expm1 (X);
      Principal := (-Pv * Initial) * Growth - (Fv * Initial) * Growth;
      return
        Checked
          (if W = Begin_Of_Period
           then Principal / (1.0 + Rate)
           else Principal);
   end Exact_Principal;
   function Ppmt
     (Rate : Real; Per : Numbers.Count; Nper, Pv, Fv : Real; W : When_Kind)
      return Scalar_Result
   is
      E                                   : constant Error :=
        Input_Error (Rate, Per, Nper, Pv, Fv);
      Log_Rate, X, Factor_Part, Principal : Real;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      elsif Rate = 0.0 or else (W = Begin_Of_Period and then Per = 1) then
         return Payment (Rate, Nper, Pv, Fv, W);
      end if;
      Log_Rate := Log_One_Plus (Rate);
      X := Nper * Log_Rate;
      if Rate > 0.0 then
         Factor_Part :=
           Rate
           * Math.Exp ((Real (Per - 1) - Nper) * Log_Rate)
           / (-Expm1 (-X));
      elsif (1.0 + Rate) - 1.0 = Rate then
         return Exact_Principal (Rate, Pv, Fv, X, Per, W);
      else
         Factor_Part :=
           Rate * Math.Exp (Real (Per - 1) * Log_Rate) / Expm1 (X);
      end if;
      Principal := -Pv * Factor_Part - Fv * Factor_Part;
      return
        Checked
          (if W = Begin_Of_Period
           then Principal / (1.0 + Rate)
           else Principal);
   end Ppmt;
   Inf : constant Real := Real'Last;
   function Zero_Corner (X : Measured) return String
   is (if X.Std_Dev > 0.0 and then abs X.Value <= 2.0 * X.Std_Dev
       then "rate"
       else "");
   --  Gradient of the interest part (Interest true) or the principal part.
   function Parts_Grad
     (Rate, Nper, Pv, Fv : Measured;
      Per                : Numbers.Count;
      W                  : When_Kind;
      Interest           : Boolean) return Meas.Real_Array
   is
      Pay       : constant Plain_Tvm.Meas.Gradient_Array :=
        Plain_Tvm.Pmt
          ((Rate.Value, 0.0),
           (Nper.Value, 0.0),
           (Pv.Value, 0.0),
           (Fv.Value, 0.0),
           W)
          .Grad;
      R         : constant Real := Rate.Value;
      N         : constant Real := Nper.Value;
      Wf        : constant Real := Timing.Factor (W);
      K         : constant Real := Real (Per - 1);
      B         : constant Meas.Series := Meas.Accumulation (R, N);
      C         : constant Real := 1.0 + R * Wf;
      F         : constant Real := Math.Exp (K * Log_One_Plus (R)) / B.Sum;
      F_R       : constant Real := F * (K / (1.0 + R) - B.D_Rate / B.Sum);
      S         : constant Real := Pv.Value + Fv.Value;
      Principal : constant Meas.Real_Array (1 .. 4) :=
        [-S * (F_R * C - F * Wf) / (C * C),
         S * F * B.D_Nper / (C * B.Sum),
         -F / C,
         -F / C];
      Out_G     : Meas.Real_Array (1 .. 4);
   begin
      if W = Begin_Of_Period and then Per = 1 then
         --  The plain call: no interest yet, the whole payment is principal.
         return
           (if Interest
            then [0.0, 0.0, 0.0, 0.0]
            else [Pay (1), Pay (2), Pay (3), Pay (4)]);
      elsif not Interest then
         return Principal;
      end if;
      for I in 1 .. 4 loop
         Out_G (I) := Pay (I) - Principal (I);
      end loop;
      return Out_G;
   end Parts_Grad;
   function Parts
     (Rate, Nper, Pv, Fv : Measured;
      Per                : Numbers.Count;
      W                  : When_Kind;
      Corr               : Correlation;
      Interest           : Boolean) return Measured_Result
   is
      Plain : constant Scalar_Result :=
        (if Interest
         then Ipmt (Rate.Value, Per, Nper.Value, Pv.Value, Fv.Value, W)
         else Ppmt (Rate.Value, Per, Nper.Value, Pv.Value, Fv.Value, W));
      G     : Meas.Real_Array (1 .. 4) := [others => 0.0];
   begin
      if Plain.Err.Kind = Ok then
         G := Parts_Grad (Rate, Nper, Pv, Fv, Per, W, Interest);
      end if;
      return
        Meas.Propagate
          ("rate,nper,pv,fv",
           [Rate, Nper, Pv, Fv],
           [-1.0, Real (Per), -Inf, -Inf],
           [Inf, Inf, Inf, Inf],
           Plain.Value,
           Plain.Err,
           G,
           Corr,
           [True, False, False, False],
           Zero_Corner (Rate));
   end Parts;
   function Ipmt
     (Rate         : Measured;
      Per          : Numbers.Count;
      Nper, Pv, Fv : Measured;
      W            : When_Kind;
      Corr         : Correlation := Meas.No_Correlation) return Measured_Result
   is (Parts (Rate, Nper, Pv, Fv, Per, W, Corr, True));
   function Ppmt
     (Rate         : Measured;
      Per          : Numbers.Count;
      Nper, Pv, Fv : Measured;
      W            : When_Kind;
      Corr         : Correlation := Meas.No_Correlation) return Measured_Result
   is (Parts (Rate, Nper, Pv, Fv, Per, W, Corr, False));
end Ricemath_Finite_Math.Payment_Parts;
