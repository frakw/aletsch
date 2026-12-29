package android.accessibilityservice;
public abstract class AccessibilityService extends android.app.Service {
    public abstract static class GestureResultCallback {
        public void onCompleted(GestureDescription gestureDescription) {}
        public void onCancelled(GestureDescription gestureDescription) {}
    }
    public abstract void onAccessibilityEvent(android.view.accessibility.AccessibilityEvent event);
    public abstract void onInterrupt();
    protected void onServiceConnected() {}
    public final AccessibilityServiceInfo getServiceInfo() { throw new RuntimeException("outline"); }
    public final void setServiceInfo(AccessibilityServiceInfo info) { throw new RuntimeException("outline"); }
    public android.view.accessibility.AccessibilityNodeInfo getRootInActiveWindow() { throw new RuntimeException("outline"); }
    public final boolean dispatchGesture(GestureDescription gesture, GestureResultCallback callback, android.os.Handler handler) { throw new RuntimeException("outline"); }
}
