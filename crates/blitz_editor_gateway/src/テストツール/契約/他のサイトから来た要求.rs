//! @contract @see 他のサイトから来た要求の契約は、ゲートウェイが、他のサイトの Origin・`Origin: null`・DNS の名前の Host を持つ要求を、HTTP の入口(GET と POST)でも WebSocket の接続でも 403 で断り、Origin が無い要求と Origin が Host と一致する要求を通すことを守る。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「接続の検査」と「回帰テスト」。
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use blitz_editor_web_core::起動の印;
use tokio::sync::broadcast;

use crate::テストツール::契約::テストの一時ディレクトリtest準備::テストの一時ディレクトリを作り直す;
use crate::テストツール::契約::テスト用の接続先のプロジェクトtest準備::テスト用の接続先のプロジェクトを作る;
use crate::テストツール::契約::何も届けない届け先test準備::何も届けない届け先;
use crate::テストツール::契約::手書きの要求test準備::{手書きの要求, 要求の方法, 要求の種類};
use crate::{Webの画面フォルダー, ポートの方式, 動いているゲートウェイ, 待ち受けの設定, 待ち受け範囲};

// @explain @external 日本語の経路は、ブラウザがパーセント符号で送る。`/api/変更の通知` を UTF-8 のバイトごとに符号化したもの。大文字と小文字の両方で送る利用者がいる。
const 変更の通知の符号化した経路: &str = "/api/%E5%A4%89%E6%9B%B4%E3%81%AE%E9%80%9A%E7%9F%A5";
const 変更の通知の小文字で符号化した経路: &str = "/api/%e5%a4%89%e6%9b%b4%e3%81%ae%e9%80%9a%e7%9f%a5";

/// @explain 検査の表の行。入口を足す単位は、`入口一覧` へ1行足すだけでよい(方法・経路・本文を持てる)。
struct 入口 {
    名前: &'static str,
    方法: 要求の方法,
    種類: 要求の種類,
    経路: &'static str,
    本文: Option<&'static str>,
    通ったときの状態の番号: u16,
}

struct 見本 {
    名前: &'static str,
    ホスト: String,
    オリジン: Option<String>,
}

// @explain @purpose @contract コマンドの送信は、検査を通ると何も届けない届け先へ届き、返事が捨てられるため 503 になる。本文は読める JSON にし、本文の検査(422)より先へ進めて入口まで届いたことを状態の番号で見る。
const コマンドの本文: &str = r#"{"基準":{"起動の印":"0","識別子":0,"版":0},"コマンドの列":[]}"#;

#[rustfmt::skip]
fn 入口一覧() -> [入口; 4] {
    [
        入口 { 名前: "HTTP の入口 /", 方法: 要求の方法::Get, 種類: 要求の種類::ふつうの要求, 経路: "/", 本文: None, 通ったときの状態の番号: 200 },
        入口 { 名前: "HTTP の入口 POST /api/コマンド", 方法: 要求の方法::Post, 種類: 要求の種類::ふつうの要求, 経路: "/api/コマンド", 本文: Some(コマンドの本文), 通ったときの状態の番号: 503 },
        入口 { 名前: "WebSocket の接続", 方法: 要求の方法::Get, 種類: 要求の種類::WebSocketの接続, 経路: 変更の通知の符号化した経路, 本文: None, 通ったときの状態の番号: 101 },
        入口 { 名前: "WebSocket の接続(小文字の符号)", 方法: 要求の方法::Get, 種類: 要求の種類::WebSocketの接続, 経路: 変更の通知の小文字で符号化した経路, 本文: None, 通ったときの状態の番号: 101 },
    ]
}

#[rustfmt::skip]
fn 断られる見本一覧(番号: u16) -> [見本; 8] {
    let 自分 = format!("127.0.0.1:{番号}");
    let 別の番号 = 番号.wrapping_add(1);
    [
        見本 { 名前: "他のサイトの Origin", ホスト: 自分.clone(), オリジン: Some("http://evil.example".to_string()) },
        見本 { 名前: "他のサイトの Origin(番号付き)", ホスト: 自分.clone(), オリジン: Some(format!("http://evil.example:{番号}")) },
        見本 { 名前: "番号だけ違う Origin", ホスト: 自分.clone(), オリジン: Some(format!("http://127.0.0.1:{別の番号}")) },
        見本 { 名前: "Origin: null", ホスト: 自分.clone(), オリジン: Some("null".to_string()) },
        見本 { 名前: "DNS の名前の Host と同じ名前の Origin", ホスト: format!("attacker.example:{番号}"), オリジン: Some(format!("http://attacker.example:{番号}")) },
        見本 { 名前: "DNS の名前の Host(Origin 無し)", ホスト: format!("attacker.example:{番号}"), オリジン: None },
        見本 { 名前: "localhost に見せかけた DNS の名前の Host", ホスト: format!("localhost.example:{番号}"), オリジン: None },
        見本 { 名前: "Origin が localhost で Host が IP アドレス", ホスト: 自分, オリジン: Some(format!("http://localhost:{番号}")) },
    ]
}

#[rustfmt::skip]
fn 通る見本一覧(番号: u16) -> [見本; 4] {
    [
        見本 { 名前: "Origin 無しの IP アドレスの Host", ホスト: format!("127.0.0.1:{番号}"), オリジン: None },
        見本 { 名前: "Host と一致する IP アドレスの Origin", ホスト: format!("127.0.0.1:{番号}"), オリジン: Some(format!("http://127.0.0.1:{番号}")) },
        見本 { 名前: "Host と一致する localhost の Origin", ホスト: format!("localhost:{番号}"), オリジン: Some(format!("http://localhost:{番号}")) },
        見本 { 名前: "Host と一致する IPv6 の Origin", ホスト: format!("[::1]:{番号}"), オリジン: Some(format!("http://[::1]:{番号}")) },
    ]
}

#[test]
fn 他のサイトから来た要求は拒まれる() {
    let (通知の送信側, _通知の受信側) = broadcast::channel(8);
    let 設定 = 待ち受けの設定::new(待ち受け範囲::このPCだけ, ポートの方式::ランダム);
    let 画面フォルダー = Webの画面フォルダー::new(テストの一時ディレクトリを作り直す("契約_他のサイト_画面"));
    let ゲートウェイ = 動いているゲートウェイ::try_起動(設定, 起動の印::from今の時刻と乱数の種(), テスト用の接続先のプロジェクトを作る(), Arc::new(何も届けない届け先), 通知の送信側, 画面フォルダー).unwrap();
    let 接続先 = ゲートウェイ.配信のurl().外部の道具へ渡すソケットアドレス();
    let 番号 = ゲートウェイ.配信のurl().ポート番号().番号();
    let mut 失敗一覧 = Vec::new();
    for 入口 in 入口一覧() {
        let 断られる = 断られる見本一覧(番号).into_iter().map(|見本| (見本, 403));
        let 通る = 通る見本一覧(番号).into_iter().map(|見本| (見本, 入口.通ったときの状態の番号));
        for (見本, 期待する状態の番号) in 断られる.chain(通る) {
            let 要求 = 手書きの要求::new(入口.種類, 入口.経路)
                .with方法(入口.方法)
                .with本文(入口.本文.map(str::to_string))
                .withホスト(Some(見本.ホスト.clone()))
                .withオリジン(見本.オリジン.clone());
            let 状態の番号 = 要求.送る(接続先).状態の番号();
            if 状態の番号 != 期待する状態の番号 {
                失敗一覧.push(format!("{}・見本「{}」: 状態の番号が {状態の番号} (期待は {期待する状態の番号})", 入口.名前, 見本.名前));
            }
        }
    }
    ゲートウェイ.止める();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
