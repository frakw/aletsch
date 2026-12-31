package aletsch;

import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.ActivityThread;
import android.app.UiAutomation;
import android.app.UiAutomationConnection;
import android.content.Context;
import android.graphics.Rect;
import android.hardware.display.DisplayManager;
import android.hardware.display.VirtualDisplay;
import android.media.Image;
import android.media.ImageReader;
import android.os.Build;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.Looper;
import android.os.SystemClock;
import android.view.MotionEvent;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityWindowInfo;
import java.io.BufferedOutputStream;
import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.concurrent.TimeoutException;
import java.util.concurrent.atomic.AtomicLong;

/**
 * What the reader of LINE leaves running on an Android device while it reads: it describes the
 * screen and moves a finger over it, as often as it is asked, without being started anew each
 * time. Android's own `uiautomator dump` does the first of these, but takes two seconds for it.
 *
 * It is run with `app_process` by the shell user, like `uiautomator` itself, and is spoken to
 * line by line: `dump <quiet ms> <wait ms>`, `drag <x1> <y1> <x2> <y2> <move ms> <hold ms>`,
 * `second <width> <height> <dpi> <app>`, `picture`, `quit`. The description of the screen also says how far lists have been scrolled since the
 * last `drag`, as far as Android tells (`scrolled`, in pixels, down the list counted as more).
 * `second` opens a screen nobody sees, for that app alone, and answers with its number: from
 * then on that screen is what is described, touched and pictured, and the phone's own is left
 * to its user. It is gone when the helper ends, and Android moves the app back.
 * Each answer is a line `OK <bytes>` followed by that many bytes, or `ERR <why>`.
 */
public final class Helper {
    private static final int TOUCHSCREEN = 0x1002;
    private static final int INCLUDE_NOT_IMPORTANT_VIEWS = 0x2;

    private static final int VIEW_SCROLLED = 0x1000;

    private static final int RETRIEVE_INTERACTIVE_WINDOWS = 0x40;

    private static OutputStream out;
    /** The screen that is worked on: 0 is the phone's own. */
    private static int screen = 0;
    /** The only app looked at on a screen of our own. */
    private static String app;
    private static VirtualDisplay display;
    private static ImageReader pictures;
    /** What the screen of our own showed last. */
    private static Image shown;
    /** How far lists were scrolled since the last drag, and whether Android told at all. */
    private static final AtomicLong scrolled = new AtomicLong();
    private static volatile boolean told = false;

    public static void main(String[] arguments) throws Exception {
        out = new BufferedOutputStream(System.out, 1 << 16);
        // Android 17 makes the handlers of its accessibility client on the main looper, which a
        // program started like this one does not have until it asks for it. Nothing needs this
        // thread to run that looper: what is asked comes back on the helper's own thread.
        if (Looper.getMainLooper() == null) {
            Looper.prepareMainLooper();
        }
        HandlerThread thread = new HandlerThread("aletsch-helper");
        thread.start();
        UiAutomation automation = new UiAutomation(thread.getLooper(), new UiAutomationConnection());
        try {
            automation.connect();
        } catch (Throwable error) {
            answer("ERR " + error);
            System.exit(1);
        }
        try {
            // Everything on screen, not only what Android thinks matters to a screen reader:
            // what `uiautomator dump` gives, too.
            AccessibilityServiceInfo info = automation.getServiceInfo();
            info.flags |= INCLUDE_NOT_IMPORTANT_VIEWS;
            automation.setServiceInfo(info);
            try {
                automation.setOnAccessibilityEventListener(
                        new UiAutomation.OnAccessibilityEventListener() {
                            @Override
                            public void onAccessibilityEvent(AccessibilityEvent event) {
                                try {
                                    if (event.getEventType() == VIEW_SCROLLED) {
                                        // Android 9 and later tell by how much.
                                        scrolled.addAndGet(event.getScrollDeltaY());
                                        told = true;
                                    }
                                } catch (Throwable older) {
                                    // An Android that does not tell.
                                }
                            }
                        });
            } catch (Throwable none) {
                // Without it the reader works the distance out from what it sees.
            }
            answer("OK 0");
            BufferedReader in =
                    new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
            for (String line = in.readLine(); line != null; line = in.readLine()) {
                String[] words = line.trim().split(" +");
                try {
                    if (words[0].equals("dump")) {
                        dump(automation, Long.parseLong(words[1]), Long.parseLong(words[2]));
                    } else if (words[0].equals("drag")) {
                        scrolled.set(0);
                        told = false;
                        drag(automation, words);
                        answer("OK 0");
                    } else if (words[0].equals("second")) {
                        second(automation, thread.getLooper(), words);
                    } else if (words[0].equals("picture")) {
                        picture();
                    } else if (words[0].equals("quit")) {
                        break;
                    } else {
                        answer("ERR unknown: " + words[0]);
                    }
                } catch (Throwable error) {
                    answer("ERR " + String.valueOf(error).replace('\n', ' '));
                }
            }
        } finally {
            if (display != null) {
                display.release();
            }
            try {
                automation.disconnect();
            } catch (Throwable ignored) {
                // Leaving anyway.
            }
        }
        System.exit(0);
    }

    private static void answer(String line) throws Exception {
        out.write((line + "\n").getBytes(StandardCharsets.UTF_8));
        out.flush();
    }

    /** The screen once nothing on it has changed for `quiet` ms, or after `wait` ms at most. */
    private static void dump(UiAutomation automation, long quiet, long wait) throws Exception {
        if (quiet > 0) {
            try {
                automation.waitForIdle(quiet, wait);
            } catch (TimeoutException moving) {
                // Something keeps moving: the screen is described as it is.
            }
        }
        forget(automation);
        AccessibilityNodeInfo root = null;
        for (int tries = 0; tries < 10 && root == null; tries++) {
            root = screen == 0 ? automation.getRootInActiveWindow() : onOurScreen(automation);
            if (root == null) {
                Thread.sleep(100);
            }
        }
        if (root == null && screen == 0) {
            answer("ERR no window to describe");
            return;
        }
        StringBuilder xml = new StringBuilder(1 << 16);
        xml.append("<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation=\"0\"");
        if (told) {
            xml.append(" scrolled=\"").append(scrolled.get()).append('"');
        }
        xml.append('>');
        // The app is not on our screen any more: that it shows nothing there is the answer.
        if (root != null) {
            describe(root, 0, xml);
        }
        xml.append("</hierarchy>");
        byte[] bytes = xml.toString().getBytes(StandardCharsets.UTF_8);
        out.write(("OK " + bytes.length + "\n").getBytes(StandardCharsets.UTF_8));
        out.write(bytes);
        out.flush();
    }

    /** The topmost window of the app on the screen of our own. */
    private static AccessibilityNodeInfo onOurScreen(UiAutomation automation) {
        List<AccessibilityWindowInfo> windows = automation.getWindowsOnAllDisplays().get(screen);
        if (windows != null) {
            for (AccessibilityWindowInfo window : windows) {
                AccessibilityNodeInfo root = window.getRoot();
                if (root != null && app.contentEquals(String.valueOf(root.getPackageName()))) {
                    return root;
                }
            }
        }
        return null;
    }

    /** Open a screen that nobody sees. */
    private static void second(UiAutomation automation, Looper looper, String[] words)
            throws Exception {
        int width = Integer.parseInt(words[1]);
        int height = Integer.parseInt(words[2]);
        // Public, for showing things, with what is put there and nothing else; it takes touches.
        int flags = 1 | 2 | 8 | 64;
        if (Build.VERSION.SDK_INT >= 33) {
            // Trusted, awake and unlocked by itself, and without a sign of the touches.
            flags |= 1 << 10 | 1 << 11 | 1 << 12 | 1 << 13;
        }
        if (Build.VERSION.SDK_INT >= 34) {
            // It has a focus of its own and leaves the phone's screen the keyboard.
            flags |= 1 << 14 | 1 << 16;
        }
        pictures = ImageReader.newInstance(width, height, 1, 3);
        // The latest picture is held and the ones before it are given back, or Android would
        // have nowhere to draw the next.
        pictures.setOnImageAvailableListener(
                new ImageReader.OnImageAvailableListener() {
                    @Override
                    public void onImageAvailable(ImageReader reader) {
                        synchronized (Helper.class) {
                            Image latest = reader.acquireLatestImage();
                            if (latest != null) {
                                if (shown != null) {
                                    shown.close();
                                }
                                shown = latest;
                            }
                        }
                    }
                },
                new Handler(looper));
        // As the shell's own, which is who this program runs as.
        // The class of the context this gives is closed to other programs, so it is not named.
        Object system =
                ActivityThread.class.getMethod("getSystemContext").invoke(ActivityThread.systemMain());
        Context shell = ((Context) system).createPackageContext("com.android.shell", 0);
        display = new DisplayManager(shell)
                .createVirtualDisplay(
                        "aletsch", width, height, Integer.parseInt(words[3]),
                        pictures.getSurface(), flags);
        if (display == null) {
            answer("ERR Android opened no second screen");
            return;
        }
        app = words[4];
        AccessibilityServiceInfo info = automation.getServiceInfo();
        info.flags |= RETRIEVE_INTERACTIVE_WINDOWS;
        // What the user does on the phone's own screen neither counts as a move of the list
        // nor holds up the look at it.
        info.packageNames = new String[] {app};
        automation.setServiceInfo(info);
        screen = display.getDisplay().getDisplayId();
        byte[] number = String.valueOf(screen).getBytes(StandardCharsets.UTF_8);
        out.write(("OK " + number.length + "\n").getBytes(StandardCharsets.UTF_8));
        out.write(number);
        out.flush();
    }

    /** What the screen of our own shows, the way `screencap` writes it: its size, then its dots. */
    private static void picture() throws Exception {
        synchronized (Helper.class) {
            if (shown == null) {
                answer("ERR no picture yet");
                return;
            }
            int width = shown.getWidth();
            int height = shown.getHeight();
            Image.Plane plane = shown.getPlanes()[0];
            ByteBuffer from = plane.getBuffer().duplicate();
            int stride = plane.getRowStride();
            ByteBuffer to = ByteBuffer.allocate(16 + width * height * 4).order(ByteOrder.LITTLE_ENDIAN);
            to.putInt(width).putInt(height).putInt(1).putInt(0);
            for (int y = 0; y < height; y++) {
                from.position(y * stride);
                from.get(to.array(), 16 + y * width * 4, width * 4);
            }
            out.write(("OK " + to.capacity() + "\n").getBytes(StandardCharsets.UTF_8));
            out.write(to.array());
            out.flush();
        }
    }

    /**
     * Android remembers what it was told about the screen, and after a list has moved it may
     * answer from memory. `uiautomator dump` never meets this, being started anew each time.
     */
    private static void forget(UiAutomation automation) {
        try {
            // Android 14 and later.
            UiAutomation.class.getMethod("clearCache").invoke(automation);
            return;
        } catch (Throwable older) {
            // Tried below.
        }
        try {
            Class<?> client = Class.forName("android.view.accessibility.AccessibilityInteractionClient");
            Object instance = client.getMethod("getInstance").invoke(null);
            client.getMethod("clearCache").invoke(instance);
        } catch (Throwable none) {
            // Nothing to forget with: the screen is described as Android has it.
        }
    }

    private static void describe(AccessibilityNodeInfo node, int index, StringBuilder xml) {
        Rect bounds = new Rect();
        node.getBoundsInScreen(bounds);
        xml.append("<node index=\"").append(index).append("\" text=\"");
        escape(node.getText(), xml);
        xml.append("\" resource-id=\"");
        escape(node.getViewIdResourceName(), xml);
        xml.append("\" class=\"");
        escape(node.getClassName(), xml);
        xml.append("\" package=\"");
        escape(node.getPackageName(), xml);
        xml.append("\" content-desc=\"");
        escape(node.getContentDescription(), xml);
        xml.append("\" clickable=\"").append(node.isClickable());
        xml.append("\" scrollable=\"").append(node.isScrollable());
        xml.append("\" selected=\"").append(node.isSelected());
        xml.append("\" bounds=\"[").append(bounds.left).append(',').append(bounds.top).append("][")
                .append(bounds.right).append(',').append(bounds.bottom).append("]\">");
        int count = node.getChildCount();
        for (int at = 0; at < count; at++) {
            AccessibilityNodeInfo child = node.getChild(at);
            if (child == null) {
                continue;
            }
            if (child.isVisibleToUser()) {
                describe(child, at, xml);
            }
            child.recycle();
        }
        xml.append("</node>");
    }

    private static void escape(CharSequence text, StringBuilder xml) {
        if (text == null) {
            return;
        }
        for (int at = 0; at < text.length(); at++) {
            char letter = text.charAt(at);
            switch (letter) {
                case '&': xml.append("&amp;"); break;
                case '<': xml.append("&lt;"); break;
                case '>': xml.append("&gt;"); break;
                case '"': xml.append("&quot;"); break;
                case '\'': xml.append("&apos;"); break;
                case '\n': xml.append("&#10;"); break;
                case '\r': break;
                default:
                    // What XML has no place for is left out.
                    if (letter >= 0x20 || letter == '\t') {
                        xml.append(letter);
                    }
            }
        }
    }

    /**
     * A finger put down, moved in a straight line and held still before it is lifted, so that
     * the list stops where the finger does and does not run on.
     */
    private static void drag(UiAutomation automation, String[] words) throws Exception {
        float x1 = Float.parseFloat(words[1]);
        float y1 = Float.parseFloat(words[2]);
        float x2 = Float.parseFloat(words[3]);
        float y2 = Float.parseFloat(words[4]);
        long move = Long.parseLong(words[5]);
        long hold = Long.parseLong(words[6]);
        long down = SystemClock.uptimeMillis();
        // Only the first and the last touch are waited for: waiting for each one in between
        // makes the finger three times as slow as it was asked to be.
        touch(automation, down, MotionEvent.ACTION_DOWN, x1, y1, true);
        int steps = (int) Math.max(2, move / 12);
        for (int step = 1; step <= steps; step++) {
            sleepUntil(down + move * step / steps);
            float part = (float) step / steps;
            touch(automation, down, MotionEvent.ACTION_MOVE,
                    x1 + (x2 - x1) * part, y1 + (y2 - y1) * part, false);
        }
        for (long held = 20; held <= hold; held += 20) {
            sleepUntil(down + move + held);
            touch(automation, down, MotionEvent.ACTION_MOVE, x2, y2, false);
        }
        touch(automation, down, MotionEvent.ACTION_UP, x2, y2, true);
    }

    private static void sleepUntil(long uptime) throws InterruptedException {
        long left = uptime - SystemClock.uptimeMillis();
        if (left > 0) {
            Thread.sleep(left);
        }
    }

    private static void touch(
            UiAutomation automation, long down, int action, float x, float y, boolean wait) {
        MotionEvent event = MotionEvent.obtain(down, SystemClock.uptimeMillis(), action, x, y, 0);
        event.setSource(TOUCHSCREEN);
        if (screen != 0) {
            event.setDisplayId(screen);
        }
        automation.injectInputEvent(event, wait);
        event.recycle();
    }
}
