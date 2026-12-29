package android.widget;
public class ListView extends AbsListView {
    public ListView(android.content.Context context) { super(context); }
    public void setAdapter(ListAdapter adapter) { throw new RuntimeException("outline"); }
    public void setSelection(int position) { throw new RuntimeException("outline"); }
}
