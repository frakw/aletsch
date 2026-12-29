package aletsch.app;

import java.util.Locale;

/** The app's words in Chinese, and in English where the device is set to another language. */
final class Words {
    private Words() {}

    static String of(String chinese, String english) {
        return "zh".equals(Locale.getDefault().getLanguage()) ? chinese : english;
    }
}
