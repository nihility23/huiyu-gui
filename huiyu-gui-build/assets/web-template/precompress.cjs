// 部署预压缩旁挂脚本（由 huiyu-gui-build 内嵌，构建 web 产物后交 node 执行）。
// 用 Node 自带 zlib（CommonJS require 可用，不受所在目录 package.json 的 "type" 影响），
// 对首屏文本类资源（html/js/wasm/json/css）与外置字体生成 .br 与 .gz 旁挂文件。
// 服务器据此走 gzip_static / brotli_static（nginx、Caddy encode、Netlify/Vercel 等）直传预压
// 结果，免去运行期压缩 CPU；wasm/字体这类大而稳定的资源首屏下载量通常降到 25–40%。
// 用法：node precompress.cjs <web_root>
const fs = require('fs');
const path = require('path');
const zlib = require('zlib');

const root = process.argv[2];
if (!root) {
    console.error('precompress: 缺少 web_root 参数');
    process.exit(2);
}

// 值得预压缩的扩展名：文本类 + 已知的二进制大资源（wasm/字体）。图片(png/jpg)本身已熵压缩，再压收益近零，跳过。
const COMPRESS_EXT = new Set(['.html', '.js', '.mjs', '.cjs', '.css', '.json', '.wasm',
    '.ttf', '.otf', '.ttc', '.otc', '.woff']);

// 已是旁挂文件（.br/.gz）的跳过后缀，避免自我压缩。
function isSidecar(f) { return f.endsWith('.br') || f.endsWith('.gz'); }

function walk(dir, out) {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
        const p = path.join(dir, e.name);
        if (e.isDirectory()) walk(p, out);
        else if (!isSidecar(e.name) && COMPRESS_EXT.has(path.extname(e.name).toLowerCase())) out.push(p);
    }
    return out;
}

const brotliOpts = { params: { [zlib.constants.BROTLI_PARAM_QUALITY]: 11 } };
const gzipOpts = { level: zlib.constants.Z_BEST_COMPRESSION };

let files;
try { files = walk(root, []); }
catch (err) { console.error('precompress: 遍历失败 ' + err.message); process.exit(1); }

let done = 0, origBytes = 0, compBytes = 0;
for (const f of files) {
    const src = fs.statSync(f);
    const brPath = f + '.br', gzPath = f + '.gz';
    const fresh = (side) => fs.existsSync(side) && fs.statSync(side).mtimeMs >= src.mtimeMs;
    if (fresh(brPath) && fresh(gzPath)) continue; // 旁挂不比源文件旧：视为已压，跳过
    let buf;
    try { buf = fs.readFileSync(f); } catch (e) { console.error('precompress: 读取失败 ' + f + ' ' + e.message); continue; }
    try {
        fs.writeFileSync(brPath, zlib.brotliCompressSync(buf, brotliOpts));
        fs.writeFileSync(gzPath, zlib.gzipSync(buf, gzipOpts));
        // 旁挂 mtime 对齐源文件，使下次未变更的源能被上面的 fresh 判定命中跳过。
        fs.utimesSync(brPath, src.atime, src.mtime);
        fs.utimesSync(gzPath, src.atime, src.mtime);
        done++; origBytes += buf.length;
        compBytes += fs.statSync(brPath).size;
    } catch (e) { console.error('precompress: 写入失败 ' + f + ' ' + e.message); }
}

if (done === 0) { console.log('precompress: 无需新压缩（旁挂均已是最新）'); }
else {
    const pct = origBytes ? Math.round(compBytes / origBytes * 100) : 0;
    console.log('precompress: 已生成 .br/.gz 旁挂 ' + done + ' 个文件，原始 ' +
        (origBytes / 1048576).toFixed(1) + 'MB → brotli ' + (compBytes / 1048576).toFixed(1) +
        'MB（约 ' + pct + '%）');
}
