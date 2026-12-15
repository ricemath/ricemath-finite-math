generic
   type Real is digits <>;
package Ricemath_Finite_Math.Amortization with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Count is range 0 .. 2**32 - 1;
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
      Nper      : Natural;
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
private
   type Schedule_State is record
      Rate, Principal, Payment : Real := 0.0;
      Nper, Completed          : Natural := 0;
   end record;
end Ricemath_Finite_Math.Amortization;
