generic
   type Real is digits <>;
package Ricemath_Finite_Math.Numeric with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Scalar_Result is record
      Value : Real := 0.0;
      Err   : Error;
   end record;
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
   type Count is range 0 .. 2**32 - 1;
   function Count_Check
     (Name : String; X : Count; Hi : Count := Count'Last) return Error
   is (if X >= 1 and then X <= Hi
       then (Kind => Ok)
       else Invalid_Input_Error (Name, "is outside its range"));
   function Bound_Check
     (Name : String; X : Real; Positive_Only : Boolean := False) return Error
   is (if Finite (X) and then (if Positive_Only then X > 0.0 else X >= 0.0)
       then (Kind => Ok)
       else
         Invalid_Input_Error
           (Name,
            (if Positive_Only
             then "must be finite and greater than 0"
             else "must be finite and at least 0")));
   function Log (X : Real) return Real;
   function Log_One_Plus (X : Real) return Real;
end Ricemath_Finite_Math.Numeric;
