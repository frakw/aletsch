package android.view;
public class View {
    public interface OnClickListener {
        void onClick(View v);
    }
    public View(android.content.Context context) {}
    public void setId(int id) { throw new RuntimeException("outline"); }
    public void setPadding(int left, int top, int right, int bottom) { throw new RuntimeException("outline"); }
    public void setBackgroundColor(int color) { throw new RuntimeException("outline"); }
    public void setEnabled(boolean enabled) { throw new RuntimeException("outline"); }
    public void setOnClickListener(OnClickListener l) { throw new RuntimeException("outline"); }
    public void setLayoutParams(ViewGroup.LayoutParams params) { throw new RuntimeException("outline"); }
}
