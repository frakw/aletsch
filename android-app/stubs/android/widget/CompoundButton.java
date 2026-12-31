package android.widget;
public abstract class CompoundButton extends Button {
    public interface OnCheckedChangeListener {
        void onCheckedChanged(CompoundButton buttonView, boolean isChecked);
    }
    public CompoundButton(android.content.Context context) { super(context); }
    public void setChecked(boolean checked) { throw new RuntimeException("outline"); }
    public boolean isChecked() { throw new RuntimeException("outline"); }
    public void setOnCheckedChangeListener(OnCheckedChangeListener listener) { throw new RuntimeException("outline"); }
}
