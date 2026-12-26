package android.icu.platform;

/**
 * Where ICU finds its data: the {@code icu} directory beside framework.jar
 * ({@code framework/icu/build.sh}), which {@code droiduin run} names. Stands in for AOSP's
 * class of this name (external/icu android_icu4j), which looks in Android's i18n and time zone
 * modules.
 */
public class AndroidDataFiles {
    private AndroidDataFiles() {}

    public static String generateIcuDataPath() {
        return System.getProperty("droiduin.icu");
    }
}
