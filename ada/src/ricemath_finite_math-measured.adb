with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Finite_Math.Solver;

package body Ricemath_Finite_Math.Measured is
   use Numbers;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Image (N : Note_Type) return String
   is (case N.Kind is
         when No_Note     => "",
         when Near_Limit  =>
           "near_limit: " & N.Input.Data & " is near a limit of its range",
         when Unavailable => "unavailable: " & N.Reason.Data);
   function Value (R : Measured_Result) return Real is
   begin
      if R.Note.Kind = Unavailable then
         raise Unavailable_Value with Image (R.Note);
      end if;
      return R.Val;
   end Value;
   function Std_Dev (R : Measured_Result) return Real is
   begin
      if R.Note.Kind = Unavailable then
         raise Unavailable_Value with Image (R.Note);
      end if;
      return R.Dev;
   end Std_Dev;
   function Name_At (Names : String; Index : Positive) return String is
      First : Positive := Names'First;
      Count : Positive := 1;
   begin
      for I in Names'Range loop
         if Names (I) = ',' then
            if Count = Index then
               return Names (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = Index then Names (First .. Names'Last) else "");
   end Name_At;
   function Corr_Check (Corr : Correlation; N : Positive) return Error is
      R0 : constant Integer := Corr'First (1);
      C0 : constant Integer := Corr'First (2);
   begin
      if Corr'Length (1) = 0 then
         return (Kind => Ok);
      end if;
      if Corr'Length (1) /= N or else Corr'Length (2) /= N then
         return Invalid_Input_Error ("corr", "must be n by n");
      end if;
      for I in 0 .. N - 1 loop
         for J in 0 .. N - 1 loop
            declare
               C : constant Real := Corr (R0 + I, C0 + J);
            begin
               if not Finite (C)
                 or else abs C > 1.0
                 or else C /= Corr (R0 + J, C0 + I)
                 or else (I = J and then C /= 1.0)
               then
                  return
                    Invalid_Input_Error
                      ("corr", "must be symmetric with unit diagonal");
               end if;
            end;
         end loop;
      end loop;
      return (Kind => Ok);
   end Corr_Check;
   package Stable is new Ricemath_Finite_Math.Solver (Real);
   function Ordinary (R, N : Real) return Series is
   begin
      if R = 0.0 then
         return (N, -N * (N + 1.0) / 2.0, 1.0);
      end if;
      declare
         X : constant Real := Log_One_Plus (R);
         E : constant Real := Math.Exp (-N * X);
         A : constant Real := -Stable.Expm1 (-N * X) / R;
      begin
         return (A, (N * E / (1.0 + R) - A) / R, X * E / R);
      end;
   end Ordinary;
   function Accumulation (R, N : Real) return Series is
   begin
      if R = 0.0 then
         return (N, N * (N - 1.0) / 2.0, 1.0);
      end if;
      declare
         X : constant Real := Log_One_Plus (R);
         E : constant Real := Math.Exp (N * X);
         B : constant Real := Stable.Expm1 (N * X) / R;
      begin
         return (B, (N * E / (1.0 + R) - B) / R, X * E / R);
      end;
   end Accumulation;
   function Lin_Sd
     (G, U : Real_Array; Corr : Correlation := No_Correlation) return Real
   is
      S  : Real := 0.0;
      M  : Real := 0.0;
      R0 : constant Integer := Corr'First (1);
      C0 : constant Integer := Corr'First (2);
   begin
      for I in G'Range loop
         for J in G'Range loop
            declare
               C : constant Real :=
                 (if Corr'Length (1) = 0
                  then (if I = J then 1.0 else 0.0)
                  else Corr (R0 + I - G'First, C0 + J - G'First));
            begin
               if U (U'First + I - G'First) > 0.0
                 and then U (U'First + J - G'First) > 0.0
                 and then C /= 0.0
               then
                  S :=
                    S
                    + G (I)
                      * G (J)
                      * C
                      * U (U'First + I - G'First)
                      * U (U'First + J - G'First);
               end if;
            end;
         end loop;
      end loop;
      if Finite (S) then
         return Math.Sqrt (Real'Max (S, 0.0));
      end if;
      for I in G'Range loop
         declare
            P : constant Real := G (I) * U (U'First + I - G'First);
         begin
            if not Finite (P) then
               return Real'Last;
            end if;
            M := Real'Max (M, abs P);
         end;
      end loop;
      if M = 0.0 then
         return 0.0;
      end if;
      S := 0.0;
      for I in G'Range loop
         for J in G'Range loop
            declare
               Ui : constant Real := U (U'First + I - G'First);
               Uj : constant Real := U (U'First + J - G'First);
               C  : constant Real :=
                 (if Corr'Length (1) = 0
                  then (if I = J then 1.0 else 0.0)
                  else Corr (R0 + I - G'First, C0 + J - G'First));
            begin
               if Ui > 0.0 and then Uj > 0.0 and then C /= 0.0 then
                  S := S + (G (I) * Ui / M) * (G (J) * Uj / M) * C;
               end if;
            end;
         end loop;
      end loop;
      if not Finite (S) then
         return Real'Last;
      end if;
      return M * Math.Sqrt (Real'Max (S, 0.0));
   end Lin_Sd;
   function Propagate
     (Names     : String;
      X         : Measured_Array;
      Lo        : Real_Array;
      Hi        : Real_Array;
      Plain     : Real;
      Plain_Err : Error;
      Grad      : Real_Array;
      Corr      : Correlation := No_Correlation;
      Strict    : Boolean_Array := No_Strict;
      Corner    : String := "") return Measured_Result
   is
      N      : constant Positive := X'Length;
      Result : Measured_Result;
      Var    : Real := 0.0;

      function Deviation return Real is
         U : Real_Array (1 .. N);
         G : Real_Array (1 .. N);
      begin
         for I in 1 .. N loop
            U (I) := X (X'First + I - 1).Std_Dev;
            G (I) := Result.Grad (I);
         end loop;
         return Lin_Sd (G, U, Corr);
      end Deviation;

      procedure Mark_Near_Limit is
      begin
         for I in 1 .. N loop
            declare
               V : constant Real := X (X'First + I - 1).Value;
               S : constant Real := X (X'First + I - 1).Std_Dev;
            begin
               if S > 0.0
                 and then (V - 2.0 * S < Lo (Lo'First + I - 1)
                           or else V + 2.0 * S > Hi (Hi'First + I - 1)
                           or else (I <= Strict'Length
                                    and then Strict (Strict'First + I - 1)
                                    and then V - 2.0 * S
                                             <= Lo (Lo'First + I - 1)))
               then
                  Result.Note :=
                    (Kind   => Near_Limit,
                     Input  => To_Text (Name_At (Names, I)),
                     Reason => To_Text ("input near limit"));
                  exit;
               end if;
            end;
         end loop;
      end Mark_Near_Limit;
   begin
      for I in X'Range loop
         if not Finite (X (I).Std_Dev) or else X (I).Std_Dev < 0.0 then
            Result.Err :=
              Invalid_Input_Error
                ("std_dev",
                 Name_At (Names, I - X'First + 1)
                 & " must be finite and at least 0");
            return Result;
         end if;
      end loop;
      if Plain_Err.Kind /= Ok then
         Result.Err := Plain_Err;
         return Result;
      end if;
      Result.Err := Corr_Check (Corr, N);
      if Result.Err.Kind /= Ok then
         return Result;
      end if;
      Result.Val := Plain;
      Result.Count := N;
      for I in 1 .. N loop
         Result.Grad (I) := Grad (Grad'First + I - 1);
      end loop;
      for I in 1 .. N loop
         if not Finite (Result.Grad (I))
           and then X (X'First + I - 1).Std_Dev > 0.0
         then
            Result.Note :=
              (Kind   => Unavailable,
               Input  => To_Text (Name_At (Names, I)),
               Reason => To_Text (Name_At (Names, I)));
            return Result;
         end if;
      end loop;
      Var := Deviation;
      if not Finite (Var) or else Var = Real'Last then
         Result.Err := No_Value_Error ("std_dev is not finite");
         return Result;
      end if;
      Result.Dev := Var;
      Mark_Near_Limit;
      if Result.Note.Kind = No_Note and then Corner /= "" then
         Result.Note :=
           (Kind   => Near_Limit,
            Input  => To_Text (Corner),
            Reason => To_Text ("input near limit"));
      end if;
      return Result;
   end Propagate;
end Ricemath_Finite_Math.Measured;
