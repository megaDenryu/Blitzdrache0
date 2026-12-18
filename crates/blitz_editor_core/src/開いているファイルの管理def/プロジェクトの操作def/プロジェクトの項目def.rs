//! @explain プロジェクトの項目: エクスプローラーの木で指した1行。親と名前の分解・名前の検査・拡張子を残す規則・横のメタファイルの名前は、位置の型のメソッドが1か所ずつ持ち、この型はファイルとフォルダーで振り分けるだけである。

use blitz_design::{MValueObject, M不変Data};
use blitz_file::絶対ディレクトリパス;

use super::項目の場所def::項目の場所;
use super::{プロジェクトの操作Error, 入力した名前, 操作Result};
use crate::自動保存のファイルdef::自動保存の名前def::自動保存の名前;
use crate::{プロジェクトの置き先, プロジェクトフォルダーの中のファイルの位置, プロジェクトフォルダーの中のフォルダーの位置, 保存先};

/// @explain @contract プロジェクトの木で指した行。取り直しの間にファイルとフォルダーが入れ替わったら操作しない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum プロジェクトの項目 {
    /// @explain 素材や編集用のファイル。
    ファイル(プロジェクトフォルダーの中のファイルの位置),
    /// @explain 中身ごと動かすフォルダー。プロジェクトの直下自体は含まない。
    フォルダー(プロジェクトフォルダーの中のフォルダーの位置),
}

impl M不変Data for プロジェクトの項目 {}
impl MValueObject for プロジェクトの項目 {}

impl プロジェクトの項目 {
    /// @explain 木の各行を見分ける相対位置。
    pub fn to斜線で区切った表記(&self) -> String {
        match self {
            Self::ファイル(位置) => 位置.to斜線で区切った表記(),
            Self::フォルダー(位置) => 位置.to斜線で区切った表記(),
        }
    }

    /// @explain 名前の欄の初めの値。ファイルは最後の拡張子を除き、フォルダーは名前全体である。
    pub fn 名前の欄の初めの値(&self) -> String {
        match self {
            Self::ファイル(位置) => 位置.本体の名前().to_owned(),
            Self::フォルダー(位置) => 位置.名前(),
        }
    }

    pub(super) fn 置き先(&self) -> プロジェクトの置き先 {
        match self {
            Self::ファイル(位置) => 位置.置き先(),
            Self::フォルダー(位置) => 位置.置き先(),
        }
    }

    // @explain @contract 同じ置き先で、入力した名前に替えた項目。名前の規則を破るか、木に出なくなる名前なら断る。
    pub(super) fn try_with入力した名前(&self, 名前: &入力した名前) -> 操作Result<Self> {
        let 項目 = match self {
            Self::ファイル(位置) => Self::ファイル(位置.try_with本体の名前(名前.文字列()).map_err(プロジェクトの操作Error::使えない名前)?),
            Self::フォルダー(位置) => Self::フォルダー(位置.try_with名前(名前.文字列()).map_err(プロジェクトの操作Error::使えない名前)?),
        };
        if 項目.隠し項目か() {
            return Err(プロジェクトの操作Error::木に出ない名前);
        }
        Ok(項目)
    }

    pub(super) fn with置き先(&self, 置き先: &プロジェクトの置き先) -> Self {
        match self {
            Self::ファイル(位置) => Self::ファイル(位置.with置き先(置き先)),
            Self::フォルダー(位置) => Self::フォルダー(位置.with置き先(置き先)),
        }
    }

    // @contract 単独で操作してよい項目か。木に出ない項目と、ほかのファイルの横に付くファイルは断る。
    pub(super) fn check単独で操作できるか(&self) -> 操作Result<()> {
        let 横のファイルか = matches!(self, Self::ファイル(位置) if 位置.横のファイルか());
        if self.隠し項目か() || 横のファイルか {
            return Err(プロジェクトの操作Error::内部の項目);
        }
        Ok(())
    }

    // @explain 置き先へ動かすと自分の中へ入るか。
    pub(super) fn 自分の中か(&self, 置き先: &プロジェクトの置き先) -> bool {
        matches!(self, Self::フォルダー(位置) if 位置.置き先を含むか(置き先))
    }

    // @explain ファイルがこの項目か、この項目の中にあるか。
    pub(super) fn 含むか(&self, ファイル: &プロジェクトフォルダーの中のファイルの位置) -> bool {
        match self {
            Self::ファイル(位置) => 位置 == ファイル,
            Self::フォルダー(位置) => 位置.置き先を含むか(&ファイル.置き先()),
        }
    }

    // @explain この項目が先の項目へ動いたとき、中のファイルが動いた先。この項目の中に無ければ無い。
    pub(super) fn find動いた先のファイル(&self, 先: &Self, ファイル: &プロジェクトフォルダーの中のファイルの位置) -> Option<プロジェクトフォルダーの中のファイルの位置> {
        match (self, 先) {
            (Self::ファイル(元), Self::ファイル(先)) => (元 == ファイル).then(|| 先.clone()),
            (Self::フォルダー(元), Self::フォルダー(先)) => ファイル.find頭のフォルダーを置き換えたもの(元, 先),
            (Self::ファイル(_), Self::フォルダー(_)) | (Self::フォルダー(_), Self::ファイル(_)) => None,
        }
    }

    pub(super) fn 場所(&self, 根: &絶対ディレクトリパス) -> 項目の場所 {
        match self {
            Self::ファイル(位置) => 項目の場所::ファイル(位置.to絶対ファイルパス(根)),
            Self::フォルダー(位置) => 項目の場所::フォルダー(位置.to絶対ディレクトリパス(根)),
        }
    }

    // @explain 本体と一緒に動かす横のファイルの場所。メタファイルと、ファイルなら自動保存の名前の全部である。在るかは問わない。
    pub(super) fn 横のファイルの場所list(&self, 根: &絶対ディレクトリパス) -> Vec<項目の場所> {
        let メタファイル = match self {
            Self::ファイル(位置) => Some(位置.メタファイルの位置()),
            Self::フォルダー(位置) => 位置.メタファイルの位置(),
        };
        let mut 場所list: Vec<項目の場所> = メタファイル.iter().map(|位置| 項目の場所::ファイル(位置.to絶対ファイルパス(根))).collect();
        if let Self::ファイル(位置) = self {
            let 元の保存先 = 保存先::new(位置.to絶対ファイルパス(根));
            場所list.extend(自動保存の名前::全部.iter().map(|名前| 項目の場所::ファイル(名前.calc場所(&元の保存先).ファイル().clone())));
        }
        場所list
    }

    fn 隠し項目か(&self) -> bool {
        match self {
            Self::ファイル(位置) => 位置.隠し項目か(),
            Self::フォルダー(位置) => 位置.隠し項目か(),
        }
    }
}
