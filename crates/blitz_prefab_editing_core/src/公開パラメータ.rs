//! @proof プレハブが宣言し、インスタンスが識別子で指す公開パラメータ。
use crate::{アセットの識別子, ゲームオブジェクトの木, ゲームオブジェクトの識別子, プレハブ, 公開パラメータの宣言};
use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};
use blitz_game_catalog::{ゲームのコンポーネントの不変の識別子, コンポーネントの欄の値, 欄の名前};
use serde::{Deserialize, Serialize};

/// @proof 宣言元のプレハブが発行する番号。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct 公開パラメータの識別子(u32);
impl 公開パラメータの識別子 {
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }
    /// @proof 宣言元の中での番号。
    pub const fn 番号(self) -> u32 {
        self.0
    }
}

/// @proof 公開する値を持つゲームオブジェクトと、その中で値を指す手がかり。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum 公開パラメータの対象 {
    ゲームのコンポーネントの欄(ゲームオブジェクトの識別子, ゲームのコンポーネントの不変の識別子, 欄の名前),
    /// @proof 参照先を替えられるインスタンス。
    差し込み口(ゲームオブジェクトの識別子),
    内側の公開パラメータ(ゲームオブジェクトの識別子, #[serde(with = "アセットの表記")] アセットの識別子, 公開パラメータの識別子),
}

impl 公開パラメータの対象 {
    pub fn ゲームオブジェクト(&self) -> ゲームオブジェクトの識別子 {
        match self {
            Self::ゲームのコンポーネントの欄(物, ..) | Self::差し込み口(物) | Self::内側の公開パラメータ(物, ..) => *物,
        }
    }

    // @proof @purpose ゲームオブジェクトだけを置き換えた対象。インスタンスを切り離すときに、参照先の宣言の対象をコピーの中の新しい識別子へ移すために使う。
    #[must_use]
    pub(crate) fn withゲームオブジェクト(&self, 物: ゲームオブジェクトの識別子) -> Self {
        match self {
            Self::ゲームのコンポーネントの欄(_, コンポーネント, 欄) => Self::ゲームのコンポーネントの欄(物, コンポーネント.clone(), 欄.clone()),
            Self::差し込み口(_) => Self::差し込み口(物),
            Self::内側の公開パラメータ(_, 宣言元, 内側の識別子) => Self::内側の公開パラメータ(物, *宣言元, *内側の識別子),
        }
    }

    /// @explain @contract 内側の公開パラメータを指す対象について、宣言元のプレハブにある内側の宣言。宣言元のプレハブは `プレハブを探す` で探す。インスタンスが今どの参照先を指すかは見ない。インスペクターと照らし合わせが、宣言の書いたとおりの宣言元をたどるときに使う。内側の公開パラメータでないか、プレハブを探せないか、宣言が無ければ None を返す。
    pub fn find宣言元が指す内側の宣言<'a>(&self, プレハブを探す: impl FnOnce(アセットの識別子) -> Option<&'a プレハブ>) -> Option<&'a 公開パラメータの宣言> {
        self.find宣言元のプレハブと内側の宣言(プレハブを探す).map(|(_, 宣言)| 宣言)
    }

    /// @explain @contract 内側の公開パラメータを指す対象について、宣言元が `参照先` と同じときだけ、宣言元のプレハブにある内側の宣言。`参照先` には、インスタンスが保存した参照先か、差し込み口で替わった後の実際の参照先を、呼ぶ側が選んで渡す(替わった後の参照先を渡すと、差し込み口で替わった先の宣言だけが見つかる)。
    pub fn find参照先と宣言元が同じ内側の宣言<'a>(&self, 参照先: アセットの識別子, プレハブを探す: impl FnOnce(アセットの識別子) -> Option<&'a プレハブ>) -> Option<&'a 公開パラメータの宣言> {
        self.find参照先と宣言元が同じプレハブと内側の宣言(参照先, プレハブを探す).map(|(_, 宣言)| 宣言)
    }

    pub(crate) fn find参照先と宣言元が同じプレハブと内側の宣言<'a>(
        &self,
        参照先: アセットの識別子,
        プレハブを探す: impl FnOnce(アセットの識別子) -> Option<&'a プレハブ>,
    ) -> Option<(&'a プレハブ, &'a 公開パラメータの宣言)> {
        matches!(self, Self::内側の公開パラメータ(_, 宣言元, _) if *宣言元 == 参照先).then(|| self.find宣言元のプレハブと内側の宣言(プレハブを探す)).flatten()
    }

    fn find宣言元のプレハブと内側の宣言<'a>(&self, プレハブを探す: impl FnOnce(アセットの識別子) -> Option<&'a プレハブ>) -> Option<(&'a プレハブ, &'a 公開パラメータの宣言)> {
        let Self::内側の公開パラメータ(_, 宣言元, 内側の識別子) = self else {
            return None;
        };
        let 宣言元のプレハブ = プレハブを探す(*宣言元)?;
        Some((宣言元のプレハブ, 宣言元のプレハブ.公開パラメータの宣言の表().get(内側の識別子)?))
    }

    // @contract @coupled 対象が木の中にあり、値を受け取れる種類か。欄ならそのゲームのコンポーネントを持つTransform付きゲームオブジェクト、差し込み口と内側の公開パラメータならインスタンスである。宣言の確認と同じ決まりであり、目録と参照先のプレハブは読まない。
    pub(crate) fn 木の中にあるか(&self, 木: &ゲームオブジェクトの木) -> bool {
        let Some(物) = 木.findゲームオブジェクト(self.ゲームオブジェクト()) else {
            return false;
        };
        match self {
            Self::ゲームのコンポーネントの欄(_, コンポーネント, _) => 物.find_transform付き().is_some_and(|transform付き| transform付き.コンポーネントlist().findゲームのコンポーネント(コンポーネント).is_some()),
            Self::差し込み口(_) | Self::内側の公開パラメータ(..) => 物.findインスタンス().is_some(),
        }
    }
}

/// @proof インスタンスに明示的に置いた値。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum 公開パラメータの値 {
    欄の値(コンポーネントの欄の値),
    /// @proof 差し替えるプレハブ。
    プレハブの参照(#[serde(with = "アセットの表記")] アセットの識別子),
}

impl 公開パラメータの値 {
    /// @proof プレハブを指す値ならその識別子。
    pub fn プレハブの参照先(&self) -> Option<アセットの識別子> {
        match self {
            Self::プレハブの参照(先) => Some(*先),
            Self::欄の値(_) => None,
        }
    }

    /// @proof @purpose 値の種類。宣言の許す範囲が受け入れる種類と比べるときに使う。
    pub fn 種類(&self) -> crate::公開パラメータの値Kind {
        match self {
            Self::欄の値(値) => crate::公開パラメータの値Kind::欄の値(値.種類()),
            Self::プレハブの参照(_) => crate::公開パラメータの値Kind::プレハブの参照,
        }
    }
}

/// @proof 宣言元の識別子の順に並ぶ値。
pub type 公開パラメータの値の表 = std::collections::BTreeMap<公開パラメータの識別子, 公開パラメータの値>;

mod アセットの表記 {
    use super::*;
    pub(super) fn serialize<S: serde::Serializer>(値: &アセットの識別子, 先: S) -> Result<S::Ok, S::Error> {
        先.serialize_str(&値.to表記())
    }
    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(元: D) -> Result<アセットの識別子, D::Error> {
        アセットの識別子::try_from表記(&String::deserialize(元)?).map_err(serde::de::Error::custom)
    }
}
impl MEntityIdentifier for 公開パラメータの識別子 {}
impl M不変Data for 公開パラメータの識別子 {}
impl MValueObject for 公開パラメータの識別子 {}
impl M不変Data for 公開パラメータの対象 {}
impl MValueObject for 公開パラメータの対象 {}
impl M不変Data for 公開パラメータの値 {}
impl MValueObject for 公開パラメータの値 {}
