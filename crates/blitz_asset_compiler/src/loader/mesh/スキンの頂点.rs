//! @explain JOINTS_0/WEIGHTS_0の抽出とジョイント添字のトポロジカル順への参照し直し(判断42)。

use blitz_engine::スキン頂点属性;

use crate::error::{ソースのglTFのreadError, ソースのglTFの値の確認Error};

use super::super::document::読み込んだGltf;
use super::super::skin::関節添字の対応;

pub(super) fn try_プリミティブのスキン属性を取り出す(
    gltf: &読み込んだGltf, プリミティブ: &gltf::Primitive<'_>, 関節添字の対応: &関節添字の対応, 頂点数: usize
) -> Result<Vec<スキン頂点属性>, ソースのglTFのreadError> {
    let 読み取り器 = プリミティブ.reader(|バッファ| gltf.バッファ一覧.get(バッファ.index()).map(Vec::as_slice));

    let 旧ジョイント一覧: Vec<[u16; 4]> = 読み取り器.read_joints(0).ok_or(ソースのglTFのreadError::スキン頂点属性なし)?.into_u16().collect();
    let ウェイト一覧: Vec<[f32; 4]> = 読み取り器.read_weights(0).ok_or(ソースのglTFのreadError::スキン頂点属性なし)?.into_f32().collect();

    if 旧ジョイント一覧.len() != 頂点数 || ウェイト一覧.len() != 頂点数 {
        return Err(ソースのglTFの値の確認Error::スキン頂点属性の要素数が頂点数と合わない {
            頂点数,
            ジョイント属性の要素数: 旧ジョイント一覧.len(),
            ウェイト属性の要素数: ウェイト一覧.len(),
        }
        .into());
    }

    旧ジョイント一覧.into_iter().zip(ウェイト一覧).map(|(旧添字組, ウェイト)| try_新添字組へ変換する(旧添字組, ウェイト, 関節添字の対応)).collect()
}

fn try_新添字組へ変換する(旧添字組: [u16; 4], ウェイト: [f32; 4], 関節添字の対応: &関節添字の対応) -> Result<スキン頂点属性, ソースのglTFのreadError> {
    let mut 新添字組 = [0u16; 4];
    for (出力, &旧添字) in 新添字組.iter_mut().zip(旧添字組.iter()) {
        let 旧添字usize = usize::from(旧添字);
        let 新添字usize = *関節添字の対応.旧添字から新添字.get(旧添字usize).ok_or(ソースのglTFの値の確認Error::スキン頂点の参照添字がジョイント数を超える {
            参照添字: 旧添字usize,
            ジョイント数: 関節添字の対応.旧添字から新添字.len(),
        })?;
        *出力 = u16::try_from(新添字usize).map_err(|原因| ソースのglTFの値の確認Error::ジョイント添字がu16に収まらない { 添字: 新添字usize, 原因 })?;
    }
    Ok(スキン頂点属性 {
        ジョイント添字: 新添字組, ウェイト
    })
}
