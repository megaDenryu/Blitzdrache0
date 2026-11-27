//! 二重線。

use blitz_design::{MValueObject, M不変Data};

use super::折れ線;
use crate::幾何::ずれ;

/// 二重線とは、同じ輪郭を外の線と内の線の2本の折れ線で表したもののことである。内の線は外の線から、進む向きの右側(時計回りなら図形の内側)へ寄せてある。
#[derive(Debug, Clone, PartialEq)]
pub struct 二重線 {
    外の線: 折れ線,
    内の線: 折れ線,
}

impl M不変Data for 二重線 {}
impl MValueObject for 二重線 {}

impl 二重線 {
    /// 外の線と内の線から作る。
    pub fn from外の線と内の線(外の線: 折れ線, 内の線: 折れ線) -> Self {
        Self { 外の線, 内の線 }
    }

    /// 外の線。
    pub fn 外の線(&self) -> &折れ線 {
        &self.外の線
    }

    /// 内の線。
    pub fn 内の線(&self) -> &折れ線 {
        &self.内の線
    }

    /// 2本ともずれだけ動かした二重線。
    #[must_use]
    pub fn with平行移動(&self, ずれ: ずれ) -> Self {
        Self {
            外の線: self.外の線.with平行移動(ずれ),
            内の線: self.内の線.with平行移動(ずれ),
        }
    }

    /// 縦の位置が基準より下にある部分を、2本とも切り落とした二重線。開いた二重線に使う。
    #[must_use]
    pub fn with基準より下を切り落とす(&self, 基準のy: f64) -> Self {
        Self {
            外の線: self.外の線.with基準より下を切り落とす(基準のy),
            内の線: self.内の線.with基準より下を切り落とす(基準のy),
        }
    }
}
