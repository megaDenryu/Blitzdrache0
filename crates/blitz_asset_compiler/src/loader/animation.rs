//! アニメーションクリップの読込。CUBICSPLINEは判断42により拒否する。

#[path = "animation/keyframe.rs"]
mod keyframe;
#[path = "animation/output.rs"]
mod output;
#[path = "animation/property.rs"]
mod property;
#[path = "animation/チャンネルの群.rs"]
mod チャンネルの群;

use blitz_math::秒;

use blitz_engine::{アニメーションクリップ, ジョイントアニメーションチャンネル};

use crate::error::ソースのglTFのreadError;

use super::document::読み込んだGltf;
use super::skin::関節添字の対応;

pub(super) fn try_gltfからアニメーションクリップlistを作る(
    gltf: &読み込んだGltf, 関節添字の対応: &関節添字の対応, ジョイント数: usize
) -> Result<Vec<アニメーションクリップ>, ソースのglTFのreadError> {
    gltf.document
        .animations()
        .enumerate()
        .map(|(添字, アニメーション)| {
            let 名前 = アニメーション.name().map(str::to_string).unwrap_or_else(|| format!("animation_{添字}"));
            let ジョイントチャンネル一覧 = チャンネルの群::try_ジョイントチャンネル一覧を取り出す(gltf, &アニメーション, 関節添字の対応, ジョイント数)?;
            let 継続秒 = calc継続秒(&ジョイントチャンネル一覧);
            Ok(アニメーションクリップ::try_new(名前, 継続秒, ジョイントチャンネル一覧)?)
        })
        .collect()
}

/// 全チャンネルの最終キー時刻の最大値を継続秒とする(glTFに明示の尺フィールドが無いため)。
fn calc継続秒(一覧: &[ジョイントアニメーションチャンネル]) -> 秒 {
    let mut 最大 = 秒::default();
    for チャンネル in 一覧 {
        for 候補 in [
            チャンネル.平行移動.as_ref().and_then(|c| c.時刻列().last()),
            チャンネル.回転.as_ref().and_then(|c| c.時刻列().last()),
            チャンネル.スケール.as_ref().and_then(|c| c.時刻列().last()),
        ]
        .into_iter()
        .flatten()
        {
            if *候補 > 最大 {
                最大 = *候補;
            }
        }
    }
    最大
}
