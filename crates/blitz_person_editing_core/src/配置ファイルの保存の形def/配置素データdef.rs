//! @explain @contract @purpose 配置1件の保存の形。高さは書かない。キーは日本語の名前で固定し、Rust の欄の名前を変えても形式が変わらないようにする。

use blitz_chunk_editing_core::{チャンクの北西の角から測った水平の位置, チャンク座標};
use blitz_math::大域メートル;
use serde::Deserialize;

use super::人物の配置ファイルのreadError;
use crate::{人物の名前, 人物の識別子, 人物の配置};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct 配置素データ {
    #[serde(rename = "人物")]
    人物: String,
    #[serde(rename = "名前", default)]
    名前: Option<String>,
    #[serde(rename = "チャンク")]
    チャンク: チャンク素データ,
    #[serde(rename = "チャンクの中の位置")]
    チャンクの中の位置: チャンクの中の位置素データ,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct チャンク素データ {
    #[serde(rename = "東西の番号")]
    東西の番号: i32,
    #[serde(rename = "南北の番号")]
    南北の番号: i32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct チャンクの中の位置素データ {
    #[serde(rename = "東へ測った長さ")]
    東へ測った長さ: f64,
    #[serde(rename = "南へ測った長さ")]
    南へ測った長さ: f64,
}

impl 配置素データ {
    // @explain 引数 配置番号 は、配置の配列の中の何番目か(1から数える)であり、失敗の情報に添える。
    pub(super) fn try_into人物の配置(self, 配置番号: usize) -> Result<人物の配置, 人物の配置ファイルのreadError> {
        let 欄の失敗 = |欄: &'static str, 理由: String| 人物の配置ファイルのreadError::欄の値が正しくない { 配置番号, 欄, 理由 };
        let 識別子 = 人物の識別子::try_new(self.人物).map_err(|理由| 欄の失敗("人物", 理由.to_string()))?;
        let 東 = 大域メートル::try_new(self.チャンクの中の位置.東へ測った長さ).map_err(|理由| 欄の失敗("チャンクの中の位置の東へ測った長さ", 理由.to_string()))?;
        let 南 = 大域メートル::try_new(self.チャンクの中の位置.南へ測った長さ).map_err(|理由| 欄の失敗("チャンクの中の位置の南へ測った長さ", 理由.to_string()))?;
        let チャンク = チャンク座標::原点().with東西の番号(self.チャンク.東西の番号).with南北の番号(self.チャンク.南北の番号);
        let 配置 = 人物の配置::new(識別子, チャンク, チャンクの北西の角から測った水平の位置::from東と南へ測った長さ(東, 南));
        match self.名前 {
            Some(名前) => Ok(配置.with名前(人物の名前::try_new(名前).map_err(|理由| 欄の失敗("名前", 理由.to_string()))?)),
            None => Ok(配置),
        }
    }
}
