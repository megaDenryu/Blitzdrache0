//! @explain @purpose 留めたインスペクターの題名の貸し手: 留めたインスペクターの番号から、タブに出す題名を答える約束。パネルを並べる容器が、描画1回のあいだだけ借りる。
//! 容器は留める物の型を知らないため、物の型を持つ `留めたインスペクターMap` でなく、題名だけを答えるこの約束を借りる。留めたインスペクターを持たない画面(UI のカタログ)は、何も答えない値を渡す。

use blitz_design::{MValueObject, M不変Data};

use super::留めたインスペクターMap;
use crate::留めたインスペクターの番号;

pub trait 留めたインスペクターの題名の貸し手 {
    /// @explain 番号の留めたインスペクターの題名。開いていない番号には無い。
    fn find題名(&self, 番号: 留めたインスペクターの番号) -> Option<String>;
}

impl<物の識別子> 留めたインスペクターの題名の貸し手 for 留めたインスペクターMap<物の識別子> {
    fn find題名(&self, 番号: 留めたインスペクターの番号) -> Option<String> {
        self.find名乗り(番号).map(|名乗り| 名乗り.題名())
    }
}

/// @explain 留めたインスペクターの題名を返さない貸し手とは、どの番号にも題名を答えない貸し手のことである。留めたインスペクターを開かない画面が、容器へ渡す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct 留めたインスペクターの題名を返さない貸し手;

impl M不変Data for 留めたインスペクターの題名を返さない貸し手 {}
impl MValueObject for 留めたインスペクターの題名を返さない貸し手 {}

impl 留めたインスペクターの題名の貸し手 for 留めたインスペクターの題名を返さない貸し手 {
    fn find題名(&self, _番号: 留めたインスペクターの番号) -> Option<String> {
        None
    }
}
