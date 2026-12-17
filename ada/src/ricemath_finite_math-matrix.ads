generic
   type Real is digits <>;
package Ricemath_Finite_Math.Matrix with
    SPARK_Mode => Off  --  Float arithmetic is outside SPARK.
is
   type Vector is array (Natural range <>) of Real;
   type Exponent is mod 2**32;
   --  Row-major matrices in caller buffers. Initial output values are ignored.
   --  out(i,j)=a(i,j)+b(i,j); rows, cols >= 1; a, b, output hold rows*cols.
   --  Invalid_Input: dimension or nonfinite a, b; Length_Mismatch: a, b, out
   --  in this order; No_Value: nonfinite sum. Output may be partly written.
   procedure Add
     (Rows, Cols : Natural;
      A, B       : Vector;
      Output     : in out Vector;
      Err        : out Error);
   --  out(i,j)=sum(a(i,h)*b(h,j), h in 0..k-1); a is m*k, b is k*p, out m*p.
   --  Units: product of the units of a and b. Errors as Add; the dimension
   --  names are m, k, p.
   procedure Multiply
     (M, K, P : Natural;
      A, B    : Vector;
      Output  : in out Vector;
      Err     : out Error);
   --  out=a**e by repeated squaring; a**0 is the identity. n >= 1; a and
   --  output hold n*n, work holds 2*n*n. e is dimensionless. Only a is checked
   --  for finite values, also when e is zero. Errors as Add; names n, a, out,
   --  work.
   procedure Power
     (N      : Natural;
      A      : Vector;
      E      : Exponent;
      Output : in out Vector;
      Work   : in out Vector;
      Err    : out Error);
end Ricemath_Finite_Math.Matrix;
