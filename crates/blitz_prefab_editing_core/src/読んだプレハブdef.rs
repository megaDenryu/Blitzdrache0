//! @purpose ベイクの呼び手からベイク処理へ、プロジェクトのプレハブと骨格のファイルを渡すための値。

use std::collections::BTreeMap;

use blitz_design::M不変Data;
use blitz_editor_core::{プロジェクトフォルダー, プロジェクトフォルダーからの相対パス, 開いているファイルList, 開いているファイルの管理};
use blitz_model_editing_core::骨格のファイル;

use crate::プレハブ;

#[path = "読んだプレハブdef/プロジェクトのファイルを読む.rs"]
mod プロジェクトのファイルを読む;
#[path = "読んだプレハブdef/プロジェクトのプレハブのread_error.rs"]
mod プロジェクトのプレハブのread_error;
#[path = "読んだプレハブdef/読めなかった場所def.rs"]
mod 読めなかった場所def;

pub use プロジェクトのプレハブのread_error::プロジェクトのプレハブのreadError;
pub use 読めなかった場所def::読めなかった場所;

/// @proof @contract 読んだプレハブとは、ベイクに渡すプレハブと骨格のファイル、および読み込みに失敗した場所と理由の組のことである。プレハブと骨格のファイルはプロジェクトフォルダーからの相対パスの順、失敗は場所の順に並ぶ。
#[derive(Clone)]
pub struct 読んだプレハブ {
    プレハブlist: Vec<プレハブ>,
    骨格のファイルlist: Vec<骨格のファイル>,
    読み込みの失敗list: Vec<プロジェクトのプレハブのreadError>,
}

impl M不変Data for 読んだプレハブ {}

impl 読んだプレハブ {
    pub fn readプロジェクトフォルダー(プロジェクト: &プロジェクトフォルダー) -> Self {
        プロジェクトのファイルを読む::プロジェクトの読み手::from開いているファイルlist(プロジェクト, &開いているファイルList::default()).readプロジェクト()
    }

    /// @explain 開いているファイルは編集中の値を採り、残りはプロジェクトフォルダーから読む。未保存の新しいファイルも含める。
    pub fn read開いているファイルの管理(管理: &開いているファイルの管理) -> Self {
        let プロジェクト = 管理.種類の登録簿とプロジェクトフォルダー().プロジェクトフォルダー();
        プロジェクトのファイルを読む::プロジェクトの読み手::from開いているファイルlist(プロジェクト, 管理.開いているファイルlist()).readプロジェクト()
    }

    // @explain プレハブと骨格のファイルは相対パスの順に並ぶ表から取り出し、失敗は場所の順に並べて、読んだプレハブを作る。
    fn from表と失敗(
        プレハブmap: BTreeMap<プロジェクトフォルダーからの相対パス, プレハブ>,
        骨格のファイルmap: BTreeMap<プロジェクトフォルダーからの相対パス, 骨格のファイル>,
        mut 読み込みの失敗list: Vec<プロジェクトのプレハブのreadError>,
    ) -> Self {
        読み込みの失敗list.sort();
        Self {
            プレハブlist: プレハブmap.into_values().collect(),
            骨格のファイルlist: 骨格のファイルmap.into_values().collect(),
            読み込みの失敗list,
        }
    }

    /// @explain 読んだプレハブをプロジェクトフォルダーからの相対パスの順に返す。
    pub fn プレハブlist(&self) -> &[プレハブ] {
        &self.プレハブlist
    }

    /// @explain 読んだ骨格のファイルをプロジェクトフォルダーからの相対パスの順に返す。
    pub fn 骨格のファイルlist(&self) -> &[骨格のファイル] {
        &self.骨格のファイルlist
    }

    /// @explain 読み込みに失敗した場所と理由を場所の順に返す。
    pub fn 読み込みの失敗list(&self) -> &[プロジェクトのプレハブのreadError] {
        &self.読み込みの失敗list
    }
}
