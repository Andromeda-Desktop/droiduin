import android.icu.text.DateTimePatternGenerator;
import android.icu.util.ULocale;

/**
 * ICU's data, first used by a thread the app interrupts (a cancelled AsyncTask), still loads,
 * for that thread and the ones after it; the thread stays interrupted.
 */
public class IcuDataLoadingTest {
    public static void main(String[] args) throws Exception {
        String[] got = new String[2];
        boolean[] interrupted = new boolean[1];
        Thread t = new Thread(() -> {
            Thread.currentThread().interrupt();
            got[0] = best();
            interrupted[0] = Thread.currentThread().isInterrupted();
        });
        t.start();
        t.join();
        got[1] = best();
        if (!"MMM d".equals(got[0]) || !"MMM d".equals(got[1])) {
            throw new AssertionError("got <" + got[0] + "> then <" + got[1] + ">");
        }
        if (!interrupted[0]) {
            throw new AssertionError("the interrupt was lost");
        }
        System.out.println("ok: IcuDataLoadingTest");
    }

    private static String best() {
        return DateTimePatternGenerator.getInstance(ULocale.US).getBestPattern("MMMd");
    }
}
