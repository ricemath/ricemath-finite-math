--  Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
--  Permission to use, copy, modify, and distribute this software is freely
--  granted, provided that this notice is preserved. The code is a port of
--  the Rust crate libm 0.2.16 (MIT licence), which ports FreeBSD msun.

with Ada.Numerics.Long_Elementary_Functions;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Ricemath_Finite_Math.Libm64
  with SPARK_Mode => Off  --  Float arithmetic units are outside SPARK.
is
   use Interfaces;

   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   function High_Word (X : Long_Float) return Unsigned_32
   is (Unsigned_32 (Shift_Right (To_Bits (X), 32)));

   Infinity : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
   Nan      : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);

   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      X1p1023  : constant Long_Float := From_Bits (16#7FE0_0000_0000_0000#);
      X1p_1022 : constant Long_Float := From_Bits (16#0010_0000_0000_0000#);
      X1p53    : constant Long_Float := From_Bits (16#4340_0000_0000_0000#);
      Y        : Long_Float := X;
      K        : Integer := N;
   begin
      if K > 1023 then
         Y := Y * X1p1023;
         K := K - 1023;
         if K > 1023 then
            Y := Y * X1p1023;
            K := Integer'Min (K - 1023, 1023);
         end if;
      elsif K < -1022 then
         Y := Y * (X1p_1022 * X1p53);
         K := K + 1022 - 53;
         if K < -1022 then
            Y := Y * (X1p_1022 * X1p53);
            K := Integer'Max (K + 1022 - 53, -1022);
         end if;
      end if;
      return Y * From_Bits (Shift_Left (Unsigned_64 (1023 + K), 52));
   end Scalbn;

   function Exp (X : Long_Float) return Long_Float is
      Ln2_Hi           : constant Long_Float := 6.93147180369123816490e-01;
      Ln2_Lo           : constant Long_Float := 1.90821492927058770002e-10;
      Inv_Ln2          : constant Long_Float := 1.44269504088896338700e+00;
      P1               : constant Long_Float := 1.66666666666666019037e-01;
      P2               : constant Long_Float := -2.77777777770155933842e-03;
      P3               : constant Long_Float := 6.61375632143793436117e-05;
      P4               : constant Long_Float := -1.65339022054652515390e-06;
      P5               : constant Long_Float := 4.13813679705723846039e-08;
      Sign             : constant Unsigned_32 :=
        Shift_Right (High_Word (X), 31);
      Hx               : constant Unsigned_32 :=
        High_Word (X) and 16#7FFF_FFFF#;
      Xr               : Long_Float := X;
      Hi, Lo, C, Xx, Y : Long_Float;
      K                : Integer;
   begin
      if Hx >= 16#4086_232B# then
         if X /= X then
            return X;
         end if;
         if X > 709.782712893383973096 then
            return Infinity;
         end if;
         if X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;
      if Hx > 16#3FD6_2E42# then
         if Hx >= 16#3FF0_A2B2# then
            K :=
              Integer
                (Long_Float'Truncation
                   (Inv_Ln2 * X + (if Sign = 0 then 0.5 else -0.5)));
         else
            K := 1 - Integer (Sign) - Integer (Sign);
         end if;
         Hi := X - Long_Float (K) * Ln2_Hi;
         Lo := Long_Float (K) * Ln2_Lo;
         Xr := Hi - Lo;
      elsif Hx > 16#3E30_0000# then
         K := 0;
         Hi := X;
         Lo := 0.0;
      else
         return 1.0 + X;
      end if;
      Xx := Xr * Xr;
      C := Xr - Xx * (P1 + Xx * (P2 + Xx * (P3 + Xx * (P4 + Xx * P5))));
      Y := 1.0 + (Xr * C / (2.0 - C) - Lo + Hi);
      return (if K = 0 then Y else Scalbn (Y, K));
   end Exp;

   function Log (X : Long_Float) return Long_Float is
      Ln2_Hi                          : constant Long_Float :=
        6.93147180369123816490e-01;
      Ln2_Lo                          : constant Long_Float :=
        1.90821492927058770002e-10;
      Lg1                             : constant Long_Float :=
        6.666666666666735130e-01;
      Lg2                             : constant Long_Float :=
        3.999999999940941908e-01;
      Lg3                             : constant Long_Float :=
        2.857142874366239149e-01;
      Lg4                             : constant Long_Float :=
        2.222219843214978396e-01;
      Lg5                             : constant Long_Float :=
        1.818357216161805012e-01;
      Lg6                             : constant Long_Float :=
        1.531383769920937332e-01;
      Lg7                             : constant Long_Float :=
        1.479819860511658591e-01;
      X1p54                           : constant Long_Float :=
        From_Bits (16#4350_0000_0000_0000#);
      Xr                              : Long_Float := X;
      Ui                              : Unsigned_64 := To_Bits (X);
      Hx                              : Unsigned_32 :=
        Unsigned_32 (Shift_Right (Ui, 32));
      K                               : Integer := 0;
      F, Hfsq, S, Z, W, T1, T2, R, Dk : Long_Float;
   begin
      if Hx < 16#0010_0000# or else Shift_Right (Hx, 31) /= 0 then
         if Shift_Left (Ui, 1) = 0 then
            return -Infinity;
         end if;
         if Shift_Right (Hx, 31) /= 0 then
            return Nan;
         end if;
         K := K - 54;
         Xr := Xr * X1p54;
         Ui := To_Bits (Xr);
         Hx := Unsigned_32 (Shift_Right (Ui, 32));
      elsif Hx >= 16#7FF0_0000# then
         return X;
      elsif Hx = 16#3FF0_0000# and then Shift_Left (Ui, 32) = 0 then
         return 0.0;
      end if;
      Hx := Hx + (16#3FF0_0000# - 16#3FE6_A09E#);
      K := K + Integer (Shift_Right (Hx, 20)) - 16#3FF#;
      Hx := (Hx and 16#000F_FFFF#) + 16#3FE6_A09E#;
      Ui := Shift_Left (Unsigned_64 (Hx), 32) or (Ui and 16#FFFF_FFFF#);
      Xr := From_Bits (Ui);
      F := Xr - 1.0;
      Hfsq := 0.5 * F * F;
      S := F / (2.0 + F);
      Z := S * S;
      W := Z * Z;
      T1 := W * (Lg2 + W * (Lg4 + W * Lg6));
      T2 := Z * (Lg1 + W * (Lg3 + W * (Lg5 + W * Lg7)));
      R := T2 + T1;
      Dk := Long_Float (K);
      return S * (Hfsq + R) + Dk * Ln2_Lo - Hfsq + F + Dk * Ln2_Hi;
   end Log;

   function Sqrt (X : Long_Float) return Long_Float is
   begin
      --  The square root is correctly rounded in IEEE 754, as in libm.
      if X < 0.0 then
         return Nan;
      end if;
      return Ada.Numerics.Long_Elementary_Functions.Sqrt (X);
   end Sqrt;

end Ricemath_Finite_Math.Libm64;
