package com.huiyu.gui.example;

import android.app.Activity;
import android.content.Context;
import android.text.InputType;
import android.util.Log;
import android.view.KeyEvent;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.widget.EditText;

/**
 * 软键盘桥（由 huiyu-gui-build 内嵌模板生成，缺失才补，改此副本即视为自定义）：
 * 自绘 GUI 里 Input/TextArea 不是真实 Android View，键盘需由本类代理弹出并回传文本：
 * <ul>
 *   <li>{@link #show}/{@link #hide}——由 Rust（huiyu-gui-platform-android/src/android_ime.rs）
 *       在 winit 主线程按 {@code Application::ime_mode} 跃迁调用；内部再切回 UI 线程，
 *       在 {@code android.R.id.content} 上懒建一个 1×1 全透明 EditText 代理，
 *       按模式设 inputType（单行/多行/数字/密码）后 requestFocus + showSoftInput；</li>
 *   <li>文本回传——winit 0.30.13 的 Android 后端不实现 InputConnection（NDK 的 AKeyEvent
 *       也没有 unicode 访问器），NativeActivity 默认 BaseInputConnection 的 commitText
 *       会退化成 sendKeyEvent(keycode=UNKNOWN) 被丢弃，故代理 EditText 覆写
 *       {@code onCreateInputConnection}（returnHandled=true）把 commit/preedit/删除/回车
 *       经 {@link #nText} 回投 Rust，转 UiMessage::ImeText 汇入 core 既有编辑链；</li>
 *   <li>与 winit 的协作——建窗时 {@code set_ime_allowed(true)} 会 show_soft_input 一次
 *       （焦点/时机不定）；本类以 ime_mode 为准主动弹/收，两者最终态一致（均作用于同一
 *       窗口 token），不引入 set_ime_allowed(false) 避免禁掉整条 IME 链路。</li>
 * </ul>
 * ⚠ 类名是**固定字面量** {@code com.huiyu.gui.example.HuiyuIme}：Rust 侧经 Activity 运行时类
 * 的 classloader 按此名 loadClass（与 HuiyuActivity 同包，dex 装载即可命中），且 JNI 导出符号
 * {@code Java_com_huiyu_gui_example_HuiyuIme_nText} 由 platform-android 硬编码；
 * 第三方工程勿改此路径与类名，否则软键盘回传断链。
 */
public class HuiyuIme {

    /** 回投类型：commit 文本插入。 */
    private static final int KIND_COMMIT = 0;
    /** 回投类型：preedit 合成串（空串 = 合成结束）。 */
    private static final int KIND_PREEDIT = 1;
    /** 回投类型：删除光标前 n 个字符（text = n 的十进制串）。 */
    private static final int KIND_DELETE = 2;
    /** 回投类型：回车 / 键盘动作键。 */
    private static final int KIND_ENTER = 3;
    /** 回投类型：键盘弹起结果上报（text = "mode:ok" / "mode:fail:原因"，仅进 Rust 日志不编辑）。 */
    private static final int KIND_IME_REPORT = 4;

    /** Rust 导出的 JNI 回投符号（未导出时以 safeText 吞 UnsatisfiedLinkError，仿 nDeliver）。 */
    private static native void nText(int kind, String text);

    /** 安全回投：.so 与模板版本不匹配时丢弃本次输入而非崩掉 UI 线程。 */
    private static void safeText(int kind, String text) {
        try {
            nText(kind, text);
        } catch (Throwable ignored) {
        }
    }

    /** 代理 EditText 全局单例（懒建于 UI 线程）。 */
    private static EditText proxy;

    /** 按模式把焦点落到代理并弹出软键盘；非 UI 线程调用时自动切换。
     * 弹键盘三重保障：SHOW_IMPLICIT（标准隐式）→ SHOW_FORCED（强制）→ toggleSoftInput（终极，
     * 部分 OEM 对 showSoftInput 的隐式/强制均拒绝但 toggle 全局可用）；每步结果经
     * {@code nText(KIND_IME_REPORT)} 回投 Rust 日志，静默失败不再是取证盲区。 */
    public static void show(final Activity activity, final int mode) {
        if (activity == null) {
            Log.w("HuiyuGui", "HuiyuIme.show 无 Activity，丢弃 mode=" + mode);
            return;
        }
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    EditText et = ensureProxy(activity);
                    et.setInputType(inputTypeFor(mode));
                    et.setImeOptions(imeOptionsFor(mode));
                    boolean focused = et.requestFocus();
                    boolean toggled = false;
                    InputMethodManager imm = (InputMethodManager)
                            activity.getSystemService(Context.INPUT_METHOD_SERVICE);
                    boolean ok = imm.showSoftInput(et, InputMethodManager.SHOW_IMPLICIT);
                    if (!ok) {
                        ok = imm.showSoftInput(et, InputMethodManager.SHOW_FORCED);
                        if (!ok) {
                            // toggleSoftInput 为全局操作：键盘已开时再调会收起——而前两次
                            // show 均失败说明此刻未开，toggle 只会弹不会误收。该重载返回 void，
                            // 无布尔结果可查收；报告记 toggled，真机弹没弹由日志/用户侧确认。
                            imm.toggleSoftInput(InputMethodManager.SHOW_FORCED, 0);
                            ok = true;
                            toggled = true;
                        }
                    }
                    String report = ok && !toggled
                            ? "mode=" + mode + ":ok"
                            : (ok ? "mode=" + mode + ":toggled:focused=" + focused
                                  : "mode=" + mode + ":fail:focused=" + focused);
                    Log.i("HuiyuGui", "HuiyuIme.show " + report);
                    safeText(KIND_IME_REPORT, report);
                } catch (Throwable t) {
                    // Activity 非前台/已销毁等：键盘弹不出，由下一次跃迁轮询重试
                    Log.w("HuiyuGui", "HuiyuIme.show 异常：" + t);
                    safeText(KIND_IME_REPORT, "mode=" + mode + ":throw:" + t);
                }
            }
        });
    }

    /** 收起软键盘并释放代理焦点。 */
    public static void hide(final Activity activity) {
        if (activity == null || proxy == null) {
            Log.i("HuiyuGui", "HuiyuIme.hide 跳过：activity/proxy 未就绪");
            return;
        }
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                try {
                    InputMethodManager imm = (InputMethodManager)
                            activity.getSystemService(Context.INPUT_METHOD_SERVICE);
                    boolean ok = false;
                    if (proxy.getWindowToken() != null) {
                        ok = imm.hideSoftInputFromWindow(proxy.getWindowToken(), 0);
                    }
                    if (!ok && activity.getWindow().getDecorView().getWindowToken() != null) {
                        // 代理 token 失效（IME 换过目标窗口）时用窗口级 token 兜底收起
                        ok = imm.hideSoftInputFromWindow(
                                activity.getWindow().getDecorView().getWindowToken(), 0);
                        Log.i("HuiyuGui", "HuiyuIme.hide 代理token未生效，decor token 兜底 ok=" + ok);
                    } else {
                        Log.i("HuiyuGui", "HuiyuIme.hide ok=" + ok);
                    }
                    proxy.clearFocus();
                } catch (Throwable t) {
                    Log.w("HuiyuGui", "HuiyuIme.hide 异常：" + t);
                }
            }
        });
    }

    /** inputType 映射：1=单行文本 2=多行 3=带符号小数数字 4=密码；其余按单行。 */
    private static int inputTypeFor(int mode) {
        switch (mode) {
            case 2:
                return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE;
            case 3:
                return InputType.TYPE_CLASS_NUMBER
                        | InputType.TYPE_NUMBER_FLAG_SIGNED | InputType.TYPE_NUMBER_FLAG_DECIMAL;
            case 4:
                return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD;
            default:
                return InputType.TYPE_CLASS_TEXT;
        }
    }

    /** IME 动作键：多行 Enter 换行（不显示动作键），其余 Done。 */
    private static int imeOptionsFor(int mode) {
        return mode == 2
                ? EditorInfo.IME_FLAG_NO_ENTER_ACTION
                : EditorInfo.IME_ACTION_DONE;
    }

    /** 懒建 1×1 透明代理 EditText 并挂到内容根视图（须在 UI 线程调用）。 */
    private static EditText ensureProxy(Activity activity) {
        if (proxy != null) {
            return proxy;
        }
        proxy = new ProxyEditText(activity);
        // 必须可见且可聚焦，showSoftInput 才会作用于它；用透明底 + 空文 + 无光标把它「藏」起来
        proxy.setBackgroundColor(0x00000000);
        proxy.setText("");
        proxy.setHint("");
        proxy.setCursorVisible(false);
        proxy.setFocusable(true);
        proxy.setFocusableInTouchMode(true);
        android.widget.FrameLayout.LayoutParams lp = new android.widget.FrameLayout.LayoutParams(1, 1);
        ((android.view.ViewGroup) activity.findViewById(android.R.id.content))
                .addView(proxy, lp);
        return proxy;
    }

    /** 代理 EditText：交出可回投的 InputConnection。 */
    private static class ProxyEditText extends EditText {

        ProxyEditText(Context context) {
            super(context);
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo outAttrs) {
            // returnHandled=true：接管 IME 回调，不再走 NativeActivity 默认通道（否则文本被丢）
            return new ProxyConnection(this, false);
        }
    }

    /** InputConnection 转发：镜像到 Rust 侧编辑链；代理本体始终为空。 */
    private static class ProxyConnection extends BaseInputConnection {

        ProxyConnection(EditText target, boolean fullMode) {
            super(target, fullMode);
        }

        @Override
        public boolean commitText(CharSequence text, int newCursorPosition) {
            safeText(KIND_COMMIT, text == null ? "" : text.toString());
            return true;
        }

        @Override
        public boolean setComposingText(CharSequence text, int newCursorPosition) {
            safeText(KIND_PREEDIT, text == null ? "" : text.toString());
            return true;
        }

        @Override
        public boolean finishComposingText() {
            // 空串 = 合成结束（core 侧转 Ime::Preedit(None)）
            safeText(KIND_PREEDIT, "");
            return true;
        }

        @Override
        public boolean deleteSurroundingText(int beforeLength, int afterLength) {
            if (beforeLength > 0) {
                safeText(KIND_DELETE, String.valueOf(beforeLength));
            }
            if (afterLength > 0) {
                safeText(KIND_DELETE, String.valueOf(afterLength));
            }
            return true;
        }

        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            // 物理/键盘删除与回车键以 sendKeyEvent 送达代理，转 Backspace / Enter 语义
            if (event.getAction() == KeyEvent.ACTION_DOWN) {
                int code = event.getKeyCode();
                if (code == KeyEvent.KEYCODE_DEL) {
                    safeText(KIND_DELETE, "1");
                    return true;
                }
                if (code == KeyEvent.KEYCODE_ENTER) {
                    safeText(KIND_ENTER, "");
                    return true;
                }
            }
            return super.sendKeyEvent(event);
        }

        @Override
        public boolean performEditorAction(int actionCode) {
            safeText(KIND_ENTER, "");
            return true;
        }
    }
}
