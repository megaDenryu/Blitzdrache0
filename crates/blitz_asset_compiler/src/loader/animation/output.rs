//! @explain @coupled プロパティ種別ごとのサンプラー出力読み取り。回転はf32へ揃え、正規化は値を型へ通す`property.rs`の`クォータニオン::try_from_xyzw配列`が行う。

use crate::error::{ソースのglTFのreadError, ソースのglTFの値の確認Error};

pub(super) fn try_平行移動出力を読む<'a, 's, F>(読み取り器: &gltf::animation::util::Reader<'a, 's, F>) -> Result<Vec<[f32; 3]>, ソースのglTFのreadError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    match 読み取り器.read_outputs() {
        Some(gltf::animation::util::ReadOutputs::Translations(反復子)) => Ok(反復子.collect()),
        _ => Err(ソースのglTFの値の確認Error::平行移動チャンネルの出力型が合わない.into()),
    }
}

pub(super) fn try_スケール出力を読む<'a, 's, F>(読み取り器: &gltf::animation::util::Reader<'a, 's, F>) -> Result<Vec<[f32; 3]>, ソースのglTFのreadError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    match 読み取り器.read_outputs() {
        Some(gltf::animation::util::ReadOutputs::Scales(反復子)) => Ok(反復子.collect()),
        _ => Err(ソースのglTFの値の確認Error::スケールチャンネルの出力型が合わない.into()),
    }
}

pub(super) fn try_回転出力を読む<'a, 's, F>(読み取り器: &gltf::animation::util::Reader<'a, 's, F>) -> Result<Vec<[f32; 4]>, ソースのglTFのreadError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    match 読み取り器.read_outputs() {
        Some(gltf::animation::util::ReadOutputs::Rotations(反復子)) => Ok(反復子.into_f32().collect()),
        _ => Err(ソースのglTFの値の確認Error::回転チャンネルの出力型が合わない.into()),
    }
}
