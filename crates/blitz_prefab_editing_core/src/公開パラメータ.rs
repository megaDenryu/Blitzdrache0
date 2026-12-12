//! プレハブが宣言し、インスタンスが識別子で指す公開パラメータ。
use crate::{アセットの識別子, ゲームオブジェクトの識別子, 公開パラメータの名前, 公開パラメータの許す範囲};
use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};
use blitz_game_catalog::{ゲームのコンポーネントの不変の識別子, コンポーネントの欄の値, 欄の名前};
use serde::{Deserialize, Serialize};

/// 宣言元のプレハブが発行する番号。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct 公開パラメータの識別子(u32);
impl 公開パラメータの識別子 {
    /// 保存した番号を読む。
    pub const fn from番号(番号: u32) -> Self {
        Self(番号)
    }
    /// 宣言元の中での番号。
    pub const fn 番号(self) -> u32 {
        self.0
    }
}

/// 公開する値を持つゲームオブジェクトと、その中で値を指す手がかり。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum 公開パラメータの対象 {
    /// ゲームオブジェクト、コンポーネント、欄の組。
    ゲームのコンポーネントの欄(ゲームオブジェクトの識別子, ゲームのコンポーネントの不変の識別子, 欄の名前),
    /// 参照先を替えられるインスタンス。
    差し込み口(ゲームオブジェクトの識別子),
    /// インスタンス、宣言元のプレハブ、その中の宣言の組。
    内側の公開パラメータ(ゲームオブジェクトの識別子, #[serde(with = "アセットの表記")] アセットの識別子, 公開パラメータの識別子),
}

/// 公開する値の対象・表示名・種類ごとの範囲。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct 公開パラメータの宣言 {
    /// 宣言元が発行した番号。
    pub 識別子: 公開パラメータの識別子,
    /// 表示名。
    pub 名前: 公開パラメータの名前,
    /// 値を当てる対象。
    pub 対象: 公開パラメータの対象,
    /// 置いた先で許す範囲。
    pub 許す範囲: 公開パラメータの許す範囲,
}

/// インスタンスに明示的に置いた値。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum 公開パラメータの値 {
    /// ゲームの欄の値。
    欄の値(コンポーネントの欄の値),
    /// 差し替えるプレハブ。
    プレハブの参照(#[serde(with = "アセットの表記")] アセットの識別子),
}

impl 公開パラメータの値 {
    /// プレハブを指す値ならその識別子。
    pub fn プレハブの参照先(&self) -> Option<アセットの識別子> {
        match self {
            Self::プレハブの参照(先) => Some(*先),
            Self::欄の値(_) => None,
        }
    }

    /// 値の種類。宣言の許す範囲が受け入れる種類と比べるときに使う。
    pub fn 種類(&self) -> crate::公開パラメータの値の種類 {
        match self {
            Self::欄の値(値) => crate::公開パラメータの値の種類::欄の値(値.種類()),
            Self::プレハブの参照(_) => crate::公開パラメータの値の種類::プレハブの参照,
        }
    }
}

/// 宣言元の識別子の順に並ぶ値。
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
impl M不変Data for 公開パラメータの宣言 {}
impl MValueObject for 公開パラメータの宣言 {}
impl M不変Data for 公開パラメータの値 {}
impl MValueObject for 公開パラメータの値 {}
