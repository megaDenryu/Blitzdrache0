//! @external @explain 逆バインド行列一覧の読み取り。未指定は単位行列で補う(glTF仕様の既定)。

use crate::error::{ソースのglTFのreadError, ソースのglTFの値の確認Error};

use super::super::document::読み込んだGltf;

const 単位行列: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// @contract 戻り値は旧添字(スキンの`joints()`順)で並ぶ。
pub(super) fn try_逆バインド行列一覧を読む(gltf: &読み込んだGltf, スキン: &gltf::Skin<'_>, ジョイント数: usize) -> Result<Vec<[[f32; 4]; 4]>, ソースのglTFのreadError> {
    let 読み取り器 = スキン.reader(|バッファ| gltf.バッファ一覧.get(バッファ.index()).map(Vec::as_slice));
    let 一覧: Vec<[[f32; 4]; 4]> = match 読み取り器.read_inverse_bind_matrices() {
        Some(反復子) => 反復子.collect(),
        None => vec![単位行列; ジョイント数],
    };

    if 一覧.len() != ジョイント数 {
        return Err(ソースのglTFの値の確認Error::逆バインド行列の個数がジョイント数と合わない { 行列数: 一覧.len(), ジョイント数 }.into());
    }
    Ok(一覧)
}
