//! @explain @coupled エクスプローラーの中身: エクスプローラーのパネルが木に出すフォルダーとファイル。層6が、層3の `プロジェクトの中身` と種類の登録簿から作って渡す。ファイルの種類の見出しと開けない理由は、層6が決める(層4は登録簿を知らない)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトフォルダーの中のフォルダーの位置;

use crate::プロジェクトの木::木に出すファイル;

/// @proof エクスプローラーの中身とは、エクスプローラーのパネルが木に出す、フォルダーとファイルと、読めずに飛ばした項目の数の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct エクスプローラーの中身 {
    フォルダーlist: Vec<プロジェクトフォルダーの中のフォルダーの位置>,
    ファイルlist: Vec<木に出すファイル>,
    読めずに飛ばした項目の数: usize,
}

impl M不変Data for エクスプローラーの中身 {}
impl MValueObject for エクスプローラーの中身 {}

impl エクスプローラーの中身 {
    pub fn new(フォルダーlist: Vec<プロジェクトフォルダーの中のフォルダーの位置>, ファイルlist: Vec<木に出すファイル>, 読めずに飛ばした項目の数: usize) -> Self {
        Self {
            フォルダーlist,
            ファイルlist,
            読めずに飛ばした項目の数,
        }
    }

    pub fn フォルダーlist(&self) -> &[プロジェクトフォルダーの中のフォルダーの位置] {
        &self.フォルダーlist
    }

    pub fn ファイルlist(&self) -> &[木に出すファイル] {
        &self.ファイルlist
    }

    /// @explain @contract 斜線で区切った表記が指すフォルダー。無ければ無い。表記でフォルダーを探す所は、ここへ寄せる。
    pub fn findフォルダー(&self, 表記: &str) -> Option<&プロジェクトフォルダーの中のフォルダーの位置> {
        self.フォルダーlist.iter().find(|位置| 位置.to斜線で区切った表記() == 表記)
    }

    /// @explain @contract 斜線で区切った表記が指すファイル。無ければ無い。表記でファイルを探す所は、ここへ寄せる。
    pub fn findファイル(&self, 表記: &str) -> Option<&木に出すファイル> {
        self.ファイルlist.iter().find(|ファイル| ファイル.位置().to斜線で区切った表記() == 表記)
    }

    /// @explain 読めずに飛ばした項目の数。0 でなければ、見せていない項目がありうる。
    pub fn 読めずに飛ばした項目の数(&self) -> usize {
        self.読めずに飛ばした項目の数
    }
}
