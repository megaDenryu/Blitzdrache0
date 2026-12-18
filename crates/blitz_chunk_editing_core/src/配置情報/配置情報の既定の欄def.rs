//! @proof @explain @see 配置情報の既定の欄: どの種類の配置情報もインスペクターに出す欄(種類・識別子・定義・名前・位置・回転・大きさ)の識別子と、その見出し。
//! 回転と大きさの欄のうちどの軸の欄を出すかは、種類が選んだ回転と大きさの型が決める。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「インスペクター」の1。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{インスペクターの欄, 欄の値, 欄の見出し};

use crate::座標軸;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 配置情報の既定の欄 {
    /// @contract 種類の表示名(読むだけ)。
    種類,
    /// @contract 識別子(読むだけ)。
    識別子,
    /// @contract 定義の表示名(読むだけ)。
    定義,
    名前,
    /// @explain 位置の、軸の成分(メートル)。
    位置(座標軸),
    /// @explain 回転の、軸のまわりの角度(度)。
    回転(座標軸),
    /// @explain 大きさの、軸の倍率。
    大きさ(座標軸),
}

impl M不変Data for 配置情報の既定の欄 {}
impl MValueObject for 配置情報の既定の欄 {}

impl 配置情報の既定の欄 {
    pub fn 見出し(self) -> 欄の見出し {
        match self {
            Self::種類 => 欄の見出し::from表記("種類"),
            Self::識別子 => 欄の見出し::from表記("識別子"),
            Self::定義 => 欄の見出し::from表記("定義"),
            Self::名前 => 欄の見出し::from表記("名前"),
            Self::位置(軸) => 欄の見出し::from表記(format!("位置 {}(メートル)", 軸.表記())),
            Self::回転(軸) => 欄の見出し::from表記(format!("回転 {}(度)", 軸.表記())),
            Self::大きさ(軸) => 欄の見出し::from表記(format!("大きさ {}(倍)", 軸.表記())),
        }
    }

    pub fn to書き換えられる欄(self, 値: 欄の値) -> インスペクターの欄<Self> {
        インスペクターの欄::from書き換えられる値(self.見出し(), self, 値)
    }

    pub fn to読むだけの欄(self, 値: 欄の値) -> インスペクターの欄<Self> {
        インスペクターの欄::from読むだけの値(self.見出し(), self, 値)
    }
}
