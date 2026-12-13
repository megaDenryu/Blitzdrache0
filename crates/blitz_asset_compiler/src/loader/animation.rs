//! アニメーションクリップの読込。glTF のサンプラー(STEP・LINEAR・CUBICSPLINE)を読み、秒で書いたキーの列として、エンジンの関数(`アニメーションクリップ::try_from秒で書いたキーの列`)へ渡す。実行用の形へ写す規則はその関数が持つので、ここには書かない。

#[path = "animation/keyframe.rs"]
mod keyframe;
#[path = "animation/output.rs"]
mod output;
#[path = "animation/property.rs"]
mod property;
#[path = "animation/アニメーションのチャンネル.rs"]
mod アニメーションのチャンネル;

use blitz_engine::アニメーションクリップ;

use crate::error::ソースのglTFのreadError;

use super::document::読み込んだGltf;
use super::skin::関節添字の対応;
use アニメーションのチャンネル::読んだアニメーションのチャンネル;

pub(super) fn try_gltfからアニメーションクリップlistを作る(
    gltf: &読み込んだGltf, 関節添字の対応: &関節添字の対応, ジョイント数: usize
) -> Result<Vec<アニメーションクリップ>, ソースのglTFのreadError> {
    gltf.document
        .animations()
        .enumerate()
        .map(|(添字, アニメーション)| {
            let 名前 = アニメーション.name().map(str::to_string).unwrap_or_else(|| format!("animation_{添字}"));
            読んだアニメーションのチャンネル::try_fromアニメーション(gltf, &アニメーション, 関節添字の対応, ジョイント数)?.try_intoアニメーションクリップ(名前)
        })
        .collect()
}
