package aletsch.app;

/**
 * The names of the elements of the rehearsal screen: the ones LINE gives the parts of a chat,
 * so that the reader takes the rehearsal apart as it does a chat of LINE. The numbers are those
 * of `resources.arsc`, which the build writes from the same list (`tools/mkapk.py`).
 */
final class Ids {
    static final int CHATHISTORY_MESSAGE_LIST = 0x7f010000;
    static final int HEADER_TITLE = 0x7f010001;
    static final int CHAT_UI_ROW_SWIPEABLE_FRAMELAYOUT = 0x7f010002;
    static final int CHAT_UI_ROW_DATE_INDICATOR = 0x7f010003;
    static final int CHAT_UI_DATE_INDICATOR_TEXT = 0x7f010004;
    static final int CHAT_UI_ROW_THUMBNAIL = 0x7f010005;
    static final int CHAT_UI_ROW_SENDER = 0x7f010006;
    static final int CHAT_UI_ROW_MESSAGE_LAYOUT = 0x7f010007;
    static final int CHAT_UI_MESSAGE_TEXT = 0x7f010008;
    static final int CHAT_UI_ROW_TIMESTAMP = 0x7f010009;
    static final int CHAT_UI_ROW_SYSTEM_MSG_TEXT = 0x7f01000a;
    static final int CHAT_UI_ROW_IMAGE = 0x7f01000b;
    /** `@drawable/logo` */
    static final int LOGO = 0x7f030000;
    static final int GITHUB = 0x7f030003;
    static final int SUN = 0x7f030004;
    static final int MOON = 0x7f030005;

    private Ids() {}
}
