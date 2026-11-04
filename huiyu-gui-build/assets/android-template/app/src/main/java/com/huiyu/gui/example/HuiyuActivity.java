package com.huiyu.gui.example;

import android.app.Activity;
import android.app.NativeActivity;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import android.util.Log;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * 壳 Activity（由 huiyu-gui-build 内嵌模板生成，缺失才补，改此副本即视为自定义）：
 * NativeActivity 子类，为 Rust 侧补两块 winit / 纯 Native 壳没有的能力：
 * <ul>
 *   <li>SAF 文件选择——winit 独占 ActivityCallbacks，{@code on_result} 到不了 Rust，
 *       故由本类发起 {@code ACTION_OPEN_DOCUMENT}（打开）/{@code ACTION_OPEN_DOCUMENT_TREE}
 *       （目录）/{@code ACTION_CREATE_DOCUMENT}（保存），支持 MIME 过滤与多选，在
 *       {@code onActivityResult} 读字节后经 {@link #nDeliver} 按模式回投（符号
 *       {@code Java_com_huiyu_gui_example_HuiyuActivity_nDeliver}
 *       由 huiyu-gui-platform-android 导出）；保存产出的可写 uri 经 {@link #writeDocument} 落字节；</li>
 *   <li>运行期权限弹窗（CAMERA / RECORD_AUDIO）——{@code Activity.requestPermissions} 只能在主线程调，
 *       而采集（Camera2 / AAudio）跑在 Rust 专用线程，故由 {@link #requestRuntimePermissions} 切线程投递；
 *       采集本身走 NDK 纯 native，不经本类；</li>
 *   <li>清单里的 activity 由 {@code android.app.NativeActivity} 改指向本类
 *       （同时移除 {@code hasCode=false}，需要 dex 装载本类）。</li>
 * </ul>
 * ⚠ 包名与类名是**固定字面量** {@code com.huiyu.gui.example.HuiyuActivity}：JNI 符号名由它
 * 派生，而 platform-android 侧的导出符号已硬编码该名字，与 gradle 的 namespace/applicationId
 * （com.huiyu.gui.example）无关，故第三方工程勿改此路径与类名，否则 SAF 回投断链。
 * lib_name meta-data 机制不变：{@code super.onCreate} 仍按清单加载
 * {@code lib{{CRATE_UNDER}}.so} 并进入 {@code android_main}。
 */
public class HuiyuActivity extends NativeActivity {

    static {
        // 关键：本类是 NativeActivity，lib_name 机制由 native 层 dlopen 加载 Rust 库，
        // 不会把库注册进当前 ClassLoader 的已加载表；ART 解析 Java native 方法
        // （{@link #nDeliver}、HuiyuIme.nText 等 Java→Rust 回投符号）只查该表，部分 ROM
        // 直接报 UnsatisfiedLinkError（OPPO 真机实证；模拟器 ART 宽容故能成）。这里显式
        // loadLibrary 把同一 .so 注册进 ClassLoader：重复 dlopen 返回同一句柄，开销为零，
        // 且早于 super.onCreate 完成，不影响 NativeActivity 自身的入口查找。
        // ⚠ 库名必须与清单 android.app.lib_name 一致（此处由模板变量 {{CRATE_UNDER}} 渲染，
        // 即 lib{{CRATE_UNDER}}.so）。早期模板把示例工程名 huiyu_gui_example 写死在这里，
        // 第三方工程改名后 dlopen 找不到库，表现为“点开即闪退”。异常在此吞掉：真不匹配时
        // 退化为「能启动、SAF 回投失效」，而不是启动崩溃。
        try {
            System.loadLibrary("{{CRATE_UNDER}}");
        } catch (Throwable t) {
            Log.e("HuiyuGui", "HuiyuActivity 静态块加载 lib{{CRATE_UNDER}}.so 失败"
                    + "（清单 android.app.lib_name 是否与之一致？），SAF 回投将不可用", t);
        }
    }

    /** startActivityForResult 请求码（与 Rust 侧协议对应，仅内部使用）。 */
    private static final int REQ_PICK = 0x4842;

    /** requestPermissions 请求码（运行期权限授权，结果不回投 Rust，见 {@link #requestRuntimePermissions}）。 */
    private static final int REQ_PERM = 0x4844;

    /** 选择面板模式：打开（文件）。 */
    private static final int MODE_OPEN = 0;
    /** 选择面板模式：目录。 */
    private static final int MODE_DIR = 1;
    /** 选择面板模式：保存。 */
    private static final int MODE_SAVE = 2;

    /** 当前在途面板模式（同一时刻仅一个面板，onActivityResult 据此解析负载）。
     *  volatile：由 Rust 线程写入（openDocument）、UI 线程读取（onActivityResult），需保证可见性。 */
    private static volatile int sMode = MODE_OPEN;

    /**
     * 由 Rust 经 JNI 静态调用（可能来自非 UI 线程）：切到主线程按 {@code mode} 拉起 SAF 面板。
     *
     * @param mimeCsv  逗号分隔的 MIME 类型串（空则不过滤，Java 侧拆分）；打开/保存模式使用
     * @param multiple 打开模式是否允许多选
     * @param mode     {@link #MODE_OPEN}/{@link #MODE_DIR}/{@link #MODE_SAVE}
     * @param arg      保存模式的建议文件名（其余模式忽略）
     */
    public static void openDocument(final Activity activity, final String mimeCsv,
                                    final boolean multiple, final int mode, final String arg) {
        sMode = mode;
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    // 分段取证面包屑（诊断「选完图没回显」）：面板确实拉起才可能有后续回投；
                    // 若无此行而 Rust 侧报了超 180s 未回投，断点在 Java UI 线程未执行本 Runnable。
                    Log.i("HuiyuGui", "HuiyuActivity.openDocument 拉起 SAF 面板 mode=" + mode
                            + " multiple=" + multiple + " mimes=" + mimeCsv);
                    String[] mimeTypes = splitMimes(mimeCsv);
                    Intent intent;
                    if (mode == MODE_DIR) {
                        intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
                    } else if (mode == MODE_SAVE) {
                        intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
                        intent.addCategory(Intent.CATEGORY_OPENABLE);
                        intent.setType(firstOrNull(mimeTypes));
                        if (arg != null && !arg.isEmpty()) {
                            intent.putExtra(Intent.EXTRA_TITLE, arg);
                        }
                    } else {
                        intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                        intent.addCategory(Intent.CATEGORY_OPENABLE);
                        intent.setType("*/*");
                        if (mimeTypes.length > 0) {
                            intent.putExtra(Intent.EXTRA_MIME_TYPES, mimeTypes);
                        }
                        intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, multiple);
                    }
                    activity.startActivityForResult(intent, REQ_PICK);
                } catch (Throwable t) {
                    // 无法拉起（非前台/无 Activity）：以取消回投，避免 Rust 侧 future 挂起
                    Log.w("HuiyuGui", "HuiyuActivity.openDocument 拉起面板失败，按取消回投", t);
                    safeDeliver(3, null, null, null);
                }
            }
        });
    }

    /** 逗号分隔 MIME 串拆数组（null/空 → 空数组）。 */
    private static String[] splitMimes(String csv) {
        if (csv == null || csv.isEmpty()) {
            return new String[0];
        }
        java.util.ArrayList<String> v = new java.util.ArrayList<String>();
        for (String p : csv.split(",")) {
            String s = p.trim();
            if (!s.isEmpty()) {
                v.add(s);
            }
        }
        return v.toArray(new String[0]);
    }

    /** 取 MIME 数组首项；空则回退通配 MIME（保存面板 setType 需单一类型）。 */
    private static String firstOrNull(String[] mimes) {
        return (mimes != null && mimes.length > 0) ? mimes[0] : "*/*";
    }

    /**
     * 由 Rust 采集线程经 JNI 静态调用：切到主线程弹出运行期授权框（Camera 专用入口，保留兼容）。
     *
     * @deprecated 新代码请用 {@link #requestRuntimePermissions}（同一实现，权限名参数化）。
     */
    @Deprecated
    public static void requestCameraPermission(final Activity activity, final String[] permissions) {
        requestRuntimePermissions(activity, permissions);
    }

    /**
     * 通用运行期权限申请桥（由 Rust 经 JNI 静态调用）：切到主线程弹出授权框。
     *
     * <p>{@code Activity.requestPermissions} 内部是 FragmentManager 事务（{@code commitNow}），
     * <b>只能在主线程调用</b>，而本项目在 Android 上只有 NativeActivity + 一个后台 UI 消息
     * 循环线程，采集（Camera2 / AAudio）又在专用线程里等权限，故经本桥 {@code runOnUiThread} 投递。
     * 权限名由调用方传入（CAMERA / RECORD_AUDIO …）；授权结果无需回投：NativeActivity 不会把
     * {@code onRequestPermissionsResult} 转发到 native，Rust 侧改为轮询 {@code checkSelfPermission}
     * 确认（见 huiyu-gui-platform-android/src/permissions.rs）；此处就地吞掉异常（Activity 非前台/
     * 已销毁），由 Rust 侧轮询超时给出终态提示。
     */
    public static void requestRuntimePermissions(final Activity activity, final String[] permissions) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    activity.requestPermissions(permissions, REQ_PERM);
                } catch (Throwable ignored) {
                    // 非前台/已销毁：Rust 侧轮询超时后会报“权限未授予”
                }
            }
        });
    }

    /**
     * Rust 导出的 JNI 符号回投通道：{@code kind} 0=打开(names/datas 对齐数组), 1=目录(extra=tree uri),
     * 2=保存(extra=可写 uri), 3=取消。
     */
    private static native void nDeliver(int kind, String[] names, byte[][] datas, String extra);

    /**
     * 回投的安全包装：{@link #nDeliver} 是 native 方法，壳与 .so 版本不匹配（符号未导出）
     * 时会抛 {@link UnsatisfiedLinkError}；异常若从 onActivityResult / openDocument 递出，
     * 会直接终止进程（表现为点开文件就闪退）。这里吞掉异常——牺牲一次回投（Rust 侧按取消
     * 结束）换取不崩溃。
     * ⚠ 吞异常必须留痕（logcat tag 与 Rust 侧统一 HuiyuGui）：否则「选完图没回显、再点
     * 没反应」这类断链在真机上完全不可见，只能靠此处堆栈定位壳 dex 与 .so 版本漂移。
     */
    private static void safeDeliver(int kind, String[] names, byte[][] datas, String extra) {
        try {
            nDeliver(kind, names, datas, extra);
        } catch (Throwable t) {
            Log.e("HuiyuGui", "HuiyuActivity.nDeliver 回投失败（kind=" + kind
                    + "）：壳 dex 与 .so 可能版本不匹配，本次选择结果丢失", t);
        }
    }

    /**
     * 由 Rust 经 JNI 静态调用：把 {@code data} 写入 {@code uri} 指向的文档（保存面板产出的可写 uri）。
     * 成功返回 true；异常（无权限/IO）返回 false，由 Rust 侧回报。
     */
    public static boolean writeDocument(final Activity activity, final String uri, final byte[] data) {
        try {
            OutputStream os = activity.getContentResolver().openOutputStream(Uri.parse(uri), "wt");
            try {
                os.write(data);
            } finally {
                os.close();
            }
            return true;
        } catch (Throwable t) {
            return false;
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        if (requestCode == REQ_PICK) {
            // 分段取证面包屑：若连此行都没有而面板确实弹过（有 openDocument 行），则 SAF 面板
            // 期间 Activity 被重建/杀死，回调静默丢失——Rust 侧靠 180s 超时自愈收尾。
            Log.i("HuiyuGui", "HuiyuActivity.onActivityResult REQ_PICK resultCode=" + resultCode
                    + " mode=" + sMode + " data=" + (data == null ? "null" : "ok"));
            if (sMode == MODE_DIR) {
                Uri tree = (resultCode == RESULT_OK && data != null) ? data.getData() : null;
                if (tree != null) {
                    try {
                        getContentResolver().takePersistableUriPermission(tree,
                                Intent.FLAG_GRANT_READ_URI_PERMISSION);
                    } catch (Throwable ignored) {
                    }
                }
                safeDeliver(tree != null ? 1 : 3, null, null, tree != null ? tree.toString() : null);
                return;
            }
            if (sMode == MODE_SAVE) {
                Uri save = (resultCode == RESULT_OK && data != null) ? data.getData() : null;
                safeDeliver(save != null ? 2 : 3, null, null, save != null ? save.toString() : null);
                return;
            }
            // 打开模式：收集单/多 URIs，逐个读字节 + 取显示名
            java.util.ArrayList<Uri> uris = collectUris(resultCode, data);
            if (uris.isEmpty()) {
                safeDeliver(3, null, null, null);
                return;
            }
            String[] names = new String[uris.size()];
            byte[][] datas = new byte[uris.size()][];
            for (int i = 0; i < uris.size(); i++) {
                Uri uri = uris.get(i);
                names[i] = displayName(uri);
                try {
                    datas[i] = readBytes(uri);
                } catch (Throwable t) {
                    // 大图 OOM/权限失效等：置空后 Rust 侧跳过该项。留痕供定位「选了却没回显」。
                    Log.w("HuiyuGui", "HuiyuActivity 读取选中文件失败：" + names[i], t);
                    datas[i] = new byte[0];
                }
            }
            safeDeliver(0, names, datas, null);
            return;
        }
        super.onActivityResult(requestCode, resultCode, data);
    }

    /** 分段取证：Activity 创建/销毁面包屑。SAF 面板期间若出现 destroy→create 序列，
     *  即坐实「旧实例死亡、onActivityResult 丢失」的断链场景（进程未死、Rust 态还在，
     *  表现正是没回显且 pick_token 卡在途）。 */
    @Override
    protected void onCreate(android.os.Bundle savedInstanceState) {
        Log.i("HuiyuGui", "HuiyuActivity.onCreate（实例=" + Integer.toHexString(System.identityHashCode(this))
                + " 恢复=" + (savedInstanceState != null) + "）");
        super.onCreate(savedInstanceState);
    }

    @Override
    protected void onDestroy() {
        Log.w("HuiyuGui", "HuiyuActivity.onDestroy（实例=" + Integer.toHexString(System.identityHashCode(this)) + "）");
        super.onDestroy();
    }

    /** 从结果 Intent 收集选中 URIs（兼容多选 ClipData 与单选 getData）。 */
    private java.util.ArrayList<Uri> collectUris(int resultCode, Intent data) {
        java.util.ArrayList<Uri> out = new java.util.ArrayList<Uri>();
        if (resultCode != RESULT_OK || data == null) {
            return out;
        }
        try {
            android.content.ClipData cd = data.getClipData();
            if (cd != null) {
                for (int i = 0; i < cd.getItemCount(); i++) {
                    Uri u = cd.getItemAt(i).getUri();
                    if (u != null) {
                        out.add(u);
                    }
                }
            } else if (data.getData() != null) {
                out.add(data.getData());
            }
        } catch (Throwable ignored) {
        }
        return out;
    }

    /** 读 SAF 内容全部字节。 */
    private byte[] readBytes(Uri uri) throws java.io.IOException {
        InputStream in = getContentResolver().openInputStream(uri);
        try {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] chunk = new byte[8192];
            int n;
            while ((n = in.read(chunk)) > 0) {
                out.write(chunk, 0, n);
            }
            return out.toByteArray();
        } finally {
            in.close();
        }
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
