//! 欄の確定Error: 利用者が欄で確定した値を、コアの値(箱の寸法・鏡に映す設定・押し出しの設定・面取りの設定・グループの名前)にできない理由。
//! 理由は、利用者へ見せる日本語の文であり、層6がお知らせ欄の失敗のお知らせにする(`ファイルを映すパネルが求める操作::入力を断った`)。コアの値を作る関数が受け付けなかった理由は、その関数の文をそのまま持つ。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{単位の量の生成Error, 単位変換Error};
use blitz_model_editing_core::{グループの名前の生成Error, 押し出しの設定の生成Error, 箱の分割数の生成Error, 箱の寸法の生成Error, 鏡に映す設定の生成Error, 面取りの設定の生成Error};

/// 欄の確定Errorとは、利用者が欄で確定した値を、箱の寸法・鏡に映す設定・押し出しの設定・面取りの設定・グループの名前のどれかにできない理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 欄の確定Error {
    /// 欄の値の種類が、その欄に合わない。欄の記述と確定した値の変換が同じ項目から作られているため、起きるのは配線の誤りである。
    値の種類が合わない { 期待する種類: &'static str },
    /// 長さが有限の単精度の値にできない(倍精度から単精度へ狭めるときと、有限でない値を長さにするときに起きる)。
    長さを作れない { 理由: String },
    /// 箱の分割数が範囲の外である。
    箱の分割数が範囲の外(箱の分割数の生成Error),
    /// 箱の寸法が範囲の外である。
    箱の寸法が範囲の外(箱の寸法の生成Error),
    /// 鏡に映す設定が範囲の外である。
    鏡に映す設定が範囲の外(鏡に映す設定の生成Error),
    /// 選んだ軸の名前が、選べる名前に無い。
    軸の名前が選べる名前に無い { 名前: String },
    /// 選んだ当て先の名前が、選べる名前に無い。
    当て先の名前が選べる名前に無い { 名前: String },
    /// 押し出しの距離が範囲の外である。
    押し出しの設定が範囲の外(押し出しの設定の生成Error),
    /// 面取りの幅が範囲の外である。
    面取りの設定が範囲の外(面取りの設定の生成Error),
    /// グループの名前が使えない。
    グループの名前が使えない(グループの名前の生成Error),
    /// シェイプキーの強さにできない(単精度へ狭められないか、0以上1以下でない)。
    シェイプキーの強さにできない { 理由: String },
}

impl M不変Data for 欄の確定Error {}
impl MValueObject for 欄の確定Error {}

impl fmt::Display for 欄の確定Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::値の種類が合わない { 期待する種類 } => write!(f, "欄の値の種類が{期待する種類}の欄に合わない"),
            Self::長さを作れない { 理由 } => write!(f, "長さにできない値である({理由})"),
            Self::箱の分割数が範囲の外(誤り) => write!(f, "{誤り}"),
            Self::箱の寸法が範囲の外(誤り) => write!(f, "{誤り}"),
            Self::鏡に映す設定が範囲の外(誤り) => write!(f, "{誤り}"),
            Self::軸の名前が選べる名前に無い { 名前 } => write!(f, "軸の名前「{名前}」は選べる名前に無い"),
            Self::当て先の名前が選べる名前に無い { 名前 } => write!(f, "当て先「{名前}」は選べる名前に無い"),
            Self::押し出しの設定が範囲の外(誤り) => write!(f, "{誤り}"),
            Self::面取りの設定が範囲の外(誤り) => write!(f, "{誤り}"),
            Self::グループの名前が使えない(誤り) => write!(f, "{誤り}"),
            Self::シェイプキーの強さにできない { 理由 } => write!(f, "シェイプキーの強さにできない値である({理由})"),
        }
    }
}

impl From<箱の分割数の生成Error> for 欄の確定Error {
    fn from(誤り: 箱の分割数の生成Error) -> Self {
        Self::箱の分割数が範囲の外(誤り)
    }
}

impl From<箱の寸法の生成Error> for 欄の確定Error {
    fn from(誤り: 箱の寸法の生成Error) -> Self {
        Self::箱の寸法が範囲の外(誤り)
    }
}

impl From<鏡に映す設定の生成Error> for 欄の確定Error {
    fn from(誤り: 鏡に映す設定の生成Error) -> Self {
        Self::鏡に映す設定が範囲の外(誤り)
    }
}

impl From<押し出しの設定の生成Error> for 欄の確定Error {
    fn from(誤り: 押し出しの設定の生成Error) -> Self {
        Self::押し出しの設定が範囲の外(誤り)
    }
}

impl From<面取りの設定の生成Error> for 欄の確定Error {
    fn from(誤り: 面取りの設定の生成Error) -> Self {
        Self::面取りの設定が範囲の外(誤り)
    }
}

impl From<グループの名前の生成Error> for 欄の確定Error {
    fn from(誤り: グループの名前の生成Error) -> Self {
        Self::グループの名前が使えない(誤り)
    }
}

impl From<単位変換Error> for 欄の確定Error {
    fn from(誤り: 単位変換Error) -> Self {
        Self::長さを作れない { 理由: 誤り.to_string() }
    }
}

impl From<単位の量の生成Error> for 欄の確定Error {
    fn from(誤り: 単位の量の生成Error) -> Self {
        Self::長さを作れない { 理由: 誤り.to_string() }
    }
}
