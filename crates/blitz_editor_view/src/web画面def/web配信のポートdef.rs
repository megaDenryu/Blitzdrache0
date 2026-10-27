//! Web配信のポート: Web の画面が持つ、ゲートウェイが待ち受けるポート番号とその決め方の値。層4はゲートウェイの型を知らないため、同じ形を層4の語で持ち、層6が写す。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「判断5」。

use blitz_design::{MValueObject, M不変Data};
use thiserror::Error;

/// Web配信のポート番号とは、ゲートウェイが待ち受ける TCP のポートの、1以上の番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Web配信のポート番号(u16);

impl M不変Data for Web配信のポート番号 {}
impl MValueObject for Web配信のポート番号 {}

/// Web配信のポート番号の生成Errorとは、利用者が入力した文か数がポート番号にならない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Web配信のポート番号の生成Error {
    /// 0 は OS に選ばせる指定であり、ポート番号にしない。
    #[error("ポート番号に0は使えない(OS に選ばせるときはランダムの方式を選ぶ)")]
    零,
    /// 1から65535までの整数の文でない。
    #[error("ポート番号「{0}」を1から65535までの整数として読めない")]
    数として読めない(String),
}

impl Web配信のポート番号 {
    /// 1以上の番号からポート番号を作る。0 は拒む。
    pub fn try_new(番号: u16) -> Result<Self, Web配信のポート番号の生成Error> {
        if 番号 == 0 {
            return Err(Web配信のポート番号の生成Error::零);
        }
        Ok(Self(番号))
    }

    /// 欄に入力された文(前後の空白は無視する)からポート番号を作る。
    pub fn try_from入力(入力: &str) -> Result<Self, Web配信のポート番号の生成Error> {
        let 番号 = 入力.trim().parse::<u16>().map_err(|_| Web配信のポート番号の生成Error::数として読めない(入力.to_string()))?;
        Self::try_new(番号)
    }

    /// 番号。
    pub fn 番号(self) -> u16 {
        self.0
    }

    /// 欄へ入れる文。
    pub fn to入力の文(self) -> String {
        self.0.to_string()
    }
}

/// Web配信のポートの方式の種類とは、ポート番号の決め方がランダム・固定・優先のどれかのことである。番号は持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Web配信のポートの方式の種類 {
    /// OS が空き番号を選ぶ。
    ランダム,
    /// 決めた番号を使い、使えなければ起動を失敗させる。
    固定,
    /// 決めた番号を試し、使えなければランダムにする。
    優先,
}

impl M不変Data for Web配信のポートの方式の種類 {}
impl MValueObject for Web配信のポートの方式の種類 {}

impl Web配信のポートの方式の種類 {
    /// 選択肢に並べる順の全部の種類。
    pub const 全部: [Self; 3] = [Self::ランダム, Self::固定, Self::優先];

    /// 選択肢と今効いている待ち受けの文に出す名前。
    pub fn 表示名(self) -> &'static str {
        match self {
            Self::ランダム => "ランダム",
            Self::固定 => "固定",
            Self::優先 => "優先",
        }
    }
}

/// Web配信のポートの方式とは、ランダムか、固定か優先の決めた番号かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Web配信のポートの方式 {
    /// OS が空き番号を選ぶ。
    ランダム,
    /// 決めた番号を使い、使えなければ起動を失敗させる。
    固定(Web配信のポート番号),
    /// 決めた番号を試し、使えなければランダムにする。
    優先(Web配信のポート番号),
}

impl M不変Data for Web配信のポートの方式 {}
impl MValueObject for Web配信のポートの方式 {}

impl Web配信のポートの方式 {
    /// 方式の種類。
    pub fn 種類(self) -> Web配信のポートの方式の種類 {
        match self {
            Self::ランダム => Web配信のポートの方式の種類::ランダム,
            Self::固定(_) => Web配信のポートの方式の種類::固定,
            Self::優先(_) => Web配信のポートの方式の種類::優先,
        }
    }

    /// 決めた番号。ランダムなら無い。
    pub fn 番号(self) -> Option<Web配信のポート番号> {
        match self {
            Self::ランダム => None,
            Self::固定(番号) | Self::優先(番号) => Some(番号),
        }
    }

    /// 種類と欄に入力された文から方式を作る。番号を持つ種類で文が番号にならなければ理由を返す。
    pub fn try_from種類と入力(種類: Web配信のポートの方式の種類, 入力: &str) -> Result<Self, Web配信のポート番号の生成Error> {
        match 種類 {
            Web配信のポートの方式の種類::ランダム => Ok(Self::ランダム),
            Web配信のポートの方式の種類::固定 => Web配信のポート番号::try_from入力(入力).map(Self::固定),
            Web配信のポートの方式の種類::優先 => Web配信のポート番号::try_from入力(入力).map(Self::優先),
        }
    }
}
