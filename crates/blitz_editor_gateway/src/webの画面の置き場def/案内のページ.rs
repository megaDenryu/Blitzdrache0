//! 案内のページ: Web の画面の置き場に最初のページが無いときに、`/` へ状態の番号 200 で返す HTML。
//! 置き場が実行ファイルと同じフォルダの `editor_browser` であることと、開発ではビルドのコマンドを、インストールした版では入れ直すことを書く。
//! 絶対パスは書かない。同じネットワークの機器へ、利用者の名前を含むパスを見せないためである。
//! 注意: 置き場のフォルダの名前は層6が持つ(このクレートは名前を受け取らず置き場だけを受け取る)。案内の文に書く名前は下の定数で持ち、層6の定数との一致を `cargo xtask conform` の定数の一致の検査が確かめる。

use axum::response::{Html, IntoResponse, Response};

/// 案内のページの応答。
pub(super) fn 案内のページの応答() -> Response {
    Html(案内のページのHTML.replace(置き場の名前の差し込み先, 案内に書く置き場の名前)).into_response()
}

const 案内に書く置き場の名前: &str = "editor_browser";
const 置き場の名前の差し込み先: &str = "<置き場の名前>";

const 案内のページのHTML: &str = r#"<!doctype html>
<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>エディター(Web)</title>
<style>
:root{color-scheme:light dark;font-family:system-ui,sans-serif}
body{margin:0 auto;max-width:40rem;padding:1rem;line-height:1.6}
h1{font-size:1.25rem}
code{overflow-wrap:anywhere}
</style></head><body>
<h1>Web の画面が見つからない</h1>
<p>エディターは動いているが、Web の画面のファイルが無い。Web の画面は、エディターの実行ファイルと同じフォルダの下の <code><置き場の名前></code> フォルダから配る。</p>
<h2>開発のとき</h2>
<p>リポジトリで <code>cargo xtask editor-browser</code> を実行すると、Web の画面をビルドして、開発用の実行ファイルの隣へ写す。写した後に、このページを読み直す。</p>
<h2>インストールした版のとき</h2>
<p>インストールが壊れている。エディターを入れ直す。</p>
</body></html>
"#;
