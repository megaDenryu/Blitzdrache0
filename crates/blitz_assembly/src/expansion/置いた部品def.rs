//! @explain @purpose 置いた部品の列: 展開の途中で既に配置が決まった部品を、置いた順に保つ型。
//!
//! 可変の列を型の中へ閉じるのは、展開の途中の半端な状態(まだ全部の部品が置かれていない列)を
//! 呼び出し側へ見せないためである。外から見えるのは、番号で1件参照することと、最後に配置表へまとめることだけである。

use blitz_engine::個体配置;

use super::super::part::部品ID;
use super::instruction::置いた部品の番号;
use super::部品ごとの配置表::部品ごとの配置List;

pub(super) struct 置いた部品 {
    識別子: 部品ID,
    配置: 個体配置,
}

impl 置いた部品 {
    pub(super) fn 識別子(&self) -> &部品ID {
        &self.識別子
    }

    pub(super) fn 配置(&self) -> 個体配置 {
        self.配置
    }
}

pub(super) struct 置いた部品List {
    一覧: Vec<置いた部品>,
}

impl 置いた部品List {
    pub(super) fn from根(根の識別子: 部品ID, 根の配置: 個体配置) -> Self {
        Self {
            一覧: vec![置いた部品 {
                識別子: 根の識別子, 配置: 根の配置
            }],
        }
    }

    /// @explain @contract まだ置かれていない番号を指されたらNoneを返す。指示が自分より後の部品を親に指す形をここで止める。
    pub(super) fn find置いた部品(&self, 番号: 置いた部品の番号) -> Option<&置いた部品> {
        self.一覧.get(番号.添字())
    }

    pub(super) fn 置いた件数(&self) -> usize {
        self.一覧.len()
    }

    pub(super) fn 部品を1件置く(&mut self, 識別子: 部品ID, 配置: 個体配置) {
        self.一覧.push(置いた部品 { 識別子, 配置 });
    }

    /// @explain 置いた順の列を、部品ごとにまとめた配置表へまとめる。ここから先は置いた順が見えなくなる。
    pub(super) fn into配置表(self) -> 部品ごとの配置List {
        let mut 表 = 部品ごとの配置List::empty();
        for 部品 in self.一覧 {
            表.配置を1件足す(部品.識別子, 部品.配置);
        }
        表
    }
}
