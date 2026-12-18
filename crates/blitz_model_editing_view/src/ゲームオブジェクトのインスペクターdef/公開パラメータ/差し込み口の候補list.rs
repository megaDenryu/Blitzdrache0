//! @explain @contract 差し込み口の候補List: 一覧を開いた時点の候補の列。作った後に変えず、`Arc` で共有して、一覧を持つ値の複製のたびに候補を複製しない。

use blitz_design::M共有される不変Data;

use super::差し込み口の候補def::差し込み口の候補;

/// @explain @contract 差し込み口の候補Listとは、一覧を開いた時点の差し込み口の候補を並べた、作った後に変えない列のことである。
#[derive(Debug, PartialEq, Eq)]
pub(super) struct 差し込み口の候補List(Vec<差し込み口の候補>);

impl M共有される不変Data for 差し込み口の候補List {}

impl 差し込み口の候補List {
    pub(super) fn from候補list(候補list: Vec<差し込み口の候補>) -> Self {
        Self(候補list)
    }

    pub(super) fn 候補list(&self) -> &[差し込み口の候補] {
        &self.0
    }
}
