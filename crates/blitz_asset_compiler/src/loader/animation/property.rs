//! @external @explain 1つのglTFのチャンネルの出力から、成分ごとの秒で書いたチャンネル(時刻・値・補間の組)を読み取る。
//! CUBICSPLINE の出力は、キーごとに「入りの接線・値・出の接線」の3要素が並ぶ(glTF 2.0)ので、3つに分けて、接線は成分の配列から作る関数で作る。回転の接線は長さ1へそろえない。
//! モーフターゲットウェイトはM8スコープ外のため、呼び手(`読んだアニメーションの全チャンネルと長さdef`)が読み飛ばす(判断42)。

use blitz_engine::{TRSの成分Kind, TRSの成分の生成Error, チャンネルの値, 秒で書いたキーの補間, 秒で書いたチャンネル};
use blitz_math::{クォータニオン, ローカル, 位置, 位置の毎秒の接線, 倍率の毎秒の接線, 毎秒の接線, 秒, 軸ごとの倍率};

use crate::error::{ソースのglTFのreadError, ソースのglTFの値の確認Error};

use super::output::{try_スケール出力を読む, try_回転出力を読む, try_平行移動出力を読む};

pub(super) fn try_平行移動のチャンネルを読む<'a, 's, F>(
    読み取り器: &gltf::animation::util::Reader<'a, 's, F>,
    補間方式: gltf::animation::Interpolation,
    時刻list: Vec<秒>,
) -> Result<秒で書いたチャンネル<位置<ローカル>>, ソースのglTFのreadError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    try_チャンネルを組み立てる(時刻list, try_平行移動出力を読む(読み取り器)?, 補間方式, 平行移動の値を作る, 平行移動の接線を作る)
}

pub(super) fn try_回転のチャンネルを読む<'a, 's, F>(
    読み取り器: &gltf::animation::util::Reader<'a, 's, F>,
    補間方式: gltf::animation::Interpolation,
    時刻list: Vec<秒>,
) -> Result<秒で書いたチャンネル<クォータニオン<ローカル, ローカル>>, ソースのglTFのreadError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    try_チャンネルを組み立てる(時刻list, try_回転出力を読む(読み取り器)?, 補間方式, 回転の値を作る, 回転の接線を作る)
}

pub(super) fn try_スケールのチャンネルを読む<'a, 's, F>(
    読み取り器: &gltf::animation::util::Reader<'a, 's, F>,
    補間方式: gltf::animation::Interpolation,
    時刻list: Vec<秒>,
) -> Result<秒で書いたチャンネル<軸ごとの倍率>, ソースのglTFのreadError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    try_チャンネルを組み立てる(時刻list, try_スケール出力を読む(読み取り器)?, 補間方式, スケールの値を作る, スケールの接線を作る)
}

// @explain @contract サンプラーの補間に従って出力を値と接線へ分け、秒で書いたチャンネルにする。STEP と LINEAR の出力はキーごとに値1つであり、接線はエンジンの関数が0にする。
// STEP と LINEAR で出力の数がキーの数と合わないときは、エンジンの関数が列の長さの食い違いとして断る。
fn try_チャンネルを組み立てる<値: チャンネルの値, 要素: Copy>(
    時刻list: Vec<秒>,
    出力list: Vec<要素>,
    補間方式: gltf::animation::Interpolation,
    値を作る: fn(要素) -> Result<値, ソースのglTFのreadError>,
    接線を作る: fn(要素) -> Result<値::接線, ソースのglTFのreadError>,
) -> Result<秒で書いたチャンネル<値>, ソースのglTFのreadError> {
    let 補間 = match 補間方式 {
        gltf::animation::Interpolation::Step => 秒で書いたキーの補間::ステップ,
        gltf::animation::Interpolation::Linear => 秒で書いたキーの補間::線形,
        gltf::animation::Interpolation::CubicSpline => return try_三次スプラインのチャンネルを組み立てる(時刻list, &出力list, 値を作る, 接線を作る),
    };
    let 値list = 出力list.into_iter().map(値を作る).collect::<Result<Vec<_>, _>>()?;
    Ok(秒で書いたチャンネル::from時刻listと値listと補間(時刻list, 値list, 補間))
}

fn try_三次スプラインのチャンネルを組み立てる<値: チャンネルの値, 要素: Copy>(
    時刻list: Vec<秒>,
    出力list: &[要素],
    値を作る: fn(要素) -> Result<値, ソースのglTFのreadError>,
    接線を作る: fn(要素) -> Result<値::接線, ソースのglTFのreadError>,
) -> Result<秒で書いたチャンネル<値>, ソースのglTFのreadError> {
    let キー数 = 時刻list.len();
    if 出力list.len() != キー数 * 3 {
        return Err(ソースのglTFの値の確認Error::三次スプラインの出力数がキー数の3倍と合わない { キー数, 出力数: 出力list.len() }.into());
    }
    let mut 入りの接線list = Vec::with_capacity(キー数);
    let mut 値list = Vec::with_capacity(キー数);
    let mut 出の接線list = Vec::with_capacity(キー数);
    for キーの3要素 in 出力list.chunks_exact(3) {
        入りの接線list.push(接線を作る(キーの3要素[0])?);
        値list.push(値を作る(キーの3要素[1])?);
        出の接線list.push(接線を作る(キーの3要素[2])?);
    }
    Ok(秒で書いたチャンネル::from時刻listと値listと補間(
        時刻list,
        値list,
        秒で書いたキーの補間::三次スプライン { 入りの接線list, 出の接線list },
    ))
}

fn 平行移動の値を作る(成分: [f32; 3]) -> Result<位置<ローカル>, ソースのglTFのreadError> {
    位置::try_from_xyz配列(成分).map_err(|_| ソースのglTFのreadError::キーフレームの値不正(TRSの成分の生成Error::平行移動が非有限))
}

fn 平行移動の接線を作る(成分: [f32; 3]) -> Result<位置の毎秒の接線<ローカル>, ソースのglTFのreadError> {
    位置の毎秒の接線::try_from_xyz配列(成分).map_err(|_| ソースのglTFの値の確認Error::キーフレームの接線が非有限 { 成分: TRSの成分Kind::平行移動 }.into())
}

fn 回転の値を作る(成分: [f32; 4]) -> Result<クォータニオン<ローカル, ローカル>, ソースのglTFのreadError> {
    クォータニオン::try_from_xyzw配列(成分).map_err(|_| ソースのglTFのreadError::キーフレームの値不正(TRSの成分の生成Error::回転が不正))
}

fn 回転の接線を作る(成分: [f32; 4]) -> Result<毎秒の接線<ローカル, ローカル>, ソースのglTFのreadError> {
    毎秒の接線::try_from_xyzw配列(成分).map_err(|_| ソースのglTFの値の確認Error::キーフレームの接線が非有限 { 成分: TRSの成分Kind::回転 }.into())
}

fn スケールの値を作る(成分: [f32; 3]) -> Result<軸ごとの倍率, ソースのglTFのreadError> {
    軸ごとの倍率::try_from_xyz配列(成分).map_err(|_| ソースのglTFのreadError::キーフレームの値不正(TRSの成分の生成Error::スケールが非有限))
}

fn スケールの接線を作る(成分: [f32; 3]) -> Result<倍率の毎秒の接線, ソースのglTFのreadError> {
    倍率の毎秒の接線::try_from_xyz配列(成分).map_err(|_| ソースのglTFの値の確認Error::キーフレームの接線が非有限 { 成分: TRSの成分Kind::スケール }.into())
}
