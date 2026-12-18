//! @explain 円柱の頂点の位置の保存の形。周の比と高さの比で持つ。

use serde::{Deserialize, Serialize};

use super::周の比素データdef::周の比素データ;
use super::既約分数素データdef::既約分数素データ;
use crate::{モデルの値の確認Error, 円柱の頂点の位置};

#[derive(Serialize, Deserialize)]
pub(crate) struct 円柱の頂点の位置素データ {
    周の比: 周の比素データ,
    高さの比: 既約分数素データ,
}

impl 円柱の頂点の位置素データ {
    pub(crate) fn from円柱の頂点の位置(位置: 円柱の頂点の位置) -> Self {
        Self {
            周の比: 周の比素データ::from周の比(位置.周の比()),
            高さの比: 既約分数素データ::from既約分数(位置.高さの比()),
        }
    }

    pub(crate) fn try_into円柱の頂点の位置(self) -> Result<円柱の頂点の位置, モデルの値の確認Error> {
        Ok(円柱の頂点の位置::from周の比と高さの比(self.周の比.try_into周の比()?, self.高さの比.try_into既約分数()?))
    }
}
