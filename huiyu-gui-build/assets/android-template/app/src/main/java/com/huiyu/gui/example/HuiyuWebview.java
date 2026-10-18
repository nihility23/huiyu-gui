package com.huiyu.gui.example;

import android.app.Activity;
import android.content.Intent;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.Message;
import android.view.ViewGroup;
import android.webkit.JavascriptInterface;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Html 组件原生 WebView 桥（由 huiyu-gui-build 内嵌模板生成，改此副本即视为自定义）：
 * 由 Rust 侧 huiyu-gui-platform-android（feature {@code sys-webview}）经 JNI 静态调用，
 * 把 {@code android.webkit.WebView} 作为原生 View 挂到 NativeActivity 窗口的 content
 * 父容器（{@code android.R.id.content}）上。SurfaceView 挖洞机制保证本 View 恒绘制在
 * Rust 软渲画布之上——与桌面 wry 子窗口叠加语义完全一致（恒最上层、按矩形定位、
 * 自捕获触摸，不参与画布的裁剪/滚动/z-order）。
 *
 * <p>不使用 wry：wry 0.57 的 Android 后端要求 Activity 继承 AppCompatActivity 且
 * 一个 Activity 仅允许一个 WebView 作为内容视图（Tauri“整 app 即网页”模型），与本框架
 * NativeActivity + softbuffer 画布 + 多句柄叠加架构冲突，故直接 JNI 操作框架自带 WebView。</p>
 *
 * <p>线程契约：WebView 的创建与全部操作必须在 Android UI 线程——本类每个静态方法内部
 * 一律 {@code activity.runOnUiThread(...)} 投递；Rust 调用方所在线程（winit 事件循环线程
 * 即 android_native_app_glue 的独立线程）因此不受约束。VIEWS 表只在 UI 线程触碰。</p>
 *
 * <p>key 约定：每个 WebView 以 {@code "<window_id>|<handle>"} 为键（handle = DSL 组件 id，
 * 不含 '|'；Rust 侧按首个分隔符反解 window_id），窗口关闭时 Rust 调
 * {@link #closeWindow} 按 "{@code <wid>|"} 前缀清场，防 WebView 泄漏。</p>
 *
 * <p>事件回投：加载态/标题/ipc/导航/求值结果/历史状态经 {@link #nEvent} 回投 Rust，
 * 符号 {@code Java_com_huiyu_gui_example_HuiyuWebview_nEvent} 由 platform-android 导出。
 * kind 取值与 core HtmlEventKind 一一对应：load|message|navigate|titlechange|evalresult|historystate。</p>
 *
 * ⚠ 包名与类名是**固定字面量** {@code com.huiyu.gui.example.HuiyuWebview}：JNI 符号名由它
 * 派生，platform-android 侧硬编码，与 gradle namespace 无关，第三方工程勿改此路径与类名。
 * 需 {@code android.permission.INTERNET}（清单声明，外链加载用）。minSdk 24 起可用。
 */
public final class HuiyuWebview {

    private HuiyuWebview() {
    }

    /** ipc 兼容注入：对齐 wry 的 window.ipc.postMessage 协议（DSL/网页侧跨平台一致）。 */
    private static final String IPC_SHIM =
            "if(!window.ipc||!window.ipc.postMessage){window.ipc={postMessage:"
                    + "function(m){if(window.__huiyu){__huiyu.postMessage(String(m));}}};}";

    /** 单个 WebView 的桥侧状态（只在 UI 线程访问）。 */
    private static final class Entry {
        final Activity activity;
        final WebView web;
        /** 上次已加载内容签名（isUrl 标记 + 原文），相同则 Upsert 跳过导航只改边界。 */
        String lastContent;
        /** target=_blank / window.open 处置策略：same|deny|external（小写）。 */
        String newWindow = "same";
        /** 导航主机白名单（小写子串，空=不限），语义同桌面 navigation_handler。 */
        List<String> hosts = new ArrayList<>();

        Entry(Activity activity, WebView web) {
            this.activity = activity;
            this.web = web;
        }
    }

    private static final HashMap<String, Entry> VIEWS = new HashMap<>();

    /**
     * Rust 导出的 JNI 符号回投通道：(key, kind, payload)，火后不管。
     * 可能在 UI 线程（WebViewClient 回调）或 WebView JS 线程（@JavascriptInterface）调用，
     * Rust 侧仅做队列投递，无线程约束。
     */
    private static native void nEvent(String key, String kind, String payload);

    /** 幂等创建/更新：不存在则挂新 WebView 并导航；已存在则内容签名比对决定是否重导航、并校正边界。 */
    public static void upsert(final Activity activity, final String key, final boolean isUrl,
                              final String content, final int x, final int y, final int w, final int h,
                              final String newWindow, final String hosts) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                String sig = (isUrl ? "u" : "h") + '\u0000' + content;
                Entry e = VIEWS.get(key);
                if (e == null) {
                    e = create(activity, key, isUrl, content, x, y, w, h);
                    VIEWS.put(key, e);
                } else if (!sig.equals(e.lastContent)) {
                    navigate(e.web, isUrl, content);
                    e.lastContent = sig;
                    applyBounds(e, x, y, w, h);
                } else {
                    applyBounds(e, x, y, w, h);
                }
                e.newWindow = newWindow == null ? "same" : newWindow.toLowerCase();
                e.hosts = parseHosts(hosts);
            }
        });
    }

    /** 仅更新位置尺寸（物理像素，Rust 侧已按窗口 scale_factor 换算）。 */
    public static void setBounds(final Activity activity, final String key,
                                 final int x, final int y, final int w, final int h) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    applyBounds(e, x, y, w, h);
                }
            }
        });
    }

    /** 显示/隐藏（GONE 释放占位；widget 划出视口/不可见时由 Rust 侧下发）。 */
    public static void setVisible(final Activity activity, final String key, final boolean visible) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    e.web.setVisibility(visible ? WebView.VISIBLE : WebView.GONE);
                }
            }
        });
    }

    /** 执行 JS（火后不管）。 */
    public static void evaluate(final Activity activity, final String key, final String js) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    e.web.evaluateJavascript(js, null);
                }
            }
        });
    }

    /** 执行 JS 并把结果（JSON 字面文本）经 @evalresult 回投，语义同 wry evaluate_script_with_callback。 */
    public static void evaluateResult(final Activity activity, final String key, final String js) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    e.web.evaluateJavascript(js, new android.webkit.ValueCallback<String>() {
                        @Override
                        public void onReceiveValue(String value) {
                            nEvent(key, "evalresult", value == null ? "null" : value);
                        }
                    });
                }
            }
        });
    }

    public static void goBack(final Activity activity, final String key) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    e.web.goBack();
                }
            }
        });
    }

    public static void goForward(final Activity activity, final String key) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    e.web.goForward();
                }
            }
        });
    }

    public static void reload(final Activity activity, final String key) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    e.web.reload();
                }
            }
        });
    }

    /** 在当前 WebView 内导航（target=_blank 拦下后的 same 策略路径，不动矩形）。 */
    public static void navigateTo(final Activity activity, final String key, final String url) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    e.web.loadUrl(url);
                }
            }
        });
    }

    /** 查询历史状态，payload 格式与桌面一致：can_back=<bool>,can_forward=<bool>。 */
    public static void queryHistory(final Activity activity, final String key) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Entry e = VIEWS.get(key);
                if (e != null) {
                    nEvent(key, "historystate",
                            "can_back=" + e.web.canGoBack() + ",can_forward=" + e.web.canGoForward());
                }
            }
        });
    }

    /** 销毁单个 WebView（先清内容再 remove+destroy，防 JS 线程残挂）。 */
    public static void close(final Activity activity, final String key) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                destroy(VIEWS.remove(key));
            }
        });
    }

    /** 窗口关闭清场：销毁全部 key 以 prefix（"{@code <wid>|"}）开头的 WebView，防泄漏。 */
    public static void closeWindow(final Activity activity, final String prefix) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                List<String> hit = new ArrayList<>();
                for (Map.Entry<String, Entry> en : VIEWS.entrySet()) {
                    if (en.getKey().startsWith(prefix)) {
                        hit.add(en.getKey());
                    }
                }
                for (String k : hit) {
                    destroy(VIEWS.remove(k));
                }
            }
        });
    }

    // ------------------------------------------------------------------ 内部实现

    private static Entry create(final Activity activity, final String key, boolean isUrl,
                                String content, int x, int y, int w, int h) {
        WebView web = new WebView(activity);
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setDomStorageEnabled(true);
        // 新窗口请求（target=_blank / window.open）走 onCreateWindow  intercept，配合
        // policy 分派；不开 supportMultipleWindows 则这些请求被静默丢弃。
        s.setSupportMultipleWindows(true);
        s.setJavaScriptCanOpenWindowsAutomatically(true);
        // file:/// 本地 html（绝对路径）加载与页内相对资源解析。
        s.setAllowFileAccess(true);

        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                String url = request.getUrl().toString();
                nEvent(key, "navigate", url);
                Entry e = VIEWS.get(key);
                boolean allow = e == null || allowHost(e.hosts, url);
                // true=拦截（越白名单 / 由 policy 另行处置），false=WebView 默认加载
                return !allow;
            }

            @Override
            public void onPageStarted(WebView view, String url, Bitmap favicon) {
                nEvent(key, "load", "started");
                view.evaluateJavascript(IPC_SHIM, null);
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                nEvent(key, "load", "finished");
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (request.isForMainFrame()) {
                    nEvent(key, "load", "error");
                }
            }
        });

        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public void onReceivedTitle(WebView view, String title) {
                if (title != null) {
                    nEvent(key, "titlechange", title);
                }
            }

            @Override
            public boolean onCreateWindow(WebView view, boolean isDialog, boolean isUserGesture, Message msg) {
                // 从不真开新窗：从 WebResourceRequest 取目标 URL 后按 new_window policy 处置。
                String url = null;
                if (msg != null && msg.obj instanceof WebResourceRequest) {
                    Uri u = ((WebResourceRequest) msg.obj).getUrl();
                    if (u != null) {
                        url = u.toString();
                    }
                }
                if (url != null) {
                    final Entry e = VIEWS.get(key);
                    final String target = url;
                    if (e != null) {
                        // 不另发 @navigate：same 分支的 loadUrl 会触发 shouldOverrideUrlLoading 统一回投，
                        // 与桌面（new_window handler 只转 Navigate、事件由 navigation_handler 发出）同式。
                        if ("external".equals(e.newWindow)) {
                            try {
                                activity.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(target)));
                            } catch (Exception ignored) {
                                // 无可用浏览器：吞掉请求
                            }
                        } else if (!"deny".equals(e.newWindow)) {
                            // same（默认）：当前 WebView 内导航
                            e.web.loadUrl(target);
                        }
                    }
                }
                return false;
            }
        });

        // window.ipc.postMessage 桥（IPC_SHIM 注入的 window.ipc 转发到这里；JS 线程调用，仅火后不管）
        web.addJavascriptInterface(new Object() {
            @JavascriptInterface
            public void postMessage(String message) {
                nEvent(key, "message", message == null ? "" : message);
            }
        }, "__huiyu");

        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(Math.max(w, 0), Math.max(h, 0));
        lp.leftMargin = x;
        lp.topMargin = y;
        ViewGroup contentParent = (ViewGroup) activity.findViewById(android.R.id.content);
        contentParent.addView(web, lp);

        Entry e = new Entry(activity, web);
        e.lastContent = (isUrl ? "u" : "h") + '\u0000' + content;
        navigate(web, isUrl, content);
        return e;
    }

    private static void navigate(WebView web, boolean isUrl, String content) {
        if (isUrl) {
            web.loadUrl(content);
        } else {
            // loadDataWithBaseURL 才对 UTF-8 内联 HTML 安全（loadData 的转义是历史坑）
            web.loadDataWithBaseURL(null, content, "text/html; charset=utf-8", "utf-8", null);
        }
    }

    private static void applyBounds(Entry e, int x, int y, int w, int h) {
        FrameLayout.LayoutParams lp = (FrameLayout.LayoutParams) e.web.getLayoutParams();
        lp.width = Math.max(w, 0);
        lp.height = Math.max(h, 0);
        lp.leftMargin = x;
        lp.topMargin = y;
        e.web.setLayoutParams(lp);
    }

    private static void destroy(Entry e) {
        if (e == null) {
            return;
        }
        e.web.stopLoading();
        e.web.loadUrl("about:blank");
        ViewGroup parent = (ViewGroup) e.web.getParent();
        if (parent != null) {
            parent.removeView(e.web);
        }
        e.web.destroy();
    }

    private static List<String> parseHosts(String hosts) {
        List<String> out = new ArrayList<>();
        if (hosts != null) {
            for (String h : hosts.split(",")) {
                String t = h.trim().toLowerCase();
                if (!t.isEmpty()) {
                    out.add(t);
                }
            }
        }
        return out;
    }

    /** 白名单判定：空=放行一切；否则 URL（小写）包含任一域名子串才放行——与桌面 navigation_handler 同式。 */
    private static boolean allowHost(List<String> hosts, String url) {
        if (hosts.isEmpty()) {
            return true;
        }
        String lower = url.toLowerCase();
        for (String d : hosts) {
            if (lower.contains(d)) {
                return true;
            }
        }
        return false;
    }
}
