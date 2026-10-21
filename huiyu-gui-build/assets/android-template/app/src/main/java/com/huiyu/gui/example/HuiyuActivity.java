package com.huiyu.gui.example;

import android.app.Activity;
import android.app.NativeActivity;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;

/**
 * 壳 Activity（由 huiyu-gui-build 内嵌模板生成，缺失才补，改此副本即视为自定义）：
 * NativeActivity 子类，为 Rust 侧补两块 winit / 纯 Native 壳没有的能力：
 * <ul>
 *   <li>SAF 文件选择——winit 独占 ActivityCallbacks，{@code on_result} 到不了 Rust，
 *       故由本类发起 {@code ACTION_OPEN_DOCUMENT}，在 {@code onActivityResult}
 *       读字节后经 {@link #nDeliver} 回投（符号
 *       {@code Java_com_huiyu_gui_example_HuiyuActivity_nDeliver}
 *       由 huiyu-gui-platform-android 导出）；</li>
 *   <li>CAMERA 运行期授权弹窗——{@code Activity.requestPermissions} 只能在主线程调，
 *       而摄像头采集跑在 Rust 专用线程，故由 {@link #requestCameraPermission} 切线程投递；
 *       采集本身（Camera2 + AImageReader）走 NDK 纯 native，不经本类；</li>
 *   <li>清单里的 activity 由 {@code android.app.NativeActivity} 改指向本类
 *       （同时移除 {@code hasCode=false}，需要 dex 装载本类）。</li>
 * </ul>
 * ⚠ 包名与类名是**固定字面量** {@code com.huiyu.gui.example.HuiyuActivity}：JNI 符号名由它
 * 派生，而 platform-android 侧的导出符号已硬编码该名字，与 gradle 的 namespace/applicationId
 * （{{PKG}}）无关，故第三方工程勿改此路径与类名，否则 SAF 回投断链。
 * lib_name meta-data 机制不变：{@code super.onCreate} 仍按清单加载
 * {@code lib{{CRATE_UNDER}}.so} 并进入 {@code android_main}。
 */
public class HuiyuActivity extends NativeActivity {

    /** startActivityForResult 请求码（与 Rust 侧协议对应，仅内部使用）。 */
    private static final int REQ_PICK = 0x4842;

    /** requestPermissions 请求码（Camera 授权，结果不回投 Rust，见 {@link #requestCameraPermission}）。 */
    private static final int REQ_CAMERA = 0x4843;

    /**
     * 由 Rust 经 JNI 静态调用（可能来自非 UI 线程）：切到主线程拉起 SAF 打开面板。
     */
    public static void openDocument(final Activity activity) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("*/*");
                activity.startActivityForResult(intent, REQ_PICK);
            }
        });
    }

    /**
     * 由 Rust 采集线程经 JNI 静态调用：切到主线程弹出运行期授权框。
     *
     * <p>{@code Activity.requestPermissions} 内部是 FragmentManager 事务（{@code commitNow}），
     * <b>只能在主线程调用</b>，而本项目在 Android 上只有 NativeActivity + 一个后台 UI 消息
     * 循环线程，摄像头 open 又在采集专用线程里等权限，故经本桥 {@code runOnUiThread} 投递。
     * 授权结果无需回投：NativeActivity 不会把 {@code onRequestPermissionsResult} 转发到
     * native，Rust 侧改为轮询 {@code checkSelfPermission} 确认（见
     * huiyu-gui-platform-android/src/android_camera.rs）；此处就地吞掉异常（Activity 非前台/
     * 已销毁），由 Rust 侧轮询超时给出终态提示，不致于让 native 调用栈带着挂起异常返回。
     */
    public static void requestCameraPermission(final Activity activity, final String[] permissions) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    activity.requestPermissions(permissions, REQ_CAMERA);
                } catch (Throwable ignored) {
                    // 非前台/已销毁：Rust 侧轮询超时后会报“权限未授予”
                }
            }
        });
    }

    /**
     * Rust 导出的 JNI 符号回投通道：name/data 任一为 null 表示取消/失败。
     */
    private static native void nDeliver(String name, byte[] data);

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode == REQ_PICK) {
            String name = null;
            byte[] bytes = null;
            if (resultCode == RESULT_OK && data != null && data.getData() != null) {
                Uri uri = data.getData();
                try {
                    InputStream in = getContentResolver().openInputStream(uri);
                    try {
                        ByteArrayOutputStream out = new ByteArrayOutputStream();
                        byte[] chunk = new byte[8192];
                        int n;
                        while ((n = in.read(chunk)) > 0) {
                            out.write(chunk, 0, n);
                        }
                        bytes = out.toByteArray();
                    } finally {
                        in.close();
                    }
                    name = displayName(uri);
                } catch (Throwable t) {
                    name = null;
                    bytes = null;
                }
            }
            nDeliver(name, bytes);
            return;
        }
        super.onActivityResult(requestCode, resultCode, data);
    }

    /** 取 SAF 内容的显示名（供虚拟路径 picked://&lt;name&gt; 与缩略图命名）。 */
    private String displayName(Uri uri) {
        Cursor cursor = null;
        try {
            cursor = getContentResolver().query(
                    uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null);
            if (cursor != null && cursor.moveToFirst()) {
                int idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) {
                    String s = cursor.getString(idx);
                    if (s != null && !s.isEmpty()) {
                        return s;
                    }
                }
            }
        } catch (Throwable ignored) {
            // 查询失败回落 lastPathSegment
        } finally {
            if (cursor != null) {
                cursor.close();
            }
        }
        String last = uri.getLastPathSegment();
        return last != null && !last.isEmpty() ? last : "file";
    }
}
