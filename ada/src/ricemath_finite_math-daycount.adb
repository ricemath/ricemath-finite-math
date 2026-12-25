package body Ricemath_Finite_Math.Daycount is
   use type Numbers.Count;
   subtype I64 is Long_Long_Integer;

   Days_Before_Month : constant array (1 .. 12) of I64 :=
     [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

   function Is_Leap_Year (Year : Integer) return Boolean
   is ((Year mod 4 = 0 and then Year mod 100 /= 0) or else Year mod 400 = 0);

   function Month_Length (Year : Integer; Month : Natural) return Natural
   is (case Month is
         when 2              => (if Is_Leap_Year (Year) then 29 else 28),
         when 4 | 6 | 9 | 11 => 30,
         when others         => 31);

   function Check_Date (Name : String; D : Date) return Error is
   begin
      if D.Year < 1 or else D.Year > 9999 then
         return Invalid_Input_Error (Name, "year must be in 1..=9999");
      elsif D.Month < 1 or else D.Month > 12 then
         return Invalid_Input_Error (Name, "month must be in 1..=12");
      elsif D.Day < 1 or else D.Day > Month_Length (D.Year, D.Month) then
         return Invalid_Input_Error (Name, "day is not in the month");
      end if;
      return (Kind => Ok);
   end Check_Date;

   function Ordinal (D : Date) return I64 is
      P : constant I64 := I64 (D.Year) - 1;
      N : I64 :=
        365
        * P
        + P / 4
        - P / 100
        + P / 400
        + Days_Before_Month (D.Month)
        + I64 (D.Day);
   begin
      if D.Month > 2 and then Is_Leap_Year (D.Year) then
         N := N + 1;
      end if;
      return N;
   end Ordinal;

   function Days_Between (Start, End_Date : Date) return Days_Result is
      E : constant Error :=
        Numbers."and"
          (Check_Date ("start", Start), Check_Date ("end", End_Date));
   begin
      if E.Kind /= Ok then
         return (0, E);
      end if;
      return (Ordinal (End_Date) - Ordinal (Start), (Kind => Ok));
   end Days_Between;

   function Day_Count_Factor
     (Start, End_Date : Date;
      Method          : Convention;
      Icma            : Icma_Period := No_Icma) return Factor_Result
   is
      Span : constant Days_Result := Days_Between (Start, End_Date);
      Num  : I64 := 0;
      Den  : I64 := 1;

      function Fail (Name, Reason : String) return Factor_Result
      is (0, 1, 0.0, Invalid_Input_Error (Name, Reason));
   begin
      if Span.Err.Kind /= Ok then
         return (0, 1, 0.0, Span.Err);
      elsif Span.Days < 0 then
         return Fail ("end", "must not be before start");
      end if;
      case Method is
         when Thirty_360_Bond_Basis | Thirty_360_European =>
            declare
               D1 : constant I64 := I64'Min (I64 (Start.Day), 30);
               D2 : I64 := I64 (End_Date.Day);
            begin
               if Method = Thirty_360_European or else D1 > 29 then
                  D2 := I64'Min (D2, 30);
               end if;
               Num :=
                 360
                 * (I64 (End_Date.Year) - I64 (Start.Year))
                 + 30 * (I64 (End_Date.Month) - I64 (Start.Month))
                 + (D2 - D1);
               Den := 360;
            end;

         when Actual_360                                  =>
            Num := Span.Days;
            Den := 360;

         when Actual_365_Fixed                            =>
            Num := Span.Days;
            Den := 365;

         when Actual_364                                  =>
            Num := Span.Days;
            Den := 364;

         when Actual_Actual_Isda                          =>
            declare
               Common, Leap : I64 := 0;
            begin
               for Y in Start.Year .. End_Date.Year loop
                  declare
                     From : I64 := Ordinal ((Y, 1, 1));
                     To   : I64 := Ordinal ((Y + 1, 1, 1));
                  begin
                     if Y = Start.Year then
                        From := Ordinal (Start);
                     end if;
                     if Y = End_Date.Year then
                        To := Ordinal (End_Date);
                     end if;
                     if Is_Leap_Year (Y) then
                        Leap := Leap + (To - From);
                     else
                        Common := Common + (To - From);
                     end if;
                  end;
               end loop;
               Num := Common * 366 + Leap * 365;
               Den := 365 * 366;
            end;

         when Actual_Actual_Icma                          =>
            if not Icma.Present then
               return Fail ("icma", "is needed for Actual_Actual_Icma");
            end if;
            declare
               E      : constant Error :=
                 Check_Date ("next_coupon", Icma.Next_Coupon);
               Period : Days_Result;
            begin
               if E.Kind /= Ok then
                  return (0, 1, 0.0, E);
               end if;
               if Icma.Frequency = 0 then
                  return Fail ("frequency", "must be at least 1");
               end if;
               Period := Days_Between (Start, Icma.Next_Coupon);
               if Period.Days <= 0 or else Span.Days > Period.Days then
                  return
                    Fail ("next_coupon", "must follow start, not precede end");
               end if;
               Num := Span.Days;
               Den := I64 (Icma.Frequency) * Period.Days;
            end;
      end case;
      if Num < 0 or else Den < 0 then
         return Fail ("end", "day count out of range");
      end if;
      return
        (Num, Den, Real (Long_Float (Num) / Long_Float (Den)), (Kind => Ok));
   end Day_Count_Factor;
end Ricemath_Finite_Math.Daycount;
