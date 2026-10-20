//! 日本語の検査の依頼: 1つのファイルの日本語の識別子とコメントを Gemini(agy)に検査させる流れの置き場。流れは2つのコマンドに分かれる。
//!
//! - `cargo xtask gemini-japanese-check`(`依頼の入口def.rs`): 依頼文の雛形を埋め、Gemini を呼び、1回までやり直し、結果が判定結果の型として読めるかを見る。結果のファイルは書き直さない。
//! - `cargo xtask japanese-check-reconcile`(`照らし合わせの入口def.rs`): 結果の JSON の指摘を現物と照らし、照らした結果を書き戻し、規約の観点の外の指摘と新しい観点の案を候補置き場(`_doc/計画/日本語の観点の候補.md`)へ足す。Gemini は呼ばない。
//!
//! 手順は観点外のキモイ日本語チェック員の定義(`.claude/agents/観点外のキモイ日本語チェック員.md`)のとおりであり、判断の要らない作業だけをコードで行う。日本語の良し悪しは Gemini が判定し、コードは判定も対案も変えない。直してよいのは指摘の `場所` の行と、照らし合わせで足す2つの欄だけである。
//! 結果の JSON の形は、依頼文の雛形(`日本語の検査の依頼/依頼文の雛形.txt`)の見本を写した型(`判定結果def.rs`・`指摘def.rs`)が正本である。書き戻す JSON の欄は、型の欄の定義の順に並ぶ。雛形に無い欄は、読むときに捨てる。

#[path = "日本語の検査の依頼/bashの実行ファイルdef.rs"]
pub(crate) mod bashの実行ファイルdef;
#[path = "日本語の検査の依頼/geminiのモデルdef.rs"]
pub(crate) mod geminiのモデルdef;
#[path = "日本語の検査の依頼/geminiの出力def.rs"]
pub(crate) mod geminiの出力def;
#[path = "日本語の検査の依頼/geminiの呼び出しdef.rs"]
pub(crate) mod geminiの呼び出しdef;
#[path = "日本語の検査の依頼/ファイルの原文def.rs"]
pub(crate) mod ファイルの原文def;
#[path = "日本語の検査の依頼/ファイルの表記def.rs"]
pub(crate) mod ファイルの表記def;
#[path = "日本語の検査の依頼/依頼の係def.rs"]
pub(crate) mod 依頼の係def;
#[path = "日本語の検査の依頼/依頼の入口def.rs"]
pub(crate) mod 依頼の入口def;
#[path = "日本語の検査の依頼/依頼の失敗def.rs"]
pub(crate) mod 依頼の失敗def;
#[path = "日本語の検査の依頼/依頼の要約def.rs"]
pub(crate) mod 依頼の要約def;
#[path = "日本語の検査の依頼/依頼文def.rs"]
pub(crate) mod 依頼文def;
#[path = "日本語の検査の依頼/判定結果def.rs"]
pub(crate) mod 判定結果def;
#[path = "日本語の検査の依頼/判定結果のparse_errordef.rs"]
pub(crate) mod 判定結果のparse_errordef;
#[path = "日本語の検査の依頼/命名チェック員との関係def.rs"]
pub(crate) mod 命名チェック員との関係def;
#[path = "日本語の検査の依頼/場所の表記def.rs"]
pub(crate) mod 場所の表記def;
#[path = "日本語の検査の依頼/対象のファイルの表記def.rs"]
pub(crate) mod 対象のファイルの表記def;
#[path = "日本語の検査の依頼/引数def.rs"]
pub(crate) mod 引数def;
#[path = "日本語の検査の依頼/応答を待つ秒数def.rs"]
pub(crate) mod 応答を待つ秒数def;
#[path = "日本語の検査の依頼/指摘def.rs"]
pub(crate) mod 指摘def;
#[path = "日本語の検査の依頼/指摘の区分def.rs"]
pub(crate) mod 指摘の区分def;
#[path = "日本語の検査の依頼/指摘の照らし合わせdef.rs"]
pub(crate) mod 指摘の照らし合わせdef;
#[path = "日本語の検査の依頼/指摘の種類def.rs"]
pub(crate) mod 指摘の種類def;
#[path = "日本語の検査の依頼/検査で読み書きするファイルdef.rs"]
pub(crate) mod 検査で読み書きするファイルdef;
#[path = "日本語の検査の依頼/照らし合わせで足す欄def.rs"]
pub(crate) mod 照らし合わせで足す欄def;
#[path = "日本語の検査の依頼/照らし合わせの係def.rs"]
pub(crate) mod 照らし合わせの係def;
#[path = "日本語の検査の依頼/照らし合わせの入口def.rs"]
pub(crate) mod 照らし合わせの入口def;
#[path = "日本語の検査の依頼/照らし合わせの引数def.rs"]
pub(crate) mod 照らし合わせの引数def;
#[path = "日本語の検査の依頼/照らし合わせの要約def.rs"]
pub(crate) mod 照らし合わせの要約def;
#[path = "日本語の検査の依頼/結果の本文の読み方def.rs"]
pub(crate) mod 結果の本文の読み方def;
#[path = "日本語の検査の依頼/行番号def.rs"]
pub(crate) mod 行番号def;
#[path = "日本語の検査の依頼/観点の候補def.rs"]
pub(crate) mod 観点の候補def;
#[path = "日本語の検査の依頼/観点の候補置き場の原文def.rs"]
pub(crate) mod 観点の候補置き場の原文def;
