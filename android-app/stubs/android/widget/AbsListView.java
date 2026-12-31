package android.widget;
public abstract class AbsListView extends AdapterView<ListAdapter> {
    public static class LayoutParams extends android.view.ViewGroup.LayoutParams {
        public LayoutParams(int w, int h) { super(w, h); }
    }
    public AbsListView(android.content.Context context) { super(context); }
    public void setFastScrollEnabled(boolean enabled) { throw new RuntimeException("outline"); }
}
