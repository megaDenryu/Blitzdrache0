//! @explain @purpose 選択の参照: メッシュが持つ選択の領域と、要素ごとの真偽の列を、複製せずに借りて読む値。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務。型を分ける): 選んだ領域と数と、選んだ要素の番号の集合を、値の列を複製せずに返すメソッドを持つ。毎フレーム描画のたびに読む呼び出し側が、選択の値の列の複製と、識別子の集合の組み立てを避けるために、メッシュが借りて渡す。

use std::collections::BTreeSet;

use super::{辺の番号, 選んだ要素の番号, 面の番号, 頂点の番号};
use crate::属性::選択の属性;
use crate::{属性の値List, 要素の領域};

/// @explain @contract 選択の参照とは、メッシュが持つ選択の領域と、その領域の要素ごとの真偽の列を、複製せずに借りた組のことである。真偽の列の長さは領域の要素の数に等しい(メッシュの不変条件)。
/// 値の列を借りているため、設計解釈マーカーを付けない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 選択の参照<'メッシュ> {
    領域: 要素の領域,
    選ばれているかlist: &'メッシュ [bool],
}

impl<'メッシュ> 選択の参照<'メッシュ> {
    // @explain 領域と真偽の列から作る。属性Mapと選択の属性が使う。
    pub(crate) fn from領域と選ばれているかlist(領域: 要素の領域, 選ばれているかlist: &'メッシュ [bool]) -> Self {
        Self { 領域, 選ばれているかlist }
    }

    pub fn 領域(&self) -> 要素の領域 {
        self.領域
    }

    pub fn 選んだ数(&self) -> usize {
        self.選ばれているかlist.iter().filter(|選ばれているか| **選ばれているか).count()
    }

    /// @explain 選んだ要素の番号の集合を、領域ごとの選択肢の1つで返す。1つも選んでいなければ、その領域の空の集合を返す。
    pub fn to選んだ要素の番号(&self) -> 選んだ要素の番号 {
        match self.領域 {
            要素の領域::頂点 => 選んだ要素の番号::頂点(self.calc選んだ番号set(頂点の番号::from添字)),
            要素の領域::辺 => 選んだ要素の番号::辺(self.calc選んだ番号set(辺の番号::from添字)),
            要素の領域::面 => 選んだ要素の番号::面(self.calc選んだ番号set(面の番号::from添字)),
        }
    }

    /// @explain 1つでも選んでいるときだけ、選んだ要素の番号の集合を返す。1つも選んでいなければ、集合を作らずに None を返す。
    pub fn find空でない選んだ要素の番号(&self) -> Option<選んだ要素の番号> {
        if self.選んだ数() == 0 {
            return None;
        }
        Some(self.to選んだ要素の番号())
    }

    // @explain 要素ごとの真偽の列。メッシュの中で選んだ要素を識別子へ変える読み取りが使う。
    pub(crate) fn 選ばれているかlist(&self) -> &'メッシュ [bool] {
        self.選ばれているかlist
    }

    // @explain 値を複製して持つ選択の属性にする。値を作り直して置く操作が使う。
    pub(crate) fn to選択の属性(&self) -> 選択の属性 {
        選択の属性::from領域と値list(self.領域, 属性の値List::真偽(self.選ばれているかlist.to_vec()))
    }

    // @explain 値が真の要素の番号の集合。
    fn calc選んだ番号set<番号: Ord>(&self, 番号にする: impl Fn(usize) -> 番号) -> BTreeSet<番号> {
        self.選ばれているかlist.iter().enumerate().filter(|(_, 選ばれているか)| **選ばれているか).map(|(添字, _)| 番号にする(添字)).collect()
    }
}
