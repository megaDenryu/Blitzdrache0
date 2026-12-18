//! @explain サンプラーの入力(キーの時刻)を、秒の列として読む。

use blitz_math::秒;

use crate::error::{ソースのglTFのreadError, ソースのglTFの値の確認Error};

pub(super) fn try_時刻listを読む<'a, 's, F>(読み取り器: &gltf::animation::util::Reader<'a, 's, F>) -> Result<Vec<秒>, ソースのglTFのreadError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    let 時刻列 = 読み取り器.read_inputs().ok_or(ソースのglTFの値の確認Error::アニメーション入力を読めない)?;
    Ok(時刻列.map(秒::try_new).collect::<Result<_, _>>()?)
}
