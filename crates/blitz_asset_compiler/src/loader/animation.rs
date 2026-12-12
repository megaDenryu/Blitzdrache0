//! アニメーションクリップの読込。glTF のサンプラー(STEP・LINEAR・CUBICSPLINE)を読み、秒で書いたキーの列として、エンジンの「秒で書いたキーの列から作る口」へ渡す。実行用の形へ写す規則はその口が持つので、ここには書かない。

#[path = "animation/keyframe.rs"]
mod keyframe;
#[path = "animation/output.rs"]
mod output;
#[path = "animation/property.rs"]
mod property;
#[path = "animation/チャンネルの群.rs"]
mod チャンネルの群;

use blitz_engine::アニメーションクリップ;

use crate::error::ソースのglTFのreadError;

use super::document::読み込んだGltf;
use super::skin::関節添字の対応;
use チャンネルの群::読んだチャンネルの群;

pub(super) fn try_gltfからアニメーションクリップlistを作る(
    gltf: &読み込んだGltf, 関節添字の対応: &関節添字の対応, ジョイント数: usize
) -> Result<Vec<アニメーションクリップ>, ソースのglTFのreadError> {
    gltf.document
        .animations()
        .enumerate()
        .map(|(添字, アニメーション)| {
            let 名前 = アニメーション.name().map(str::to_string).unwrap_or_else(|| format!("animation_{添字}"));
            読んだチャンネルの群::try_fromアニメーション(gltf, &アニメーション, 関節添字の対応, ジョイント数)?.try_intoアニメーションクリップ(名前)
        })
        .collect()
}
