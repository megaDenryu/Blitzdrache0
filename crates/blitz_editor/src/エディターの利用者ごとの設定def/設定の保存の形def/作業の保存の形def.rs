//! @explain @purpose @see @contract 作業の保存の形: 利用者ごとの設定が、作業の種類を JSON へ書く名前の表記。
//! 列挙の選択肢の順番号でなく名前の文字列で書くため、選択肢の順を変えても読み違えない。知らない名前は、読む側が内容の壊れたファイルとして断る(説明書「2.9 パネルの並べ方の保存」)。保存したファイルの表記を、層4 の列挙の名前を変える作業から切り離すために、列挙を別に持つ。

use blitz_editor_view::作業の種類Kind;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) enum 作業の保存の形 {
    シーンの作業,
    モデルの作業,
}

impl 作業の保存の形 {
    pub(super) fn from作業(作業: 作業の種類Kind) -> Self {
        match 作業 {
            作業の種類Kind::シーンの作業 => Self::シーンの作業,
            作業の種類Kind::モデルの作業 => Self::モデルの作業,
        }
    }

    pub(super) fn to作業(self) -> 作業の種類Kind {
        match self {
            Self::シーンの作業 => 作業の種類Kind::シーンの作業,
            Self::モデルの作業 => 作業の種類Kind::モデルの作業,
        }
    }
}
