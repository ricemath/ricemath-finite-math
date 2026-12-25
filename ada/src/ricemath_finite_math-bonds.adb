with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Bonds is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Roots is new Ricemath_Finite_Math.Solver (Real);

   function Check_Bond (B : Bond) return Error
   is (Bound_Check ("face", B.Face, True)
       and Bound_Check ("coupon_rate", B.Coupon_Rate)
       and Bound_Check ("redemption", B.Redemption)
       and Count_Check ("frequency", B.Frequency)
       and Count_Check ("periods", B.Periods)
       and (if B.Next_Coupon_Fraction > 0.0
              and then B.Next_Coupon_Fraction <= 1.0
            then (Kind => Ok)
            else
              Invalid_Input_Error
                ("next_coupon_fraction", "must be in (0, 1]")));

   --  The rate of one period, or an error for the yield.
   procedure Period_Rate (B : Bond; Y : Real; I : out Real; E : out Error) is
   begin
      I := 0.0;
      E := (Kind => Ok);
      if not Finite (Y) then
         E := Invalid_Input_Error ("yield", "must be finite");
         return;
      end if;
      I := Y / Real (B.Frequency);
      if I <= -1.0 then
         E := Invalid_Input_Error ("yield", "must be greater than -frequency");
      end if;
   end Period_Rate;

   function G (Z : Real) return Real
   is (if Z = 0.0 then 1.0 else Roots.Expm1 (Z) / Z);

   K_Series : constant array (1 .. 10) of Real :=
     [0.083_333_333_333_333_33,
      -0.001_388_888_888_888_889,
      3.306_878_306_878_307e-5,
      -8.267_195_767_195_768e-7,
      2.087_675_698_786_81e-8,
      -5.284_190_138_687_493e-10,
      1.338_253_653_068_467_9e-11,
      -3.389_680_296_322_582_7e-13,
      8.586_062_056_277_845e-15,
      -2.174_868_698_558_062e-16];

   --  h(z) = 1/expm1(z) - 1/z and k(z) = (h(z) + 1/2) / z.
   procedure HK (Z : Real; H, K : out Real) is
   begin
      if abs Z < 1.0 then
         declare
            Z2 : constant Real := Z * Z;
         begin
            K := 0.0;
            for J in reverse K_Series'Range loop
               K := K * Z2 + K_Series (J);
            end loop;
            H := -0.5 + Z * K;
         end;
      else
         H := 1.0 / Roots.Expm1 (Z) - 1.0 / Z;
         K := (H + 0.5) / Z;
      end if;
   end HK;

   function HP (Z : Real) return Real is
      H, K : Real;
   begin
      HK (Z, H, K);
      return 0.5 - (Z + 2.0) * K - H * H;
   end HP;

   type Moments is record
      P, Q1, Q2 : Real;
   end record;

   function Bond_Moments (B : Bond; X : Real) return Moments is
      N          : constant Real := Real (B.Periods);
      W          : constant Real := B.Next_Coupon_Fraction;
      Coupon     : constant Real :=
        B.Face * B.Coupon_Rate / Real (B.Frequency);
      NX         : constant Real := N * X;
      S          : constant Real := Math.Exp (-W * X) * N * G (-NX) / G (-X);
      HN, H1, KK : Real;
   begin
      HK (NX, HN, KK);
      HK (X, H1, KK);
      declare
         M   : constant Real := N * HN - H1;
         MP  : constant Real := N * N * HP (NX) - HP (X);
         S1  : constant Real := S * (W - M);
         S2  : constant Real := S * ((W - M) * (W - M) + MP);
         Tau : constant Real := W + N - 1.0;
         E   : constant Real := Math.Exp (-Tau * X);
      begin
         return
           (P  => Coupon * S + B.Redemption * E,
            Q1 => Coupon * S1 + B.Redemption * Tau * E,
            Q2 => Coupon * S2 + B.Redemption * Tau * Tau * E);
      end;
   end Bond_Moments;

   function Bond_Price (B : Bond; Yield_Rate : Real) return Price_Result is
      E : Error := Check_Bond (B);
      I : Real;
   begin
      if E.Kind = Ok then
         Period_Rate (B, Yield_Rate, I, E);
      end if;
      if E.Kind /= Ok then
         return (Err => E, others => 0.0);
      end if;
      declare
         M       : constant Moments := Bond_Moments (B, Log_One_Plus (I));
         D       : constant Scalar_Result := Checked (M.P);
         Accrued : constant Real :=
           B.Face
           * B.Coupon_Rate
           / Real (B.Frequency)
           * (1.0 - B.Next_Coupon_Fraction);
      begin
         if D.Err.Kind /= Ok then
            return (Err => D.Err, others => 0.0);
         end if;
         return (D.Value, Accrued, D.Value - Accrued, (Kind => Ok));
      end;
   end Bond_Price;

   function Bond_Yield (Dirty_Price : Real; B : Bond) return Scalar_Result is
      E       : constant Error :=
        Check_Bond (B) and Bound_Check ("dirty_price", Dirty_Price, True);
      No_Root : constant Error :=
        No_Solution_Error ("no yield gives this price");
      Lo      : Real := -0.5;
      Hi      : Real := 0.5;
      X       : Real;
      Eps     : constant Real := Real'Model_Epsilon;

      function Price (V : Real) return Real
      is (Bond_Moments (B, V).P);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      if B.Coupon_Rate = 0.0 and then B.Redemption = 0.0 then
         return
           (0.0,
            Invalid_Input_Error
              ("redemption", "a bond with no cash flow has no yield"));
      end if;
      loop
         declare
            P : constant Real := Price (Lo);
         begin
            if P /= P then
               return (0.0, No_Value_Error ("price is not a number"));
            end if;
            exit when P > Dirty_Price;
         end;
         Lo := Lo + Lo;
         if Lo < -80.0 then
            return (0.0, No_Root);
         end if;
      end loop;
      loop
         declare
            P : constant Real := Price (Hi);
         begin
            if P /= P then
               return (0.0, No_Value_Error ("price is not a number"));
            end if;
            exit when P < Dirty_Price;
         end;
         Hi := Hi + Hi;
         if Hi > 700.0 then
            return (0.0, No_Root);
         end if;
      end loop;
      X := 0.5 * (Lo + Hi);
      for Step_Count in 1 .. 200 loop
         declare
            M    : constant Moments := Bond_Moments (B, X);
            Next : Real;
            Step : Real;
         begin
            if M.P > Dirty_Price then
               Lo := X;
            elsif M.P < Dirty_Price then
               Hi := X;
            else
               exit;
            end if;
            Next := X + (M.P - Dirty_Price) / M.Q1;
            if not (Next > Lo and then Next < Hi) then
               Next := 0.5 * (Lo + Hi);
            end if;
            Step := abs (Next - X);
            X := Next;
            exit when Step <= 2.0 * Eps * abs X + Eps * Eps;
         end;
      end loop;
      return Checked (Real (B.Frequency) * Roots.Expm1 (X));
   end Bond_Yield;

   function Bond_Duration (B : Bond; Yield_Rate : Real) return Duration_Result
   is
      E : Error := Check_Bond (B);
      I : Real;
   begin
      if E.Kind = Ok then
         Period_Rate (B, Yield_Rate, I, E);
      end if;
      if E.Kind /= Ok then
         return (Err => E, others => 0.0);
      end if;
      declare
         M : constant Moments := Bond_Moments (B, Log_One_Plus (I));
         F : constant Real := Real (B.Frequency);
         D : constant Scalar_Result := Checked (M.P);
      begin
         if D.Err.Kind /= Ok then
            return (Err => D.Err, others => 0.0);
         end if;
         if M.P = 0.0 then
            return (Err => No_Value_Error ("price is 0"), others => 0.0);
         end if;
         declare
            Macaulay  : constant Real := M.Q1 / (F * M.P);
            Q         : constant Real := 1.0 / (1.0 + I);
            Modified  : constant Real := Macaulay * Q;
            Convexity : constant Real := Q * Q * (M.Q2 + M.Q1) / (F * F * M.P);
            Change    : constant Real := -Modified * M.P * 1.0e-4;
            Checks    : constant Error :=
              Checked (Macaulay).Err
              and Checked (Modified).Err
              and Checked (Convexity).Err
              and Checked (Change).Err;
         begin
            if Checks.Kind /= Ok then
               return (Err => Checks, others => 0.0);
            end if;
            return (Macaulay, Modified, Convexity, Change, (Kind => Ok));
         end;
      end;
   end Bond_Duration;

   function Zero_Coupon_Price
     (Face, Yield_Rate : Real; Frequency : Count; Years : Real)
      return Scalar_Result
   is
      E : constant Error :=
        Bound_Check ("face", Face, True)
        and Bound_Check ("years", Years)
        and Count_Check ("frequency", Frequency);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      declare
         F : constant Real := Real (Frequency);
      begin
         if not (Finite (Yield_Rate) and then Yield_Rate / F > -1.0) then
            return
              (0.0,
               Invalid_Input_Error
                 ("yield_rate", "must be finite and greater than -frequency"));
         end if;
         return
           Checked
             (Face * Math.Exp (-F * Years * Log_One_Plus (Yield_Rate / F)));
      end;
   end Zero_Coupon_Price;

   function Zero_Coupon_Yield
     (Price, Face : Real; Frequency : Count; Years : Real) return Scalar_Result
   is
      E : constant Error :=
        Bound_Check ("price", Price, True)
        and Bound_Check ("face", Face, True)
        and Bound_Check ("years", Years, True)
        and Count_Check ("frequency", Frequency);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      declare
         F : constant Real := Real (Frequency);
      begin
         return Checked (F * Roots.Expm1 (Log (Face / Price) / (F * Years)));
      end;
   end Zero_Coupon_Yield;
end Ricemath_Finite_Math.Bonds;
