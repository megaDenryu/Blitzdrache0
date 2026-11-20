//! 識別子と記録した位置と、写し直す値への参照の組。

use blitz_design::M不変Data;
use blitz_math::{ローカル, 位置};

use crate::頂点の識別子;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 記録した値の頂点<'a, 値> {
    識別子: &'a 頂点の識別子,
    位置: 位置<ローカル>,
    値: &'a 値,
}

impl<値: Clone> M不変Data for 記録した値の頂点<'_, 値> {}

impl<'a, 値> 記録した値の頂点<'a, 値> {
    pub(crate) fn from識別子と位置と値(識別子: &'a 頂点の識別子, 位置: 位置<ローカル>, 値: &'a 値) -> Self {
        Self { 識別子, 位置, 値 }
    }

    pub(super) fn 識別子(&self) -> &'a 頂点の識別子 {
        self.識別子
    }

    pub(super) fn 位置(&self) -> 位置<ローカル> {
        self.位置
    }

    pub(super) fn 値(&self) -> &'a 値 {
        self.値
    }
}
