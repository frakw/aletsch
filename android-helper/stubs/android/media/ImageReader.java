package android.media;
public class ImageReader {
    public static ImageReader newInstance(int width, int height, int format, int images) { return null; }
    public android.view.Surface getSurface() { return null; }
    public Image acquireLatestImage() { return null; }
    public interface OnImageAvailableListener {
        void onImageAvailable(ImageReader reader);
    }
    public void setOnImageAvailableListener(OnImageAvailableListener listener, android.os.Handler handler) {}
}
