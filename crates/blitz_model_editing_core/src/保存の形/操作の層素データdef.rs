//! 操作の層の保存の形。層の識別子と中身と、人が層に付ける札(名前と有効無効)の組である。

use blitz_design::MEntity;
use serde::{Deserialize, Serialize};

use super::{モデルの値の確認Error, 操作の層の中身素データ, 由来の表の書き手, 読んだ由来の表};
use crate::層の積み重ねの形::{層の名前, 層の有効無効};
use crate::{位相つきのメッシュ, 層の識別子, 操作の層};

#[derive(Serialize, Deserialize)]
pub(super) struct 操作の層素データ {
    識別子: u32,
    中身: 操作の層の中身素データ,
    名前: Option<String>, // 名前を付けていない層は None
    #[serde(rename = "効かせる")]
    有効: bool,
}

impl 操作の層素データ {
    // 層の結果のメッシュは、材質の層の割り当てを並べる順を決めるためだけに読む。
    pub(super) fn from操作の層(層: &操作の層, 層の結果のメッシュ: &位相つきのメッシュ, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            識別子: 層.識別子().番号(),
            中身: 操作の層の中身素データ::from操作の層の中身(層.中身(), 層の結果のメッシュ, 書き手),
            名前: 層.名前().map(|名前| 名前.文字列().to_owned()),
            有効: match 層.有効無効() {
                層の有効無効::有効 => true,
                層の有効無効::無効 => false,
            },
        }
    }

    // 名前を層の名前として確かめて、操作の層を作る。正しくない名前はファイルの中身が原因なので、断る理由を返す。
    pub(super) fn try_into操作の層(self, 表: &読んだ由来の表) -> Result<操作の層, モデルの値の確認Error> {
        let 名前 = self.名前.as_deref().map(層の名前::try_from文字列).transpose().map_err(モデルの値の確認Error::層の名前が使えない)?;
        let 有効無効 = if self.有効 { 層の有効無効::有効 } else { 層の有効無効::無効 };
        Ok(操作の層::from識別子と中身(層の識別子::from番号(self.識別子), self.中身.try_into操作の層の中身(表)?).with名前(名前).with有効無効(有効無効))
    }
}
