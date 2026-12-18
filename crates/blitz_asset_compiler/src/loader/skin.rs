//! @explain スキン読込: メッシュを持つノードのスキンをトポロジカル順に並べ替えて取り出す(判断42)。

#[path = "skin/ジョイントの順序.rs"]
mod ジョイントの順序;
#[path = "skin/逆バインド行列.rs"]
mod 逆バインド行列;

use std::collections::HashMap;

use blitz_math::{クォータニオン, 位置, 変換, 軸ごとの倍率};

use blitz_engine::{TRSの成分の生成Error, ジョイント, スキンデータ, 静的TRS};

use crate::error::ソースのglTFのreadError;

use super::document::読み込んだGltf;

/// @coupled スキン読込で得られるジョイント添字の対応表。JOINTS_0の参照し直し(mesh)と
/// アニメーション対象ノードの解決(animation)の両方から参照する。
pub(super) struct 関節添字の対応 {
    pub(super) 旧添字から新添字: Vec<usize>,
    pub(super) グローバルノードから新添字: HashMap<usize, usize>,
}

/// @contract `対象メッシュ添字`を持つノードのスキンを読み込む。スキンが無ければ`None`。
pub(super) fn try_スキンを取り出す(gltf: &読み込んだGltf, 対象メッシュ添字: usize) -> Result<Option<(スキンデータ, 関節添字の対応)>, ソースのglTFのreadError> {
    let Some(スキン) = メッシュを持つノードのスキン(gltf, 対象メッシュ添字) else {
        return Ok(None);
    };

    let 親ノード添字表 = ジョイントの順序::親ノード添字表を作る(&gltf.document);
    let 旧ジョイントノード一覧: Vec<gltf::Node<'_>> = スキン.joints().collect();
    let 旧グローバル一覧: Vec<usize> = 旧ジョイントノード一覧.iter().map(gltf::Node::index).collect();
    let 並べ替え = ジョイントの順序::calcトポロジカル順(&旧グローバル一覧, &親ノード添字表);
    let ジョイント数 = 旧グローバル一覧.len();
    let 逆バインド一覧 = 逆バインド行列::try_逆バインド行列一覧を読む(gltf, &スキン, ジョイント数)?;

    let mut ジョイント一覧 = Vec::with_capacity(ジョイント数);
    for 新添字 in 0..ジョイント数 {
        let 旧添字 = 並べ替え.新から旧[新添字];
        let 親新添字 = 並べ替え.旧親添字一覧[旧添字].map(|親旧添字| 並べ替え.旧から新[親旧添字]);
        ジョイント一覧.push(ジョイント::try_new(親新添字, 変換::from列優先配列(逆バインド一覧[旧添字]), try_バインド時姿勢を読む(&旧ジョイントノード一覧[旧添字])?)?);
    }

    let グローバルノードから新添字 = 旧グローバル一覧.iter().enumerate().map(|(旧添字, &グローバル)| (グローバル, 並べ替え.旧から新[旧添字])).collect();

    Ok(Some((
        スキンデータ { ジョイント一覧 },
        関節添字の対応 {
            旧添字から新添字: 並べ替え.旧から新,
            グローバルノードから新添字,
        },
    )))
}

/// @explain @contract ノードの静的ローカル姿勢(判断49)。行列指定のノードでも`Transform::decomposed`が
/// TRSへ分解するため、指定方式によらず一様に扱える。回転は正規化して受け入れ、長さが0に近い回転を拒む。
fn try_バインド時姿勢を読む(ノード: &gltf::Node<'_>) -> Result<静的TRS, ソースのglTFのreadError> {
    let (平行移動, 回転, スケール) = ノード.transform().decomposed();
    let 平行移動 = 位置::try_from_xyz配列(平行移動).map_err(|_| TRSの成分の生成Error::平行移動が非有限)?;
    let 回転 = クォータニオン::try_from_xyzw配列(回転).map_err(|_| TRSの成分の生成Error::回転が不正)?;
    let スケール = 軸ごとの倍率::try_from_xyz配列(スケール).map_err(|_| TRSの成分の生成Error::スケールが非有限)?;
    Ok(静的TRS::new(平行移動, 回転, スケール))
}

fn メッシュを持つノードのスキン(gltf: &読み込んだGltf, 対象メッシュ添字: usize) -> Option<gltf::Skin<'_>> {
    gltf.document.nodes().find_map(|ノード| {
        let ノードのメッシュ添字 = ノード.mesh()?.index();
        if ノードのメッシュ添字 == 対象メッシュ添字 { ノード.skin() } else { None }
    })
}
