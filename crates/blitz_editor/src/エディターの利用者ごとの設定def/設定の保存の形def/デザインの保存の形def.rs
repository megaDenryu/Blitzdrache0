//! @explain @purpose デザインの保存の形: 利用者ごとの設定を JSON へ書き出すときの、画面のデザイン(標準かミュシャ風か)の表記。
//! 層4の `画面のデザイン` をそのまま書かず、この境界が持つ保存の形の列挙で書く。保存したファイルの表記を、層4の型の名前を変える作業から切り離すためである。

use blitz_editor_view::画面のデザイン;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum デザインの保存の形 {
    標準,
    ミュシャ風,
}

impl デザインの保存の形 {
    pub(super) const fn from画面のデザイン(デザイン: 画面のデザイン) -> Self {
        match デザイン {
            画面のデザイン::標準 => Self::標準,
            画面のデザイン::ミュシャ風 => Self::ミュシャ風,
        }
    }

    pub(super) const fn into画面のデザイン(self) -> 画面のデザイン {
        match self {
            Self::標準 => 画面のデザイン::標準,
            Self::ミュシャ風 => 画面のデザイン::ミュシャ風,
        }
    }
}
