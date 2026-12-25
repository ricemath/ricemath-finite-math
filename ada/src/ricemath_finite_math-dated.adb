with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Dated is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package Rt is new Ricemath_Finite_Math.Solver (Real);

   Rate_Min  : constant Real := -0.999_999;
   Rate_Max  : constant Real := 1.0e6;
   All_Steps : constant := 2000;
   Scan_Step : constant Real := 0.01;

   function No_Rate return Error
   is (No_Solution_Error ("no rate found"));

   function Sum_At (Amounts, Times : Vector; Ln_X : Real) return Real is
      S : Real := 0.0;
   begin
      for I in Amounts'Range loop
         S :=
           S
           + Amounts (I)
             * Math.Exp (-Times (I - Amounts'First + Times'First) * Ln_X);
      end loop;
      return S;
   end Sum_At;

   function Amounts_Check (Amounts : Vector) return Error
   is (if Amounts'Length < 1
       then Invalid_Input_Error ("amounts", "has too few values")
       elsif (for some V of Amounts => not Finite (V))
       then Invalid_Input_Error ("amounts", "must hold only finite values")
       else (Kind => Ok));

   function Times_Check (Amounts, Times : Vector) return Error is
      E : constant Error := Amounts_Check (Amounts);
   begin
      if E.Kind /= Ok then
         return E;
      elsif Times'Length /= Amounts'Length then
         return Length_Mismatch_Error ("times", Amounts'Length, Times'Length);
      elsif (for some V of Times => not Finite (V)) then
         return Invalid_Input_Error ("times", "must hold only finite values");
      elsif (for some V of Times => V < 0.0) then
         return Invalid_Input_Error ("times", "must be at least 0");
      end if;
      return (Kind => Ok);
   end Times_Check;

   --  Checks the inputs. Writes t(i) = (d(i) - d(1)) / Year_Days to Times.
   procedure Day_Times
     (Amounts   : Vector;
      Days      : Day_Vector;
      Year_Days : Real;
      Times     : out Vector;
      Err       : out Error)
   is
      First : Long_Long_Integer;
   begin
      Times := [others => 0.0];
      Err := Amounts_Check (Amounts);
      if Err.Kind /= Ok then
         return;
      elsif Days'Length /= Amounts'Length then
         Err :=
           Length_Mismatch_Error ("day_numbers", Amounts'Length, Days'Length);
         return;
      end if;
      Err := Bound_Check ("year_days", Year_Days, Positive_Only => True);
      if Err.Kind /= Ok then
         return;
      end if;
      First := Days (Days'First);
      for I in Days'Range loop
         if Days (I) < First then
            Err :=
              Invalid_Input_Error
                ("day_numbers", "a day is before the first day");
            return;
         elsif (First < 0 and then Days (I) > Long_Long_Integer'Last + First)
           or else Days (I) - First > 2**31 - 1
         then
            Err := Invalid_Input_Error ("day_numbers", "span too large");
            return;
         end if;
         Times (Times'First + I - Days'First) :=
           Real (Long_Float (Days (I) - First)) / Year_Days;
      end loop;
   end Day_Times;

   function Npv_Dated
     (Rate : Real; Amounts, Times : Vector) return Scalar_Result
   is
      E : constant Error :=
        Rate_Check ("rate", Rate) and Times_Check (Amounts, Times);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Checked (Sum_At (Amounts, Times, Log_One_Plus (Rate)));
   end Npv_Dated;

   function Xnpv_With
     (Rate : Real; Amounts : Vector; Days : Day_Vector; Year_Days : Real)
      return Scalar_Result
   is
      Times : Vector (1 .. Amounts'Length);
      E     : Error := Rate_Check ("rate", Rate);
      E2    : Error;
   begin
      Day_Times (Amounts, Days, Year_Days, Times, E2);
      E := E and E2;
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Checked (Sum_At (Amounts, Times, Log_One_Plus (Rate)));
   end Xnpv_With;

   function Xnpv
     (Rate : Real; Amounts : Vector; Days : Day_Vector) return Scalar_Result
   is (Xnpv_With (Rate, Amounts, Days, 365.0));

   function Has_Both_Signs (Amounts : Vector) return Boolean
   is ((for some V of Amounts => V > 0.0)
       and then (for some V of Amounts => V < 0.0));

   function All_Same (Times : Vector) return Boolean
   is (for all V of Times => V = Times (Times'First));

   function Refine_U
     (Amounts, Times : Vector; U_Lo, U_Hi, F_Lo, F_Hi : Real) return Real
   is
      function F (X : Real) return Real
      is (Sum_At (Amounts, Times, Math.Log (X)));
   begin
      return
        Rt.Refine
          (F'Unrestricted_Access, Math.Exp (U_Lo), Math.Exp (U_Hi), F_Lo, F_Hi)
        - 1.0;
   end Refine_U;

   function Nearest (Amounts, Times : Vector; U0 : Real) return Scalar_Result
   is
      F0         : constant Real := Sum_At (Amounts, Times, U0);
      U_Hi       : constant Real := Log_One_Plus (Rate_Max);
      U_Lo       : constant Real := Log_One_Plus (Rate_Min);
      Up, Dn     : Real := U0;
      F_Up, F_Dn : Real := F0;
      Up_Done    : Boolean := False;
      Dn_Done    : Boolean := False;
      Next, F    : Real;
   begin
      if F0 = 0.0 then
         return (Rt.Expm1 (U0), (Kind => Ok));
      end if;
      while not (Up_Done and then Dn_Done) loop
         if not Up_Done then
            Next := Up + Scan_Step;
            if Next >= U_Hi then
               Next := U_Hi;
               Up_Done := True;
            end if;
            F := Sum_At (Amounts, Times, Next);
            if F = 0.0 then
               return (Rt.Expm1 (Next), (Kind => Ok));
            end if;
            if Finite (F)
              and then Finite (F_Up)
              and then (F < 0.0) /= (F_Up < 0.0)
            then
               return
                 (Refine_U (Amounts, Times, Up, Next, F_Up, F), (Kind => Ok));
            end if;
            Up := Next;
            F_Up := F;
         end if;
         if not Dn_Done then
            Next := Dn - Scan_Step;
            if Next <= U_Lo then
               Next := U_Lo;
               Dn_Done := True;
            end if;
            F := Sum_At (Amounts, Times, Next);
            if F = 0.0 then
               return (Rt.Expm1 (Next), (Kind => Ok));
            end if;
            if Finite (F)
              and then Finite (F_Dn)
              and then (F < 0.0) /= (F_Dn < 0.0)
            then
               return
                 (Refine_U (Amounts, Times, Next, Dn, F, F_Dn), (Kind => Ok));
            end if;
            Dn := Next;
            F_Dn := F;
         end if;
      end loop;
      return (0.0, No_Rate);
   end Nearest;

   function Rate_Search
     (Amounts, Times : Vector; Guess : Real) return Scalar_Result
   is
      E : constant Error := Rate_Check ("guess", Guess);
      R : Scalar_Result;
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      elsif not Has_Both_Signs (Amounts) then
         return
           (0.0,
            Invalid_Input_Error
              ("amounts", "needs one flow above 0 and one below 0"));
      elsif All_Same (Times) then
         return (0.0, No_Rate);
      end if;
      R := Nearest (Amounts, Times, Log_One_Plus (Guess));
      return (if R.Err.Kind = Ok then Checked (R.Value) else R);
   end Rate_Search;

   function Irr_Dated (Amounts, Times : Vector) return Scalar_Result is
      E : constant Error := Times_Check (Amounts, Times);
   begin
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Rate_Search (Amounts, Times, 0.0);
   end Irr_Dated;

   function Xirr
     (Amounts : Vector; Days : Day_Vector; Guess : Real) return Scalar_Result
   is
      Times : Vector (1 .. Amounts'Length);
      E     : Error;
   begin
      Day_Times (Amounts, Days, 365.0, Times, E);
      if E.Kind /= Ok then
         return (0.0, E);
      end if;
      return Rate_Search (Amounts, Times, Guess);
   end Xirr;

   procedure Xirr_All
     (Amounts : Vector;
      Days    : Day_Vector;
      Low     : Real;
      High    : Real;
      Roots   : out Vector;
      Count   : out Natural;
      Err     : out Error)
   is
      Times                           : Vector (1 .. Amounts'Length);
      U0, U1, H, Prev_U, Prev_F, U, F : Real;

      procedure Push (R : Real) is
      begin
         if Count >= Roots'Length then
            Err := Length_Mismatch_Error ("out", Count + 1, Roots'Length);
         else
            Count := Count + 1;
            Roots (Roots'First + Count - 1) := R;
         end if;
      end Push;
   begin
      Count := 0;
      Roots := [others => 0.0];
      Day_Times (Amounts, Days, 365.0, Times, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Err := Finite_Check ("low", Low) and Finite_Check ("high", High);
      if Err.Kind /= Ok then
         return;
      elsif Low < Rate_Min or else Low >= High or else High > Rate_Max then
         Err :=
           Invalid_Input_Error
             ("low", "limits must satisfy -0.999999 <= low < high <= 1e6");
         return;
      elsif not Has_Both_Signs (Amounts) then
         Err :=
           Invalid_Input_Error
             ("amounts", "needs one flow above 0 and one below 0");
         return;
      elsif All_Same (Times) then
         return;
      end if;
      U0 := Log_One_Plus (Low);
      U1 := Log_One_Plus (High);
      H := (U1 - U0) / Real (All_Steps);
      Prev_U := U0;
      Prev_F := Sum_At (Amounts, Times, U0);
      if Prev_F = 0.0 then
         Push (Rt.Expm1 (Prev_U));
      end if;
      for K in 1 .. All_Steps loop
         exit when Err.Kind /= Ok;
         U := (if K = All_Steps then U1 else U0 + H * Real (K));
         F := Sum_At (Amounts, Times, U);
         if F = 0.0 then
            Push (Rt.Expm1 (U));
         elsif Finite (F)
           and then Finite (Prev_F)
           and then Prev_F /= 0.0
           and then (F < 0.0) /= (Prev_F < 0.0)
         then
            Push (Refine_U (Amounts, Times, Prev_U, U, Prev_F, F));
         end if;
         Prev_U := U;
         Prev_F := F;
      end loop;
   end Xirr_All;

   function Sds_Check (Amounts, Sds : Vector) return Error is
   begin
      if Sds'Length /= Amounts'Length then
         return
           Length_Mismatch_Error
             ("amount_std_devs", Amounts'Length, Sds'Length);
      elsif (for some S of Sds => not Finite (S) or else S < 0.0) then
         return
           Invalid_Input_Error
             ("amount_std_devs", "must be finite and at least 0");
      end if;
      return (Kind => Ok);
   end Sds_Check;

   function Xnpv_U
     (Rate, Rate_Std_Dev       : Real;
      Amounts, Amount_Std_Devs : Vector;
      Days                     : Day_Vector) return Uncertain_Result
   is
      V                    : constant Scalar_Result :=
        Xnpv (Rate, Amounts, Days);
      E                    : Error := V.Err;
      Times                : Vector (1 .. Amounts'Length);
      E2                   : Error;
      Ln_X                 : Real;
      X                    : constant Real := 1.0 + Rate;
      Disc, D_Rate, Sum, G : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return (0.0, 0.0, E);
      end if;
      E :=
        Sds_Check (Amounts, Amount_Std_Devs)
        and Bound_Check ("rate_std_dev", Rate_Std_Dev);
      if E.Kind /= Ok then
         return (0.0, 0.0, E);
      end if;
      Day_Times (Amounts, Days, 365.0, Times, E2);
      Ln_X := Log_One_Plus (Rate);
      for I in Amounts'Range loop
         Disc := Math.Exp (-Times (I - Amounts'First + 1) * Ln_X);
         D_Rate :=
           D_Rate - Amounts (I) * Times (I - Amounts'First + 1) * Disc / X;
         G :=
           Disc * Amount_Std_Devs (I - Amounts'First + Amount_Std_Devs'First);
         Sum := Sum + G * G;
      end loop;
      Sum := Sum + (D_Rate * Rate_Std_Dev)**2;
      declare
         R : constant Scalar_Result := Checked (Math.Sqrt (Sum));
      begin
         return (V.Value, R.Value, R.Err);
      end;
   end Xnpv_U;

   function Xirr_U
     (Amounts, Amount_Std_Devs : Vector; Days : Day_Vector; Guess : Real)
      return Uncertain_Result
   is
      R                      : constant Scalar_Result :=
        Xirr (Amounts, Days, Guess);
      E                      : Error := R.Err;
      Times                  : Vector (1 .. Amounts'Length);
      E2                     : Error;
      Ln_X, X, Slope, Sum, G : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return (0.0, 0.0, E);
      end if;
      E := Sds_Check (Amounts, Amount_Std_Devs);
      if E.Kind /= Ok then
         return (0.0, 0.0, E);
      end if;
      Day_Times (Amounts, Days, 365.0, Times, E2);
      Ln_X := Log_One_Plus (R.Value);
      X := 1.0 + R.Value;
      for I in Times'Range loop
         Slope :=
           Slope
           - Amounts (I - 1 + Amounts'First)
             * Times (I)
             * Math.Exp (-Times (I) * Ln_X)
             / X;
      end loop;
      if Slope = 0.0 or else not Finite (Slope) then
         return
           (0.0,
            0.0,
            No_Value_Error
              ("the slope of the present value at the root is 0"));
      end if;
      for I in Times'Range loop
         G :=
           -Math.Exp (-Times (I) * Ln_X)
           / Slope
           * Amount_Std_Devs (I - 1 + Amount_Std_Devs'First);
         Sum := Sum + G * G;
      end loop;
      declare
         S : constant Scalar_Result := Checked (Math.Sqrt (Sum));
      begin
         return (R.Value, S.Value, S.Err);
      end;
   end Xirr_U;
end Ricemath_Finite_Math.Dated;
