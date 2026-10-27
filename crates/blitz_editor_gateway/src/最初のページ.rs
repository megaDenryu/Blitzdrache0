//! GET `/` が返す手書きの最小の HTML。変更の通知の WebSocket へつなぎ、起動の印と接続の状態を出し、切れたら再接続し、編集ファイルの一覧を読めたら出す。

use axum::response::Html;

/// 最初のページを返す。
pub(crate) async fn 最初のページを返す() -> Html<&'static str> {
    Html(最初のページのHTML)
}

const 最初のページのHTML: &str = r#"<!doctype html>
<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>エディター(Web)</title>
<style>
:root{color-scheme:light dark;font-family:system-ui,sans-serif}
body{margin:0 auto;max-width:40rem;padding:1rem}
h1{font-size:1.25rem}
dl{display:grid;grid-template-columns:max-content 1fr;gap:.25rem 1rem}
dd{margin:0;overflow-wrap:anywhere}
pre{overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere}
</style></head><body>
<h1>エディター(Web)</h1>
<dl><dt>接続の状態</dt><dd id="接続の状態">つなぐ途中</dd><dt>起動の印</dt><dd id="起動の印">-</dd></dl>
<h2>編集ファイルの一覧</h2><pre id="編集ファイルの一覧">未取得</pre>
<script>
const 状態表示 = document.getElementById('接続の状態');
const 印表示 = document.getElementById('起動の印');
const 一覧表示 = document.getElementById('編集ファイルの一覧');
let 再接続の回数 = 0;
async function 一覧を読む() {
  try {
    const 応答 = await fetch('/api/編集ファイルの一覧');
    if (!応答.ok) { 一覧表示.textContent = '読めない(' + 応答.status + ')'; return; }
    一覧表示.textContent = JSON.stringify(await 応答.json(), null, 2);
  } catch (失敗) { 一覧表示.textContent = '読めない'; }
}
function つなぐ() {
  状態表示.textContent = 再接続の回数 === 0 ? 'つなぐ途中' : '再接続している';
  const 場所 = (location.protocol === 'https:' ? 'wss:' : 'ws:') + '//' + location.host + '/api/変更の通知';
  const 接続 = new WebSocket(場所);
  接続.onopen = () => { 再接続の回数 = 0; 状態表示.textContent = 'つながっている'; };
  接続.onmessage = (出来事) => {
    try {
      const 通知 = JSON.parse(出来事.data);
      if (通知.種類 === '接続した') { 印表示.textContent = 通知.起動の印; }
    } catch (失敗) { /* 読めない通知は、一覧の読み直しだけで扱う */ }
    一覧を読む();
  };
  接続.onclose = () => { 状態表示.textContent = '切れた'; 再接続の回数 += 1; setTimeout(つなぐ, 1000); };
}
つなぐ();
</script></body></html>
"#;
