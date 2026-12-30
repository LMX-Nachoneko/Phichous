package quad_native;

import android.content.Context;
import android.net.Uri;
import android.view.MotionEvent;
import android.view.Surface;

public abstract class QuadNative {

    static {
        System.loadLibrary("phira");
    }

    private QuadNative() {}

    public static native void initializeContext(Context context);

    public static native void releaseContext();

    public static native void activityOnCreate(Object activity);

    public static native void activityOnResume();

    public static native void activityOnPause();

    public static native void activityOnDestroy();

    public static native void surfaceOnSurfaceCreated(Surface surface);

    public static native void surfaceOnSurfaceDestroyed(Surface surface);

    public static native void surfaceOnSurfaceChanged(Surface surface, int width, int height);


    public static native void surfaceOnTouch(int id, int phase, float x, float y, long time);

    public static native void initializeEnvironment(Context context);

    public static native void prprActivityOnResume();

    public static native void prprActivityOnPause();

    public static native void prprActivityOnDestroy();

    public static native void setDataPath(String path);

    public static native void setTempDir(String path);

    public static native void setDpi(int dpi);

    public static native void setMaxRefreshRate(float refreshRate);


    public static native void setChosenFile(String file);

    public static native void setDeepLink(String url);

    public static native void markImport();

    public static native void markImportRespack();

    public static native void setInputText(String text);

    public static native void preprocessInput(MotionEvent event, float x, float y, boolean z, boolean z2);


    public static native void processExportFd(Uri uri, int fd);
}
