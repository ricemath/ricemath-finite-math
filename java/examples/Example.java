import com.ricemath.finitemath.FiniteMath;
import com.ricemath.finitemath.FiniteMathException;
import com.ricemath.finitemath.Period;
import com.ricemath.finitemath.When;

public class Example {
    public static void main(String[] args) {
        // A loan of 200000 at 6 % a year, paid every month for 30 years.
        double payment = FiniteMath.pmt(0.06 / 12, 360, 200000.0, 0.0, When.END);
        System.out.printf("Monthly payment: %.2f%n", payment);

        Period[] table = FiniteMath.schedule(0.06 / 12, 360, 200000.0);
        Period first = table[0];
        System.out.printf("Payment 1: interest %.2f, principal %.2f, balance %.2f%n",
                first.interest(), first.principal(), first.balance());

        try {
            FiniteMath.pmt(-1.0, 360, 200000.0, 0.0, When.END);
        } catch (FiniteMathException e) {
            System.out.println("Error kind: " + e.kind());
            System.out.println("Input: " + e.field());
            System.out.println("Reason: " + e.reason());
        }
    }
}
