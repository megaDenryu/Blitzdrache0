//! 1アニメーション分のチャンネルをジョイント添字ごとへ振り分ける。

use blitz_engine::ジョイントアニメーションチャンネル;

use crate::error::ソースのglTFのreadError;

use super::super::document::読み込んだGltf;
use super::super::skin::関節添字の対応;
use super::property;

pub(super) fn try_ジョイントチャンネル一覧を取り出す(
    gltf: &読み込んだGltf,
    アニメーション: &gltf::Animation<'_>,
    関節添字の対応: &関節添字の対応,
    ジョイント数: usize,
) -> Result<Vec<ジョイントアニメーションチャンネル>, ソースのglTFのreadError> {
    let mut 一覧 = vec![ジョイントアニメーションチャンネル::empty(); ジョイント数];

    for チャンネル in アニメーション.channels() {
        let 対象ノード添字 = チャンネル.target().node().index();
        let Some(&ジョイント添字) = 関節添字の対応.グローバルノードから新添字.get(&対象ノード添字) else {
            continue;
        };

        let 読み取り器 = チャンネル.reader(|バッファ| gltf.バッファ一覧.get(バッファ.index()).map(Vec::as_slice));
        property::try_プロパティを反映する(読み取り器, チャンネル.target().property(), チャンネル.sampler().interpolation(), &mut 一覧[ジョイント添字])?;
    }

    Ok(一覧)
}
