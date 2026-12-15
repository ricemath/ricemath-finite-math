package body Ricemath_Finite_Math.Markov is
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Arithmetic_Error return Error
   is (No_Value_Error ("the formula gives no finite value for these inputs"));
   procedure Check_Length
     (Name : String; V : Vector; N : Natural; E : in out Error) is
   begin
      if E.Kind = Ok and then V'Length /= N then
         E := Length_Mismatch_Error (Name, N, V'Length);
      end if;
   end Check_Length;
   procedure Check_Values (Name : String; V : Vector; E : in out Error) is
   begin
      if E.Kind = Ok and then (for some X of V => not Finite (X)) then
         E := Invalid_Input_Error (Name, "must hold only finite values");
      end if;
   end Check_Values;
   procedure Dimension (N : Natural; Size : out Natural; E : out Error) is
   begin
      Size := 0;
      E := (Kind => Ok);
      if N = 0 then
         E := Invalid_Input_Error ("n", "must be at least 1");
      elsif N > Natural'Last / N then
         E := Invalid_Input_Error ("n", "matrix size overflows usize");
      else
         Size := N * N;
      end if;
   end Dimension;
   procedure Is_Row_Stochastic
     (N     : Natural;
      P     : Vector;
      Tol   : Real;
      Value : out Boolean;
      Err   : out Error)
   is
      Size : Natural;
      Sum  : Real;
   begin
      Value := False;
      Dimension (N, Size, Err);
      Check_Length ("p", P, Size, Err);
      Check_Values ("p", P, Err);
      if Err.Kind = Ok and then not (Finite (Tol) and then Tol >= 0.0) then
         Err := Invalid_Input_Error ("tol", "must be finite and at least 0");
      end if;
      if Err.Kind /= Ok then
         return;
      end if;
      for I in 0 .. N - 1 loop
         Sum := 0.0;
         for J in 0 .. N - 1 loop
            if P (P'First + I * N + J) < 0.0 then
               return;
            end if;
            Sum := Sum + P (P'First + I * N + J);
         end loop;
         if not Finite (Sum) or else abs (Sum - 1.0) > Tol then
            return;
         end if;
      end loop;
      Value := True;
   end Is_Row_Stochastic;
   procedure Distribution_After
     (N            : Natural;
      P, Start     : Vector;
      Steps        : Natural;
      Output, Work : in out Vector;
      Err          : out Error)
   is
      Size : Natural;
   begin
      Dimension (N, Size, Err);
      Check_Length ("p", P, Size, Err);
      Check_Length ("start", Start, N, Err);
      Check_Length ("out", Output, N, Err);
      Check_Length ("work", Work, N, Err);
      Check_Values ("p", P, Err);
      Check_Values ("start", Start, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      Output := Start;
      for Step in 1 .. Steps loop
         Work := [others => 0.0];
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               Work (Work'First + J) :=
                 Work (Work'First + J)
                 + Output (Output'First + I) * P (P'First + I * N + J);
            end loop;
         end loop;
         if (for some X of Work => not Finite (X)) then
            Err := Arithmetic_Error;
            return;
         end if;
         Output := Work;
      end loop;
   end Distribution_After;
   procedure Stationary_Distribution
     (N : Natural; P : Vector; Output, Work : in out Vector; Err : out Error)
   is
      Size, Total : Natural := 0;
      V           : Real;
   begin
      Dimension (N, Size, Err);
      if Err.Kind = Ok then
         if Size > (Natural'Last - N) / 2 then
            Err := Invalid_Input_Error ("n", "scratch size overflows usize");
         else
            Total := 2 * Size + N;
         end if;
      end if;
      Check_Length ("p", P, Size, Err);
      Check_Length ("out", Output, N, Err);
      Check_Length ("work", Work, Total, Err);
      Check_Values ("p", P, Err);
      if Err.Kind /= Ok then
         return;
      end if;
      declare
         F : constant Natural := Work'First;
      begin
         for I in 0 .. N - 1 loop
            for J in 0 .. N - 1 loop
               if I = N - 1 then
                  Work (F + I * N + J) := 1.0;
               else
                  V := P (P'First + J * N + I) - (if I = J then 1.0 else 0.0);
                  if not Finite (V) then
                     Err := Arithmetic_Error;
                     return;
                  end if;
                  Work (F + I * N + J) := V;
               end if;
            end loop;
         end loop;
         Work (F + Size .. F + Size + N - 1) := [others => 0.0];
         Work (F + Size + N - 1) := 1.0;
         Lin.Solve
           (N,
            Work (F .. F + Size - 1),
            Work (F + Size .. F + Size + N - 1),
            Output,
            Work (F + Size + N .. F + Total - 1),
            Err);
      end;
   end Stationary_Distribution;
end Ricemath_Finite_Math.Markov;
