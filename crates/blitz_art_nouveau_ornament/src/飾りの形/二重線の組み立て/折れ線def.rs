//! 折れ線。

use blitz_design::{MValueObject, M不変Data};

use crate::幾何::{ずれ, 点};

/// 折れ線とは、点を順に直線でつないだ線のことである。閉じているときは、最後の点から最初の点へも直線でつなぐ。
#[derive(Debug, Clone, PartialEq)]
pub struct 折れ線 {
    点list: Vec<点>,
    閉じているか: bool,
}

impl M不変Data for 折れ線 {}
impl MValueObject for 折れ線 {}

impl 折れ線 {
    /// 点の列と、閉じているかから作る。
    pub fn from点list(点list: Vec<点>, 閉じているか: bool) -> Self {
        Self { 点list, 閉じているか }
    }

    /// つなぐ順の点。
    pub fn 点list(&self) -> &[点] {
        &self.点list
    }

    /// 最後の点から最初の点へもつなぐか。
    pub fn 閉じているか(&self) -> bool {
        self.閉じているか
    }

    /// すべての点をずれだけ動かした折れ線。
    #[must_use]
    pub fn with平行移動(&self, ずれ: ずれ) -> Self {
        Self {
            点list: self.点list.iter().map(|点| *点 + ずれ).collect(),
            閉じているか: self.閉じているか,
        }
    }

    /// 縦の位置が基準より下にある部分を切り落とした折れ線。基準をまたぐ辺は、基準の高さで切る。両端を閉じない折れ線に使う。
    #[must_use]
    pub fn with基準より下を切り落とす(&self, 基準のy: f64) -> Self {
        let mut 切った点list = Vec::new();
        if let Some(最初の点) = self.点list.first().filter(|点| 点.y() <= 基準のy) {
            切った点list.push(*最初の点);
        }
        for 組 in self.点list.windows(2) {
            let (前, 次) = (組[0], 組[1]);
            let (前は基準の上か, 次は基準の上か) = (前.y() <= 基準のy, 次.y() <= 基準のy);
            if 前は基準の上か != 次は基準の上か {
                let 割合 = (基準のy - 前.y()) / (次.y() - 前.y());
                切った点list.push(点::from座標(前.x() + (次.x() - 前.x()) * 割合, 基準のy));
            }
            if 次は基準の上か {
                切った点list.push(次);
            }
        }
        Self {
            点list: 切った点list,
            閉じているか: self.閉じているか,
        }
    }
}
