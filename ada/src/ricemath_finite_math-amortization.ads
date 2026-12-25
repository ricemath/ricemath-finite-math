with Ricemath_Finite_Math.Measured;

generic
   type Real is digits <>;
package Ricemath_Finite_Math.Amortization with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Count is range 0 .. 2**32 - 1;
   package Meas is new Ricemath_Finite_Math.Measured (Real);
   subtype Measured is Meas.Measured;
   subtype Measured_Result is Meas.Measured_Result;
   subtype Correlation is Meas.Correlation;
   type Period is record
      Number                                : Count := 1;
      Payment, Interest, Principal, Balance : Real := 0.0;
   end record;
   type Scalar_Result is record
      Value : Real := 0.0;
      Err   : Error;
   end record;
   type Schedule_State is private;
   --  Payment = principal*r/(1-(1+r)**(-n)); at r=0, principal/n.
   --  Currency units, decimal rate per period. Invalid_Input for rate,
   --  principal or nper, No_Value for a nonfinite payment or first interest.
   procedure Schedule
     (Rate      : Real;
      Nper      : Count;
      Principal : Real;
      State     : out Schedule_State;
      Err       : out Error);
   --  Interest = rate*previous balance; principal = payment-interest.
   --  Currency units. The final payment closes exactly; exhaustion is False.
   procedure Next_Period
     (State     : in out Schedule_State;
      Item      : out Period;
      Has_Value : out Boolean);
   --  Number of remaining payments; no errors or currency units.
   function Remaining (State : Schedule_State) return Count;
   --  Balance = principal*(1+r)**k*((1+r)**(n-k)-1)/((1+r)**n-1).
   --  Currency units. Invalid_Input for loan inputs or k>n.
   --  No_Value on overflow.
   function Balance_After
     (Rate : Real; Nper : Count; Principal : Real; K : Count)
      return Scalar_Result;
   --  n*payment-principal, in currency units. Loan input and overflow errors.
   function Total_Interest
     (Rate : Real; Nper : Count; Principal : Real) return Scalar_Result;
   --  n*payment, in currency units. Loan input and overflow errors.
   function Total_Paid
     (Rate : Real; Nper : Count; Principal : Real) return Scalar_Result;
   --  Measured overloads: same names and argument order, Rate and Principal
   --  Measured (Nper and K stay plain); Corr is optional. Plain calls are
   --  unchanged. Near_limit when Rate is within 2 sigma of -1 or of 0.
   function Balance_After
     (Rate      : Measured;
      Nper      : Count;
      Principal : Measured;
      K         : Count;
      Corr      : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Total_Interest
     (Rate      : Measured;
      Nper      : Count;
      Principal : Measured;
      Corr      : Correlation := Meas.No_Correlation)
      return Measured_Result;
   function Total_Paid
     (Rate      : Measured;
      Nper      : Count;
      Principal : Measured;
      Corr      : Correlation := Meas.No_Correlation)
      return Measured_Result;
private
   type Schedule_State is record
      Rate, Principal, Payment : Real := 0.0;
      Nper, Completed          : Count := 0;
   end record;
end Ricemath_Finite_Math.Amortization;
