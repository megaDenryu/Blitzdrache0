//! @explain 実行の指定(起動モード・計画・遊ぶゲーム・シーン)の引数の解析で返す型付きエラー。
//! `スモーク不正`は、引数は読めたが、描画機会の数を決めるほかの指定と重なるか、選んだ計画がスモークの計画の長さを持たない場合を表す。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 実行の指定の解析Error {
    #[error("--frames引数が不正だった: {0}")]
    フレーム数不正(String),
    #[error("--smoke引数が不正だった: {0}")]
    スモーク不正(String),
    #[error("--ibl-step-scan引数が不正だった: {0}")]
    段差走査範囲不正(String),
    #[error("--game引数が不正だった: {0}")]
    遊ぶゲーム不正(String),
    #[error("--scene引数が不正だった: {0}")]
    シーン名不正(String),
}
