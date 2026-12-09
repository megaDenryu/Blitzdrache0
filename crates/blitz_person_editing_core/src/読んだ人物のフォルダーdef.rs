//! 読んだ人物のフォルダー: フォルダーの全部を読み、識別子の重なりと配置の参照先を確認し終えた人物定義と配置。

use blitz_design::{MValueObject, M不変Data};

use crate::{ファイルごとの読み飛ばした区切り, 人物の配置, 人物定義, 置く人物};

/// 読んだ人物のフォルダーとは、識別子が重ならず、配置がフォルダーの人物だけを1回ずつ指すと確認した、人物定義と配置の組のことである。
/// 人物定義と配置は人物の識別子の昇順に、読み飛ばした区切りはファイルのパスの昇順に並べており、ファイルシステムが返す順序に依らず決まった順になる。配置の無い人物はゲームに出ない。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct 読んだ人物のフォルダー {
    人物定義list: Vec<人物定義>,
    配置list: Vec<人物の配置>,
    読み飛ばした区切りlist: Vec<ファイルごとの読み飛ばした区切り>,
}

impl M不変Data for 読んだ人物のフォルダー {}
impl MValueObject for 読んだ人物のフォルダー {}

impl 読んだ人物のフォルダー {
    /// 人物が1人もいないフォルダー。
    pub fn 人物のいないフォルダー() -> Self {
        Self::default()
    }

    // 人物定義と配置が識別子の昇順であり、配置が人物定義の識別子だけを1回ずつ指すことは、呼ぶ側が確認済みである。
    pub(crate) fn from確認済みの組(人物定義list: Vec<人物定義>, 配置list: Vec<人物の配置>, 読み飛ばした区切りlist: Vec<ファイルごとの読み飛ばした区切り>) -> Self {
        Self {
            人物定義list,
            配置list,
            読み飛ばした区切りlist,
        }
    }

    /// 人物定義の List。人物の識別子の昇順である。
    pub fn 人物定義list(&self) -> &[人物定義] {
        &self.人物定義list
    }

    /// 配置のある人物だけを、人物の識別子の昇順に並べる。
    pub fn iter置く人物(&self) -> impl Iterator<Item = 置く人物<'_>> {
        self.人物定義list.iter().filter_map(|定義| {
            let 位置 = self.配置list.binary_search_by(|配置| 配置.識別子().cmp(定義.識別子())).ok()?;
            self.配置list.get(位置).map(|配置| 置く人物::new(定義, 配置))
        })
    }

    /// 知らない区切りを持っていたファイルだけを、ファイルのパスの昇順に並べる。
    pub fn 読み飛ばした区切りlist(&self) -> &[ファイルごとの読み飛ばした区切り] {
        &self.読み飛ばした区切りlist
    }
}
