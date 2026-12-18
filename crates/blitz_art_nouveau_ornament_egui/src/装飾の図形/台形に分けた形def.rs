//! @explain 台形に分けた形。

use blitz_design::M不変Data;

use super::{ぼかしを付けた台形, 四角形};

// @explain 台形に分けた形とは、1つの塗る領域を nonzero の規則で分けた、ぼかしを付けた台形の列と、水平な境目の縁のぼかしの四角形の列のことである。
#[derive(Debug, Clone)]
pub(super) struct 台形に分けた形 {
    台形list: Vec<ぼかしを付けた台形>,
    水平なぼかしlist: Vec<四角形>,
}

impl M不変Data for 台形に分けた形 {}

impl 台形に分けた形 {
    pub(super) const fn from台形listと水平なぼかしlist(台形list: Vec<ぼかしを付けた台形>, 水平なぼかしlist: Vec<四角形>) -> Self {
        Self { 台形list, 水平なぼかしlist }
    }

    pub(super) fn 台形list(&self) -> &[ぼかしを付けた台形] {
        &self.台形list
    }

    pub(super) fn 水平なぼかしlist(&self) -> &[四角形] {
        &self.水平なぼかしlist
    }

    // @explain 頂点を共有しない全部の四角形(台形・左右のぼかし・水平なぼかし)。切り抜きとグラデーションで、四角形を1つずつ扱うときに使う。
    pub(super) fn calc四角形list(&self) -> Vec<四角形> {
        let mut 四角形list: Vec<四角形> = self.台形list.iter().flat_map(ぼかしを付けた台形::calc四角形list).collect();
        四角形list.extend_from_slice(&self.水平なぼかしlist);
        四角形list
    }
}
