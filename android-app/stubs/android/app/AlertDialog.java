package android.app;
public class AlertDialog extends Dialog {
    public static class Builder {
        public Builder(android.content.Context context, int themeResId) {}
        public Builder setTitle(CharSequence title) { throw new RuntimeException("outline"); }
        public Builder setMessage(CharSequence message) { throw new RuntimeException("outline"); }
        public Builder setView(android.view.View view) { throw new RuntimeException("outline"); }
        public Builder setItems(CharSequence[] items, android.content.DialogInterface.OnClickListener listener) { throw new RuntimeException("outline"); }
        public Builder setSingleChoiceItems(CharSequence[] items, int checkedItem, android.content.DialogInterface.OnClickListener listener) { throw new RuntimeException("outline"); }
        public Builder setPositiveButton(CharSequence text, android.content.DialogInterface.OnClickListener listener) { throw new RuntimeException("outline"); }
        public Builder setNegativeButton(CharSequence text, android.content.DialogInterface.OnClickListener listener) { throw new RuntimeException("outline"); }
        public AlertDialog show() { throw new RuntimeException("outline"); }
    }
}
