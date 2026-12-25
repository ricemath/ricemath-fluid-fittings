import com.ricemath.fluidfittings.FluidFittings;
import com.ricemath.fluidfittings.FluidFittingsException;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Four threads call the library at the same time and get the single-thread result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    public static void main(String[] args) throws Exception {
        double want = FluidFittings.cvToK(2.5, 0.05);
        double wantK = FluidFittings.contractionSudden(0.2, 0.1);
        AtomicInteger bad = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread th = new Thread(() -> {
                for (int i = 0; i < 5000; i++) {
                    if (FluidFittings.cvToK(2.5, 0.05) != want || FluidFittings.contractionSudden(0.2, 0.1) != wantK) {
                        bad.incrementAndGet();
                    }
                    try {
                        FluidFittings.cvToK(-1.0, 0.05);
                        bad.incrementAndGet();
                    } catch (FluidFittingsException e) {
                        if (!e.field().equals("cv")) {
                            bad.incrementAndGet();
                        }
                    }
                }
            });
            threads.add(th);
            th.start();
        }
        for (Thread th : threads) {
            th.join();
        }
        if (bad.get() != 0) {
            System.err.println("ThreadTest: failed, " + bad.get() + " bad results");
            System.exit(1);
        }
        System.out.println("ThreadTest: ok (4 threads)");
    }
}
