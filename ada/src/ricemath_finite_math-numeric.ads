--  Shared scalar validation and stable elementary functions.

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Numeric with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Scalar_Result is record
      Value : Real := 0.0;
      Err   : Error;
   end record;
   --  Preserve the first error from independent, side-effect-free checks.
   function "and" (Left, Right : Error) return Error
   is (if Left.Kind = Ok then Right else Left);
   function Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);
   function Checked (X : Real) return Scalar_Result;
   function Rate_Check (Name : String; X : Real) return Error;
   function Finite_Check (Name : String; X : Real) return Error
   is (if Finite (X)
       then (Kind => Ok)
       else Invalid_Input_Error (Name, "must be finite"));
   function Term_Check
     (X : Real; Positive_Only : Boolean := False) return Error;
   function Log (X : Real) return Real;
   function Log_One_Plus (X : Real) return Real;
end Ricemath_Finite_Math.Numeric;
