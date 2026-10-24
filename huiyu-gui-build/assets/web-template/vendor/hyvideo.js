// huiyu-gui Web 端播放器适配层（宿主页普通 script，需在 hls.light.min.js / mpegts.js 之后加载）。
//
// 职责：把「HLS / FLV 源」接到已存在的 <video> 元素上——按需创建并销毁 hls.js / mpegts.js 实例，
// 维护「元素 → 播放器实例」的 WeakMap。Rust 侧（platform-web::web_platform.rs）经
// window.__hyguiVideo.attach / detach 调用，自身不感知播放器库 API。
//
// 约定：
//   attach(el, url, 'hls' | 'flv') 返回实际后端名（'hls.js' / 'mpegts.js' / 'native' / 'unsupported'）；
//   FLV 直播源在 URL 末尾加 `#live`（fragment 不参与 HTTP 请求）→ mpegts.js 走直播模式，缺省按点播。
//   detach(el) 幂等：无实例时为空操作。
// 库缺失时的降级：HLS 交浏览器原生（Safari/iOS 自带），FLV 返回 'unsupported'（浏览器无法解 FLV）。
(function () {
    'use strict';
    if (window.__hyguiVideo) return;

    var states = new WeakMap();

    function detach(el) {
        var st = states.get(el);
        if (!st) return;
        states.delete(el);
        if (st.hls) {
            try { st.hls.destroy(); } catch (e) { /* 已销毁 */ }
        }
        if (st.mpegts) {
            try { st.mpegts.destroy(); } catch (e) { /* 已销毁 */ }
        }
        el.removeAttribute('data-hy-player');
    }

    function mark(el, backend) {
        el.setAttribute('data-hy-player', backend);
        return backend;
    }

    // autoplay 属性由 Rust 侧在创建元素时写入；各库在媒体就绪后再补一次 play()，
    // 避免 attach 前 play() 因「尚无 MediaSource」被拒。被自动播放策略拦截时静默忽略。
    function resumeIfAutoplay(el) {
        if (!el.autoplay) return;
        var p = el.play();
        if (p && p.catch) p.catch(function () {});
    }

    function attachHls(el, url) {
        var Hls = window.Hls;
        if (Hls && Hls.isSupported()) {
            var hls = new Hls({ enableWorker: true, lowLatencyMode: false });
            // 致命错误先尝试一次标准恢复（网络重载 / 解码恢复），仍失败则销毁并留诊断属性。
            var recovered = false;
            hls.on(Hls.Events.ERROR, function (_evt, data) {
                if (!data || !data.fatal) return;
                console.warn('[hygui] hls.js 致命错误: ' + data.type + '/' + data.details + ' ' + url);
                if (!recovered) {
                    recovered = true;
                    if (data.type === Hls.ErrorTypes.NETWORK_ERROR) hls.startLoad();
                    else if (data.type === Hls.ErrorTypes.MEDIA_ERROR) hls.recoverMediaError();
                    else hls.destroy();
                } else {
                    hls.destroy();
                    el.setAttribute('data-hy-error', 'hls:' + data.details);
                }
            });
            hls.on(Hls.Events.MANIFEST_PARSED, function () { resumeIfAutoplay(el); });
            hls.loadSource(url);
            hls.attachMedia(el);
            states.set(el, { hls: hls });
            return mark(el, 'hls.js');
        }
        // 无 hls.js 或浏览器不支持 MSE：交原生 <video>（Safari/iOS 可播 HLS；其余浏览器会失败）。
        el.src = url;
        return mark(el, 'native');
    }

    function attachFlv(el, url) {
        var mpegts = window.mpegts;
        if (!mpegts || !mpegts.isSupported()) {
            console.warn('[hygui] FLV 源需要 mpegts.js（宿主页未加载或浏览器不支持 MSE）: ' + url);
            el.setAttribute('data-hy-error', 'flv:unsupported');
            return mark(el, 'unsupported');
        }
        var live = /#live\b/.test(url);
        var player = mpegts.createPlayer(
            { type: 'flv', isLive: live, url: url },
            { enableWorker: true, enableStashBuffer: !live }
        );
        player.on(mpegts.Events.ERROR, function (type, detail) {
            console.warn('[hygui] mpegts.js 错误: ' + type + '/' + detail + ' ' + url);
            el.setAttribute('data-hy-error', 'flv:' + type);
        });
        player.on(mpegts.Events.MEDIA_INFO, function () { resumeIfAutoplay(el); });
        player.attachMediaElement(el);
        player.load();
        states.set(el, { mpegts: player });
        return mark(el, 'mpegts.js');
    }

    window.__hyguiVideo = {
        attach: function (el, url, kind) {
            if (!el || !url) return 'unknown';
            detach(el);
            if (kind === 'hls') return attachHls(el, url);
            if (kind === 'flv') return attachFlv(el, url);
            return 'unknown';
        },
        detach: detach
    };
})();
