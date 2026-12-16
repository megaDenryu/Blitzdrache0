//! 木の一覧とインスペクターで共有する、木を持つファイルの種類と案内の持ち主の組。
//! 変換を断る理由もコマンドの確認で断る理由も、ここで読み替えを要求する。
//! プレハブは層5、世界はその誤りを知る層6で組を決める。層3には画面の都合を持ち込まない。

use std::convert::Infallible;
use std::fmt::Debug;

use blitz_design::M不変Data;
use blitz_editor_core::{ファイルの種類, 編集できるファイル};
use blitz_editor_view::{画面に出す理由, 画面の案内};
use blitz_prefab_editing_core::{プレハブの種類, 木を持つファイルの種類};

use crate::モデル編集の案内の持ち主;

/// 木の一覧に映す種類とは、木を持つファイルの種類と、その木の操作が断られたときに理由を説明する案内の持ち主との組のことである。
pub trait 木の一覧に映す種類: Default + Clone + Debug + PartialEq + Send + Sync + 'static {
    /// 木の操作が断られたときに説明する案内の持ち主。
    type 案内の持ち主;
    /// この画面で操作する木を持つファイルの種類。
    type ファイルの種類: 木を持つファイルの種類<求めの変換Error: 画面に出す理由<Self::案内の持ち主>, 編集ファイル: 編集できるファイル<コマンド: M不変Data + Debug + PartialEq, コマンドの確認Error: 画面に出す理由<Self::案内の持ち主>>>
        + Default
        + Clone
        + Debug
        + PartialEq;
}

pub(crate) type 木の種類の編集ファイル<種類> = <<種類 as 木の一覧に映す種類>::ファイルの種類 as ファイルの種類>::編集ファイル;

impl 木の一覧に映す種類 for プレハブの種類 {
    type 案内の持ち主 = モデル編集の案内の持ち主;
    type ファイルの種類 = Self;
}

// プレハブの変換は断らない。断る型に変えたら、その誤りへの読み替えが必要になる。
impl 画面に出す理由<モデル編集の案内の持ち主> for Infallible {
    fn 画面への案内(&self) -> 画面の案内 {
        match *self {}
    }
}
