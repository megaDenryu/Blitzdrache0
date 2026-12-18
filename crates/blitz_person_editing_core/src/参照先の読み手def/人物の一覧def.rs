//! @explain 人物の一覧: プロジェクトフォルダーの人物のフォルダーにある、読めた人物の一覧と、読めなかった件数。

use blitz_design::{MValueObject, M不変Data};

use super::一覧に載せた人物def::一覧に載せた人物;
use crate::人物の識別子;

/// @proof @contract 人物の一覧とは、人物のフォルダーとその下のフォルダーにある人物定義のファイルのうち、読めたものを、プロジェクトフォルダーからの相対パスの昇順に並べた値と、読めなかったファイルとフォルダーの件数のことである。
/// 人物のフォルダーを読む経路と違い、読めないファイルがあっても読めた分を並べる。読めなかったファイルの識別子は分からないので、一覧に載らない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 人物の一覧 {
    人物list: Vec<一覧に載せた人物>,
    読めなかった件数: usize,
}

impl M不変Data for 人物の一覧 {}
impl MValueObject for 人物の一覧 {}

impl 人物の一覧 {
    pub(super) fn from人物listと読めなかった件数(人物list: Vec<一覧に載せた人物>, 読めなかった件数: usize) -> Self {
        Self { 人物list, 読めなかった件数 }
    }

    /// @explain 読めた人物を、人物定義のファイルの相対パスの昇順に並べる。
    pub fn 人物list(&self) -> &[一覧に載せた人物] {
        &self.人物list
    }

    /// @explain 読めなかった人物定義のファイルと、並べられなかったフォルダーの件数の合計。
    pub fn 読めなかった件数(&self) -> usize {
        self.読めなかった件数
    }

    /// @explain @contract 同じ人物の識別子を持つ人物を、相対パスの昇順に並べる。開いているファイル自身も含むので、ほかのファイルを知りたいときは、呼び出し側が自分のファイルを除く。
    pub fn iter同じ識別子の人物<'一覧>(&'一覧 self, 識別子: &'一覧 人物の識別子) -> impl Iterator<Item = &'一覧 一覧に載せた人物> {
        self.人物list.iter().filter(move |人物| 人物.識別子() == 識別子)
    }
}
