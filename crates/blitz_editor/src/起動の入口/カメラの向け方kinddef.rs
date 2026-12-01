//! シーンの3Dを描く前の指定のうち、この描画で全部のシーンビューのカメラをどう向けるかを定義する。

use blitz_design::{MValueObject, M不変Data};

/// カメラの向け方とは、この描画でカメラの向きをそのままにするか、全部のシーンビューのカメラを真下へ向けるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum カメラの向け方Kind {
    /// カメラの向きをそのままにする。
    そのまま,
    /// 全部のシーンビューのカメラを真下へ向ける。
    全部のシーンビューを真下へ向ける,
}

impl M不変Data for カメラの向け方Kind {}
impl MValueObject for カメラの向け方Kind {}

impl カメラの向け方Kind {
    /// 全部のシーンビューのカメラを真下へ向けるかを返す。
    pub(crate) fn 真下へ向けるか(self) -> bool {
        match self {
            Self::そのまま => false,
            Self::全部のシーンビューを真下へ向ける => true,
        }
    }
}
