//! 台形に分けた形。

use blitz_design::M不変Data;

use super::{ぼかしを付けた台形, 四角形};

// 台形に分けた形とは、1つの塗る領域を nonzero の規則で分けた、ぼかしを付けた台形の並びと、水平な境目の縁のぼかしの四角形の並びのことである。
#[derive(Debug, Clone)]
pub(super) struct 台形に分けた形 {
    台形List: Vec<ぼかしを付けた台形>,
    水平なぼかしList: Vec<四角形>,
}

impl M不変Data for 台形に分けた形 {}

impl 台形に分けた形 {
    pub(super) const fn new(台形List: Vec<ぼかしを付けた台形>, 水平なぼかしList: Vec<四角形>) -> Self {
        Self { 台形List, 水平なぼかしList }
    }

    pub(super) fn 台形List(&self) -> &[ぼかしを付けた台形] {
        &self.台形List
    }

    pub(super) fn 水平なぼかしList(&self) -> &[四角形] {
        &self.水平なぼかしList
    }

    // 頂点を共有しない全部の四角形(台形・左右のぼかし・水平なぼかし)。切り抜きと色の傾きで、四角形を1つずつ扱うときに使う。
    pub(super) fn calc四角形List(&self) -> Vec<四角形> {
        let mut 四角形List: Vec<四角形> = self.台形List.iter().flat_map(ぼかしを付けた台形::calc四角形List).collect();
        四角形List.extend_from_slice(&self.水平なぼかしList);
        四角形List
    }
}
