//! @explain 読んだ人物のフォルダー: フォルダーの全部を読み、識別子の重なりと配置の参照先を確認し終えた人物定義と配置。

use blitz_design::{MValueObject, M不変Data};
use blitz_progress::進行の定義;

use crate::{ファイルごとの読み飛ばした区切り, 人物の識別子, 人物の配置, 人物定義, 置く人物, 進行に照らした人物, 進行の条件を持つ人物定義};

/// @proof @contract 読んだ人物のフォルダーとは、識別子が重ならず、配置がフォルダーの人物だけを1回ずつ指すと確認した、人物定義と配置の組のことである。
/// 人物定義(場面の条件を進行の定義の番号へ変換した進行の条件との組)と配置は人物の識別子の昇順に、読み飛ばした区切りはファイルのパスの昇順に並べており、ファイルシステムが返す順序に依らず決まった順になる。進行の定義もあわせて持つ。配置の無い人物はゲームに出ない。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct 読んだ人物のフォルダー {
    人物list: Vec<進行の条件を持つ人物定義>,
    配置list: Vec<人物の配置>,
    読み飛ばした区切りlist: Vec<ファイルごとの読み飛ばした区切り>,
    進行の定義: 進行の定義,
}

impl M不変Data for 読んだ人物のフォルダー {}
impl MValueObject for 読んだ人物のフォルダー {}

impl 読んだ人物のフォルダー {
    pub fn 人物のいないフォルダー() -> Self {
        Self::default()
    }

    // @contract 人物と配置が識別子の昇順であり、配置が人物の識別子だけを1回ずつ指すことは、呼ぶ側が確認済みである。
    pub(crate) fn from確認済みの組(
        人物list: Vec<進行の条件を持つ人物定義>, 配置list: Vec<人物の配置>, 読み飛ばした区切りlist: Vec<ファイルごとの読み飛ばした区切り>, 進行の定義: 進行の定義
    ) -> Self {
        Self {
            人物list,
            配置list,
            読み飛ばした区切りlist,
            進行の定義,
        }
    }

    /// @explain 人物定義を、人物の識別子の昇順に並べる。
    pub fn iter人物定義(&self) -> impl ExactSizeIterator<Item = &人物定義> {
        self.人物list.iter().map(進行の条件を持つ人物定義::定義)
    }

    /// @explain 配置のある人物だけを、人物の識別子の昇順に並べる。
    pub fn iter置く人物(&self) -> impl Iterator<Item = 置く人物<'_>> {
        self.iter人物定義().filter_map(move |定義| self.find配置(定義.識別子()).map(|配置| 置く人物::new(定義, 配置)))
    }

    pub fn 進行の定義(&self) -> &進行の定義 {
        &self.進行の定義
    }

    /// @explain 全員を、人物の識別子の昇順に、場面の条件を進行の定義の番号へ変換した形で並べる。配置の無い人物も含む。
    pub fn iter進行に照らした人物(&self) -> impl Iterator<Item = 進行に照らした人物<'_>> {
        self.人物list.iter().map(move |人物| self.to進行に照らした人物(人物))
    }

    // @explain 人物の識別子の昇順に並べた配置から、その人物の配置を探す。
    fn find配置(&self, 識別子: &人物の識別子) -> Option<&人物の配置> {
        let 位置 = self.配置list.binary_search_by(|配置| 配置.識別子().cmp(識別子)).ok()?;
        self.配置list.get(位置)
    }

    // @explain 人物を、名前の検査に使った進行の定義と、その人物の配置と組にして見せる。
    fn to進行に照らした人物<'a>(&'a self, 人物: &'a 進行の条件を持つ人物定義) -> 進行に照らした人物<'a> {
        進行に照らした人物::new(人物, &self.進行の定義, self.find配置(人物.定義().識別子()))
    }

    /// @explain 知らない区切りを持っていたファイルだけを、ファイルのパスの昇順に並べる。
    pub fn 読み飛ばした区切りlist(&self) -> &[ファイルごとの読み飛ばした区切り] {
        &self.読み飛ばした区切りlist
    }
}
