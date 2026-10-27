//! TypeScriptの本文が、番号を number で書き、名前を書かない和と中身だけの構造体を JSON と同じ形で書くことを、実装の途中で確かめる足場テスト。マージの前に消す。

use crate::{TypeScriptの本文, 保存先の一覧の返事, 基準, 変更の通知, 編集ファイルの変更の通知, 編集ファイルの版の番号, 道具の保存先List};

#[test]
fn 番号をnumberで書き変更の通知の中身を基準と保存の状態の形で書く() {
    let 本文 = TypeScriptの本文::new()
        .with型の宣言::<編集ファイルの版の番号>()
        .with型の宣言::<基準>()
        .with型の宣言::<編集ファイルの変更の通知>()
        .with型の宣言::<変更の通知>()
        .with型の宣言::<道具の保存先List>()
        .with型の宣言::<保存先の一覧の返事>()
        .本文;
    println!("{本文}");
    assert!(本文.contains("export type 編集ファイルの版の番号 = number;"), "{本文}");
    assert!(!本文.contains("bigint"), "{本文}");
    assert!(本文.contains("export type 編集ファイルの変更の通知 = {"), "{本文}");
    assert!(!本文.contains("基準と保存の状態: 基準と保存の状態"), "{本文}");
    assert!(本文.contains("拡張子: 拡張子の表記"), "{本文}");
    assert!(本文.contains("\"種類\": \"編集ファイルが変わった\""), "{本文}");
}
