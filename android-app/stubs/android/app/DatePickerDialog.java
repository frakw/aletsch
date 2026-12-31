package android.app;
public class DatePickerDialog extends AlertDialog {
    public interface OnDateSetListener {
        void onDateSet(android.widget.DatePicker view, int year, int month, int dayOfMonth);
    }
    public DatePickerDialog(android.content.Context context, int themeResId, OnDateSetListener listener, int year, int monthOfYear, int dayOfMonth) {}
    public android.widget.DatePicker getDatePicker() { throw new RuntimeException("outline"); }
}
