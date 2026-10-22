// Web 性能基线探针服务（配合同目录 probe.html 使用；取证工具，不参与打包）。
//
// 为什么不用 http-server / 直接开 index.html：
//  1. 需要 Cross-Origin-Isolated（COOP: same-origin + COEP: require-corp）才能调
//     `performance.measureUserAgentSpecificMemory()`——这是唯一能把 wasm 线性内存一并算进去的
//     浏览器 API（`performance.memory` 只含 JS 堆），而 M12/W1 关心的正是「字体字节在两侧各驻留一份」；
//  2. 需要按 Accept-Encoding 动态 brotli/gzip，用来实测「字体外置后再开传输压缩」能省多少
//     （M12/W2 的量化依据）。http-server 两者都做不到。
//
// 用法（先 `cargo hygui web` 出产物）：
//   node scripts/web-probe/serve.js                     # 不压缩：现状基线
//   node scripts/web-probe/serve.js --compress          # brotli：W2 方案对照
//   node scripts/web-probe/serve.js --crate my_app --port 8091
// 然后浏览器（**必须可见的前台窗口**，否则 rAF 被冻结、帧类数据全不可信）打开：
//   http://127.0.0.1:8090/probe.html                    跑相位引擎（空闲/悬停/滚轮/点击/拖拽）
//   http://127.0.0.1:8090/probe.html?mode=raf&cx=..&cy=..&cx2=..&cy2=..   纯 rAF 空闲 vs 重绘对照
// 结果读法：DevTools Console 里搜 `PROBE|`，最后一行 `PROBE|SUMMARY {...}` 即全量；
// 不便开控制台时，标签页标题也会滚动显示同一组压缩数字（p50|p95 形式）。

const http = require('http');
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const argv = process.argv.slice(2);
const flag = (name) => argv.includes('--' + name);
const opt = (name, dft) => {
    const i = argv.indexOf('--' + name);
    return i >= 0 && argv[i + 1] ? argv[i + 1] : dft;
};

const CRATE = opt('crate', 'huiyu-gui-example');
const ROOT = path.resolve(__dirname, '..', '..', 'target', 'web', CRATE);
const PORT = Number(opt('port', 8090));
const COMPRESS = flag('compress');
// 只压「体积大且内容稳定」的两类：字体与 wasm。压 html/js 没意义（几十 KB）。
const COMPRESS_EXT = new Set(['.ttc', '.otf', '.ttf', '.woff', '.woff2', '.wasm']);

const MIME = {
    '.html': 'text/html; charset=utf-8',
    '.js': 'text/javascript; charset=utf-8',
    '.json': 'application/json; charset=utf-8',
    '.wasm': 'application/wasm',
    '.ttc': 'font/collection',
    '.otf': 'font/otf',
    '.ttf': 'font/ttf',
    '.png': 'image/png',
    '.jpg': 'image/jpeg',
};

function pickEncoding(req, ext) {
    if (!COMPRESS || !COMPRESS_EXT.has(ext)) return null;
    const ae = String(req.headers['accept-encoding'] || '');
    if (ae.includes('br')) return 'br';
    if (ae.includes('gzip')) return 'gzip';
    return null;
}

const server = http.createServer((req, res) => {
    const urlPath = decodeURIComponent((req.url || '/').split('?')[0]);
    // 探针页住在本脚本目录里，但它的 `./assets/...` 相对引用要落在产物根上，
    // 故按 URL 挂到 /probe.html，让文档基址与资源基址一致（省去把探针拷进产物目录）。
    const file = urlPath === '/probe.html'
        ? path.join(__dirname, 'probe.html')
        : path.normalize(path.join(ROOT, urlPath === '/' ? 'index.html' : urlPath));
    if (!file.startsWith(ROOT) && !file.startsWith(__dirname)) {
        res.writeHead(403).end('forbidden');
        return;
    }
    fs.readFile(file, (err, buf) => {
        if (err) {
            res.writeHead(404, { 'content-type': 'text/plain' })
                .end('not found: ' + urlPath + '\n产物根 = ' + ROOT + '（先跑 cargo hygui web）');
            return;
        }
        const ext = path.extname(file).toLowerCase();
        const headers = {
            'Content-Type': MIME[ext] || 'application/octet-stream',
            // 取证要的是冷启动数字，一律复核，别让 HTTP 缓存把第二次跑的下成 0ms。
            'Cache-Control': 'no-cache',
            'Cross-Origin-Opener-Policy': 'same-origin',
            'Cross-Origin-Embedder-Policy': 'require-corp',
        };
        const enc = pickEncoding(req, ext);
        let body = buf;
        if (enc === 'br') {
            body = zlib.brotliCompressSync(buf, { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 5 } });
            headers['Content-Encoding'] = 'br';
        } else if (enc === 'gzip') {
            body = zlib.gzipSync(buf, { level: 6 });
            headers['Content-Encoding'] = 'gzip';
        }
        if (enc) headers['Vary'] = 'Accept-Encoding';
        headers['Content-Length'] = body.length;
        res.writeHead(200, headers).end(body);
        console.log(`${urlPath} enc=${enc || 'none'} raw=${buf.length} sent=${body.length}`);
    });
});

server.listen(PORT, '127.0.0.1', () => {
    console.log(`probe server root=${ROOT} port=${PORT} compress=${COMPRESS ? 'brotli' : 'off'}`);
    if (!fs.existsSync(ROOT)) console.log('!! 产物根不存在，先跑：cargo hygui web ' + CRATE);
});
