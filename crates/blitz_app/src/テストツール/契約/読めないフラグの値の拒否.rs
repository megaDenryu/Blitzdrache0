//! @purpose @explain 読めないフラグの値が、起動の引数の解析の境界で型付きの失敗になり、失敗の種類が見本ごとに合うことを確認する。
//! 布の参照比較の方式より前に置いた指定の拒否は、値が読めても指定順序で落ちる別の約束なので、別のテストにする。
//! 種類を見本ごとに比べるのは、`is_err` だけでは別の理由で落ちた見本も通ってしまうためである。

use crate::cli::{try_parse引数, 実行の指定の解析Error, 布の参照比較の指定の解析Error, 検収の指定の解析Error, 起動引数の解析Error};
use crate::error::起動Error;

struct 拒否の見本 {
    名前: &'static str,
    引数一覧: &'static [&'static str],
    期待する種類: fn(&起動引数の解析Error) -> bool,
}

#[rustfmt::skip]
fn 見本一覧() -> [拒否の見本; 5] {
    [
        拒否の見本 { 名前: "段差走査の範囲が1つの数", 引数一覧: &["--ibl-step-scan", "81", "--dump-hdr-frame", "target/ibl_step/shot"], 期待する種類: |エラー: &起動引数の解析Error| matches!(エラー, 起動引数の解析Error::実行の指定(実行の指定の解析Error::段差走査範囲不正(_))) },
        拒否の見本 { 名前: "段差走査の範囲が3つの数", 引数一覧: &["--ibl-step-scan", "81,2,3", "--dump-hdr-frame", "target/ibl_step/shot"], 期待する種類: |エラー: &起動引数の解析Error| matches!(エラー, 起動引数の解析Error::実行の指定(実行の指定の解析Error::段差走査範囲不正(_))) },
        拒否の見本 { 名前: "段差走査の範囲に数でない語", 引数一覧: &["--ibl-step-scan", "a,2", "--dump-hdr-frame", "target/ibl_step/shot"], 期待する種類: |エラー: &起動引数の解析Error| matches!(エラー, 起動引数の解析Error::実行の指定(実行の指定の解析Error::段差走査範囲不正(_))) },
        拒否の見本 { 名前: "知らない形の語", 引数一覧: &["--local-visibility-shape", "torus"], 期待する種類: |エラー: &起動引数の解析Error| matches!(エラー, 起動引数の解析Error::検収の指定(検収の指定の解析Error::局所可視性の検収指定不正(_))) },
        拒否の見本 { 名前: "読めない題材の形", 引数一覧: &["--cloth-xpbd-reference", "0", "--cloth-xpbd-reference-shape", "diagonal"], 期待する種類: |エラー: &起動引数の解析Error| matches!(エラー, 起動引数の解析Error::布の参照比較の指定(布の参照比較の指定の解析Error::参照比較の題材の形不正(_))) },
    ]
}

fn 見本の失敗を確認する(見本: &拒否の見本) -> Option<String> {
    let 引数一覧: Vec<String> = 見本.引数一覧.iter().map(|語| (*語).to_string()).collect();
    match try_parse引数(&引数一覧) {
        Err(起動Error::起動引数不正(エラー)) if (見本.期待する種類)(&エラー) => None,
        Err(起動Error::起動引数不正(エラー)) => Some(format!("失敗の種類が違う: {エラー}")),
        Err(他) => Some(format!("引数の失敗ではない: {他}")),
        Ok(要求) => Some(format!("失敗にならず{}を受けた", 要求.呼び名())),
    }
}

#[test]
fn 読めないフラグの値は型付きの失敗になる() {
    let 失敗一覧: Vec<String> = 見本一覧().iter().filter_map(|見本| 見本の失敗を確認する(見本).map(|理由| format!("見本「{}」: {理由}", 見本.名前))).collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}

#[rustfmt::skip]
fn 方式より前の指定の見本一覧() -> [拒否の見本; 2] {
    [
        拒否の見本 { 名前: "曲げを方式より前に置いた", 引数一覧: &["--cloth-xpbd-reference-bending", "1", "--cloth-xpbd-reference", "0"], 期待する種類: |エラー: &起動引数の解析Error| matches!(エラー, 起動引数の解析Error::布の参照比較の指定(布の参照比較の指定の解析Error::布の曲げのコンプライアンス不正(_))) },
        拒否の見本 { 名前: "題材の形を方式より前に置いた", 引数一覧: &["--cloth-xpbd-reference-shape", "horizontal-top-row"], 期待する種類: |エラー: &起動引数の解析Error| matches!(エラー, 起動引数の解析Error::布の参照比較の指定(布の参照比較の指定の解析Error::参照比較の題材の形不正(_))) },
    ]
}

/// @rejected 反証: 方式より前の指定を黙って読み捨てると、曲げを与えたつもりの検収が既定の曲げで通る。
#[test]
fn 方式より前に置いた布の参照比較の指定は型付きの失敗になる() {
    let 失敗一覧: Vec<String> = 方式より前の指定の見本一覧().iter().filter_map(|見本| 見本の失敗を確認する(見本).map(|理由| format!("見本「{}」: {理由}", 見本.名前))).collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
