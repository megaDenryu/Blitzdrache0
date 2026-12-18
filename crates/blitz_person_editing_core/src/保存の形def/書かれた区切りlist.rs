//! @explain 書かれた区切りList: 人物定義の最上位に書かれた区切りを、書かれた順に並べたもの。保存で区切りを同じ順に書き戻し、定義した区切りが書いてあったかも持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::保存の内容;
use blitz_form_version_json::JSONの書き方;

use super::{人物定義の書く形, 定義した区切り, 書かれた区切り, 枠の組, 知らない区切り};
use crate::人物定義;

/// @explain @contract 書かれた区切りListとは、人物定義の最上位に書かれていた区切り(定義した区切りと知らない区切り)を、書かれた順に並べたもののことである。
/// 定義した区切りがこのListにあることは、その区切りがファイルに書いてあったことを表す。人物定義に中身ができた区切りは、Listに無ければ定義した区切りの順の位置へ足される。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 書かれた区切りList(Vec<書かれた区切り>);

impl M不変Data for 書かれた区切りList {}
impl MValueObject for 書かれた区切りList {}

impl 書かれた区切りList {
    // @explain ファイルに書かれた順の区切りから作る。
    pub(super) fn from書かれた区切りlist(区切りlist: Vec<書かれた区切り>) -> Self {
        Self(区切りlist)
    }

    /// @explain 新しく作る人物定義のファイルが書く区切りのList。定義した区切りを全部、定義した順に書く。
    pub(crate) fn fromすべての定義した区切り() -> Self {
        Self(定義した区切り::全部.into_iter().map(書かれた区切り::定義した).collect())
    }

    /// @explain 知らない区切りを、書かれた順に返す。
    pub(crate) fn iter知らない区切り(&self) -> impl Iterator<Item = &知らない区切り> {
        self.0.iter().filter_map(書かれた区切り::find知らない区切り)
    }

    /// @explain 知らない区切りの名前を、書かれた順に並べる。
    pub(crate) fn to知らない区切りの名前list(&self) -> Vec<String> {
        self.iter知らない区切り().map(|区切り| 区切り.名前().to_owned()).collect()
    }

    // @explain 書かれた順に、全部の区切りを返す。
    pub(super) fn iter書かれた区切り(&self) -> impl Iterator<Item = &書かれた区切り> {
        self.0.iter()
    }

    /// @explain @contract 定義に中身ができたのに、Listに無い定義した区切りを足したList。足す位置は、Listにある定義した区切りのうち、定義した順で直前のものの直後である。
    #[must_use]
    pub(crate) fn with中身ができた区切りを足した(self, 定義: &人物定義) -> Self {
        let mut 区切りlist = self.0;
        for 区切り in 定義した区切り::全部 {
            let 書かれているか = 区切りlist.iter().any(|書かれた| 書かれた.find定義した区切り() == Some(区切り));
            if 書かれているか || !区切り.定義に中身があるか(定義) {
                continue;
            }
            let 直前の位置 = 区切りlist.iter().rposition(|書かれた| 書かれた.find定義した区切り().is_some_and(|書かれた区切り| 書かれた区切り < 区切り));
            区切りlist.insert(直前の位置.map_or(0, |位置| 位置 + 1), 書かれた区切り::定義した(区切り));
        }
        Self(区切りlist)
    }

    /// @explain @contract 人物定義を、このListの順で保存の内容に書く。字下げは2つの空白で、末尾に改行を1つ付ける。
    pub(crate) fn to保存の内容(&self, 定義: &人物定義) -> 保存の内容 {
        let 書く形 = 人物定義の書く形::new(定義, self);
        let mut バイト列 = blitz_form_version_json::try_to_jsonバイト列(枠の組, &書く形, JSONの書き方::整形).unwrap_or_else(|理由| panic!("人物定義は JSON へ書ける(書けなかったのはバグである): {理由}"));
        バイト列.push(b'\n');
        保存の内容::new(バイト列)
    }
}
