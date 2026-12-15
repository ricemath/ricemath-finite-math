package body Ricemath_Finite_Math.Absorbing is
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Arithmetic_Error return Error
   is (No_Value_Error ("the formula gives no finite value for these inputs"));
   function Size_Error (Name : String) return Error
   is (Invalid_Input_Error (Name, "matrix or workspace size overflows usize"));
   function Dimensions (T, Factor, Extra : Natural) return Error is
   begin
      if T = 0 then
         return Invalid_Input_Error ("t", "must be at least 1");
      elsif T > Natural'Last / T
        or else T * T > (Natural'Last - Extra) / Factor
      then
         return Size_Error ("t");
      end if;
      return (Kind => Ok);
   end Dimensions;
   procedure Check_Length
     (Name : String; V : Vector; N : Natural; E : in out Error) is
   begin
      if E.Kind = Ok and then V'Length /= N then
         E := Length_Mismatch_Error (Name, N, V'Length);
      end if;
   end Check_Length;
   procedure Check_Values (Name : String; V : Vector; E : in out Error) is
   begin
      if E.Kind = Ok then
         for X of V loop
            if not Finite (X) then
               E := Invalid_Input_Error (Name, "must hold only finite values");
               return;
            end if;
         end loop;
      end if;
   end Check_Values;
   procedure Substitute
     (N, Cols : Positive; M : Vector; Rhs : in out Vector; E : out Error)
   is
      Temp : Real;
   begin
      E := (Kind => Ok);
      for I in reverse 0 .. N - 1 loop
         for J in 0 .. Cols - 1 loop
            Temp := Rhs (Rhs'First + I * Cols + J);
            for K in I + 1 .. N - 1 loop
               Temp :=
                 Temp
                 - M (M'First + I * N + K) * Rhs (Rhs'First + K * Cols + J);
            end loop;
            Temp := Temp / M (M'First + I * N + I);
            if not Finite (Temp) then
               E := Arithmetic_Error;
               return;
            end if;
            Rhs (Rhs'First + I * Cols + J) := Temp;
         end loop;
      end loop;
   end Substitute;
   --  Elimination and substitution retain the order used by src/linsys.rs.
   procedure Reduce (N, Cols : Positive; M, Rhs : in out Vector; E : out Error)
   is
      Max, Threshold, P, Factor, Temp : Real := 0.0;
      Pivot                           : Natural;
   begin
      E := (Kind => Ok);
      for X of M loop
         Max := Real'Max (Max, abs X);
      end loop;
      Threshold := (Real (Long_Float (N)) * Real'Epsilon) * Max;
      for K in 0 .. N - 1 loop
         Pivot := K;
         for I in K + 1 .. N - 1 loop
            if abs M (M'First + I * N + K) > abs M (M'First + Pivot * N + K)
            then
               Pivot := I;
            end if;
         end loop;
         P := M (M'First + Pivot * N + K);
         if abs P <= Threshold then
            E := Singular_Error;
            return;
         end if;
         if Pivot /= K then
            for J in 0 .. N - 1 loop
               Temp := M (M'First + K * N + J);
               M (M'First + K * N + J) := M (M'First + Pivot * N + J);
               M (M'First + Pivot * N + J) := Temp;
            end loop;
            for J in 0 .. Cols - 1 loop
               Temp := Rhs (Rhs'First + K * Cols + J);
               Rhs (Rhs'First + K * Cols + J) :=
                 Rhs (Rhs'First + Pivot * Cols + J);
               Rhs (Rhs'First + Pivot * Cols + J) := Temp;
            end loop;
         end if;
         for I in K + 1 .. N - 1 loop
            Factor := M (M'First + I * N + K) / P;
            M (M'First + I * N + K) := 0.0;
            for J in K + 1 .. N - 1 loop
               Temp :=
                 M (M'First + I * N + J) - Factor * M (M'First + K * N + J);
               if not Finite (Temp) then
                  E := Arithmetic_Error;
                  return;
               end if;
               M (M'First + I * N + J) := Temp;
            end loop;
            for J in 0 .. Cols - 1 loop
               Temp :=
                 Rhs (Rhs'First + I * Cols + J)
                 - Factor * Rhs (Rhs'First + K * Cols + J);
               if not Finite (Temp) then
                  E := Arithmetic_Error;
                  return;
               end if;
               Rhs (Rhs'First + I * Cols + J) := Temp;
            end loop;
         end loop;
      end loop;
      Substitute (N, Cols, M, Rhs, E);
   end Reduce;
   procedure Compute
     (T            : Positive;
      Q            : Vector;
      Output, Work : in out Vector;
      Steps        : Boolean;
      Err          : out Error)
   is
      M   : Vector renames Work (Work'First .. Work'First + T * T - 1);
      Rhs : Vector renames Output;
   begin
      for I in 0 .. T - 1 loop
         for J in 0 .. T - 1 loop
            M (M'First + I * T + J) :=
              (if I = J then 1.0 else 0.0) - Q (Q'First + I * T + J);
         end loop;
      end loop;
      Rhs := [others => 0.0];
      for I in 0 .. T - 1 loop
         Rhs (Rhs'First + (if Steps then I else I * T + I)) := 1.0;
      end loop;
      Reduce (T, (if Steps then 1 else T), M, Rhs, Err);
   end Compute;
   procedure Fundamental_Matrix
     (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error)
   is
   begin
      Err := Dimensions (T, 2, 0);
      if Err.Kind /= Ok then
         return;
      end if;
      Check_Length ("q", Q, T * T, Err);
      Check_Length ("out", Output, T * T, Err);
      Check_Length ("work", Work, 2 * T * T, Err);
      Check_Values ("q", Q, Err);
      if Err.Kind = Ok then
         Compute (T, Q, Output, Work, False, Err);
      end if;
   end Fundamental_Matrix;
   procedure Expected_Steps
     (T : Natural; Q : Vector; Output, Work : in out Vector; Err : out Error)
   is
   begin
      Err := Dimensions (T, 2, T);
      if Err.Kind /= Ok then
         return;
      end if;
      Check_Length ("q", Q, T * T, Err);
      Check_Length ("out", Output, T, Err);
      Check_Length ("work", Work, 2 * T * T + T, Err);
      Check_Values ("q", Q, Err);
      if Err.Kind = Ok then
         Compute (T, Q, Output, Work, True, Err);
      end if;
   end Expected_Steps;
   procedure Absorption_Probabilities
     (T, A         : Natural;
      Q, R         : Vector;
      Output, Work : in out Vector;
      Err          : out Error)
   is
      Sum : Real;
   begin
      Err := Dimensions (T, 1, 0);
      if T = 0 then
         return;
      elsif A = 0 then
         Err := Invalid_Input_Error ("a", "must be at least 1");
         return;
      end if;
      Err := Dimensions (T, 3, 0);
      if Err.Kind /= Ok then
         return;
      elsif A > Natural'Last / T then
         Err := Size_Error ("a");
         return;
      end if;
      Check_Length ("q", Q, T * T, Err);
      Check_Length ("r", R, T * A, Err);
      Check_Length ("out", Output, T * A, Err);
      Check_Length ("work", Work, 3 * T * T, Err);
      Check_Values ("q", Q, Err);
      Check_Values ("r", R, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         Inv : Vector renames Work (Work'First .. Work'First + T * T - 1);
      begin
         Fundamental_Matrix
           (T, Q, Inv, Work (Work'First + T * T .. Work'Last), Err);
         if Err.Kind /= Ok then
            return;
         end if;
         for I in 0 .. T - 1 loop
            for J in 0 .. A - 1 loop
               Sum := 0.0;
               for K in 0 .. T - 1 loop
                  Sum :=
                    Sum
                    + Inv (Inv'First + I * T + K) * R (R'First + K * A + J);
               end loop;
               if not Finite (Sum) then
                  Err := Arithmetic_Error;
                  return;
               end if;
               Output (Output'First + I * A + J) := Sum;
            end loop;
         end loop;
      end;
   end Absorption_Probabilities;
end Ricemath_Finite_Math.Absorbing;
