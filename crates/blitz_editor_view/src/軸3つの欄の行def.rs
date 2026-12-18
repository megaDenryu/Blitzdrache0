//! @explain @coupled 軸3つの欄の行: 値の欄の、見出しと、同じ種類の欄3つ(位置・回転・大きさの x・y・z など)を1行に置く行の記述。
//! 軸の表記は欄の前に添える文字(x・y・z)であり、読み上げの見出しは、画面の読み上げの道具が欄を呼ぶ名前の前半である(軸の表記を後ろに添える)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{インスペクターの欄, 欄の見出し};

/// @explain 軸3つの欄の行とは、見出しと、読み上げの見出しと、軸の表記3つと、3つの軸の欄の組のことである。軸の説明(ポインタを乗せると出す、軸と方角を結ぶ文)は、付けた行だけが持つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 軸3つの欄の行<欄の識別子> {
    見出し: 欄の見出し,
    読み上げの見出し: 欄の見出し,
    軸の表記list: [&'static str; 3],
    欄list: [インスペクターの欄<欄の識別子>; 3],
    軸の説明list: Option<[String; 3]>,
}

impl<欄の識別子: M不変Data> M不変Data for 軸3つの欄の行<欄の識別子> {}
impl<欄の識別子: MValueObject> MValueObject for 軸3つの欄の行<欄の識別子> {}

impl<欄の識別子> 軸3つの欄の行<欄の識別子> {
    pub fn new(見出し: 欄の見出し, 読み上げの見出し: 欄の見出し, 軸の表記list: [&'static str; 3], 欄list: [インスペクターの欄<欄の識別子>; 3]) -> Self {
        Self {
            見出し,
            読み上げの見出し,
            軸の表記list,
            欄list,
            軸の説明list: None,
        }
    }

    /// @contract 軸ごとの説明を付けた行。3つの欄は、ポインタを乗せると、欄のListと同じ順の説明を出す。
    #[must_use]
    pub fn with軸の説明(self, 軸の説明list: [String; 3]) -> Self {
        Self {
            軸の説明list: Some(軸の説明list), ..self
        }
    }

    /// @explain 行の左に出す見出し。
    pub fn 見出し(&self) -> &欄の見出し {
        &self.見出し
    }

    /// @coupled 画面の読み上げの道具が欄を呼ぶ名前の前半。
    pub fn 読み上げの見出し(&self) -> &欄の見出し {
        &self.読み上げの見出し
    }

    /// @contract 欄の前に添える軸の表記。欄のListと同じ順である。
    pub fn 軸の表記list(&self) -> &[&'static str; 3] {
        &self.軸の表記list
    }

    /// @contract 欄の前の軸の説明。欄のListと同じ順であり、付けていなければ無い。
    pub fn 軸の説明list(&self) -> Option<&[String; 3]> {
        self.軸の説明list.as_ref()
    }

    pub fn 欄list(&self) -> &[インスペクターの欄<欄の識別子>; 3] {
        &self.欄list
    }
}
