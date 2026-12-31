package aletsch.app;

import java.util.Locale;

/** The app's words in Chinese or English: as the user chose, else as the device is set. */
final class Words {
    private Words() {}

    /** "zh" or "en" where the user chose; empty: as the device. */
    static volatile String chosen = "";

    static boolean chinese() {
        return "zh".equals(chosen.isEmpty() ? Locale.getDefault().getLanguage() : chosen);
    }

    static String of(String chinese, String english) {
        return chinese() ? chinese : english;
    }
}
