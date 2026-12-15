with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Finite_Math.Numeric is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Checked (X : Real) return Scalar_Result
   is (if Finite (X)
       then (X, (Kind => Ok))
       else
         (0.0,
          No_Value_Error
            ("the formula gives no finite value for these inputs")));
   function Rate_Check (Name : String; X : Real) return Error
   is (if Finite (X) and then X > -1.0
       then (Kind => Ok)
       else Invalid_Input_Error (Name, "must be finite and greater than -1"));
   function Finite_Check (Name : String; X : Real) return Error
   is (if Finite (X)
       then (Kind => Ok)
       else Invalid_Input_Error (Name, "must be finite"));
   function Term_Check
     (X : Real; Positive_Only : Boolean := False) return Error
   is (if Finite (X) and then (if Positive_Only then X > 0.0 else X >= 0.0)
       then (Kind => Ok)
       else
         Invalid_Input_Error
           ("nper",
            (if Positive_Only
             then "must be finite and greater than 0"
             else "must be finite and at least 0")));
   function Log (X : Real) return Real is
      Zero : constant Real := X - X;
   begin
      return
        (if X = 0.0
         then -1.0 / X
         elsif X < 0.0
         then Zero / Zero
         else Math.Log (X));
   end Log;
   function Log_One_Plus (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if X = -1.0 then
         return X / U;
      elsif X < -1.0 then
         return (U - U) / (U - U);
      end if;
      return (if U = 1.0 then X else Math.Log (U) * (X / (U - 1.0)));
   end Log_One_Plus;
end Ricemath_Finite_Math.Numeric;
