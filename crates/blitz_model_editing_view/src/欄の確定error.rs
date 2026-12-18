//! @explain 欄の確定Error: 利用者が欄で確定した値を、コアの値(元の形の層・鏡像の設定・押し出しの設定・面取りの設定・グループの名前・シェイプキーの強さ)にできない理由。
//! コアの値を作れなかった理由を元の型で保つ。ログに残す文はここで、画面に出す案内は画面に出す理由の実装で書く。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{単位の量の生成Error, 単位変換Error};
use blitz_model_editing_core::{
    シェイプキーの強さの生成Error, 元の形の項目の置き換えError, 利用者が付ける名前の生成Error, 押し出しの設定の生成Error, 鏡像の設定の生成Error, 面取りの設定の生成Error
};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 欄の確定Error {
    /// @contract 欄の値の種類が、その欄に合わない。欄の記述と確定した値の変換が同じ項目から作られているため、起きるのは配線の誤りである。
    値の種類が合わない {
        期待する種類: &'static str,
    },
    /// @explain 長さが有限の単精度の値にできない(倍精度から単精度へ狭めるときと、有限でない値を長さにするときに起きる)。
    長さを単精度へ変えられない(単位変換Error),
    長さを作れない(単位の量の生成Error),
    /// @explain 元の形の層の項目を、確定した値に置き換えられない(範囲の外・値の種類の違い・今の形に無い項目)。
    元の形の項目を置き換えられない(元の形の項目の置き換えError),
    鏡像の設定が範囲の外(鏡像の設定の生成Error),
    軸の名前が選択肢に無い {
        名前: String,
    },
    /// @contract 2つの名前から選ぶ欄で、選んだ名前が、どちらの名前でもない。欄の記述と確定した値の変換が同じ定数から作られているため、起きるのは配線の誤りである。
    選んだ名前が選択肢に無い {
        項目: &'static str,
        名前: String,
    },
    当て先の名前が選択肢に無い {
        名前: String,
    },
    押し出しの設定が範囲の外(押し出しの設定の生成Error),
    面取りの設定が範囲の外(面取りの設定の生成Error),
    グループの名前が使えない(利用者が付ける名前の生成Error),
    /// @contract シェイプキーの強さにできない(単精度へ狭められないか、0以上1以下でない)。
    強さを単精度へ変えられない(単位変換Error),
    シェイプキーの強さにできない(シェイプキーの強さの生成Error),
}

impl M不変Data for 欄の確定Error {}
impl MValueObject for 欄の確定Error {}

impl fmt::Display for 欄の確定Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::値の種類が合わない { 期待する種類 } => write!(f, "欄の値の種類が{期待する種類}ではない"),
            Self::長さを単精度へ変えられない(理由) => write!(f, "長さにできない値である({理由})"),
            Self::長さを作れない(理由) => write!(f, "長さにできない値である({理由})"),
            Self::元の形の項目を置き換えられない(エラー) => write!(f, "{エラー}"),
            Self::鏡像の設定が範囲の外(エラー) => write!(f, "{エラー}"),
            Self::軸の名前が選択肢に無い { 名前 } => write!(f, "軸の名前「{名前}」は選択肢に無い"),
            Self::選んだ名前が選択肢に無い { 項目, 名前 } => write!(f, "{項目}の名前「{名前}」は選択肢に無い"),
            Self::当て先の名前が選択肢に無い { 名前 } => write!(f, "当て先「{名前}」は選択肢に無い"),
            Self::押し出しの設定が範囲の外(エラー) => write!(f, "{エラー}"),
            Self::面取りの設定が範囲の外(エラー) => write!(f, "{エラー}"),
            Self::グループの名前が使えない(エラー) => write!(f, "グループの名前が使えない: {エラー}"),
            Self::強さを単精度へ変えられない(理由) => write!(f, "シェイプキーの強さにできない値である({理由})"),
            Self::シェイプキーの強さにできない(理由) => write!(f, "シェイプキーの強さにできない値である({理由})"),
        }
    }
}

impl From<元の形の項目の置き換えError> for 欄の確定Error {
    fn from(エラー: 元の形の項目の置き換えError) -> Self {
        Self::元の形の項目を置き換えられない(エラー)
    }
}

impl From<鏡像の設定の生成Error> for 欄の確定Error {
    fn from(エラー: 鏡像の設定の生成Error) -> Self {
        Self::鏡像の設定が範囲の外(エラー)
    }
}

impl From<押し出しの設定の生成Error> for 欄の確定Error {
    fn from(エラー: 押し出しの設定の生成Error) -> Self {
        Self::押し出しの設定が範囲の外(エラー)
    }
}

impl From<面取りの設定の生成Error> for 欄の確定Error {
    fn from(エラー: 面取りの設定の生成Error) -> Self {
        Self::面取りの設定が範囲の外(エラー)
    }
}

impl From<単位変換Error> for 欄の確定Error {
    fn from(エラー: 単位変換Error) -> Self {
        Self::長さを単精度へ変えられない(エラー)
    }
}

impl From<単位の量の生成Error> for 欄の確定Error {
    fn from(エラー: 単位の量の生成Error) -> Self {
        Self::長さを作れない(エラー)
    }
}
