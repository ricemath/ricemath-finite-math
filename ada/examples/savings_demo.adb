with Ada.Long_Float_Text_IO;
with Ricemath_Finite_Math;
with Ricemath_Finite_Math.Tvm;

package body Savings_Demo is

   use Ricemath_Finite_Math;

   package Time_Value is new Ricemath_Finite_Math.Tvm (Long_Float);

   LF : constant Character := ASCII.LF;

   function Money (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 2, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Money;

   function Report return String is
      Monthly : constant Long_Float := 0.05 / 12.0;
      Saved   : constant Time_Value.Scalar_Result :=
        Time_Value.Fv (Monthly, 120.0, -100.0, -100.0, End_Of_Period);
   begin
      if Saved.Err.Kind /= Ok then
         return Message (Saved.Err) & LF;
      end if;
      declare
         Back : constant Time_Value.Scalar_Result :=
           Time_Value.Pmt (Monthly, 120.0, Saved.Value, 0.0, End_Of_Period);
         Bad  : constant Time_Value.Scalar_Result :=
           Time_Value.Fv (-2.0, 120.0, -100.0, 0.0, End_Of_Period);
      begin
         if Back.Err.Kind /= Ok then
            return Message (Back.Err) & LF;
         end if;
         return
           "future value: " & Money (Saved.Value) & LF
           & "payment: " & Money (Back.Value) & LF
           & "error kind: " & Error_Kind'Image (Bad.Err.Kind) & LF
           & Message (Bad.Err) & LF;
      end;
   end Report;

end Savings_Demo;
