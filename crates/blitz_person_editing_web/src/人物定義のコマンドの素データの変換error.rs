//! @explain 人物定義のコマンドの素データの変換Error: コマンドの素データを人物定義Commandへ変換できない理由。

use blitz_person_editing_core::{人物の識別子の生成Error, 文字列の生成Error};
use blitz_progress::進行の名前の生成Error;

/// @explain @coupled 人物定義のコマンドの素データの変換Errorとは、コマンドの素データの文字列の欄を、空・空白だけ・改行を含む・識別子の形でない、のどれかのために人物定義Commandの値にできない理由のことである。
/// 番号の範囲の外・無い変える手などの、人物定義の状態を読む判断は、道具のコアが確認する。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 人物定義のコマンドの素データの変換Error {
    /// @explain 名前・設定・台詞などの文字列の欄が、決まりに合わない。
    #[error("{0}")]
    文字列が使えない(#[from] 文字列の生成Error),
    /// @explain キャラのIDが、小文字の16進とハイフンの36文字でない。
    #[error("{0}")]
    識別子が正しくない(#[from] 人物の識別子の生成Error),
    /// @explain 章か時間帯の名前が、空か空白だけである。
    #[error("{0}")]
    章か時間帯の名前が使えない(#[from] 進行の名前の生成Error),
}
