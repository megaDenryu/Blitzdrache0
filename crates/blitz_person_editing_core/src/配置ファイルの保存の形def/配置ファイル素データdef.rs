//! @explain 暫定の配置ファイルの保存の形の全体。

use serde::Deserialize;
use serde::de::IgnoredAny;

use super::{人物の配置ファイルのreadError, 配置素データ};
use crate::人物の配置ファイル;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 配置ファイル素データ {
    #[serde(rename = "リリースバージョン")]
    _読み捨てるリリースバージョン: Option<IgnoredAny>, // 組のキー。組は読む前に確認済みなので、ここでは読み捨てる。
    #[serde(rename = "開発バージョン")]
    _読み捨てる開発バージョン: Option<IgnoredAny>,
    #[serde(rename = "配置", default)]
    配置list: Vec<配置素データ>,
}

impl 配置ファイル素データ {
    pub(super) fn try_into人物の配置ファイル(self) -> Result<人物の配置ファイル, 人物の配置ファイルのreadError> {
        let 配置list = self.配置list.into_iter().enumerate().map(|(位置, 配置)| 配置.try_into人物の配置(位置 + 1)).collect::<Result<Vec<_>, _>>()?;
        Ok(人物の配置ファイル::new(配置list))
    }
}
