//! 1チャンネルの読み取り結果をプロパティ種別ごとにジョイントチャンネルへ格納する。
//! モーフターゲットウェイトはM8スコープ外のため読み飛ばす(判断42)。

use blitz_engine::{TRSの成分の生成Error, ジョイントアニメーションチャンネル, チャンネル, 補間Kind};
use blitz_math::{クォータニオン, 位置, 軸ごとの倍率};

use crate::error::ソースのglTFの読み取りError;

use super::keyframe;
use super::output::{try_スケール出力を読む, try_回転出力を読む, try_平行移動出力を読む};

pub(super) fn try_プロパティを反映する<'a, 's, F>(
    読み取り器: gltf::animation::util::Reader<'a, 's, F>,
    プロパティ: gltf::animation::Property,
    補間元: gltf::animation::Interpolation,
    格納先: &mut ジョイントアニメーションチャンネル,
) -> Result<(), ソースのglTFの読み取りError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    if matches!(プロパティ, gltf::animation::Property::MorphTargetWeights) {
        return Ok(());
    }
    let 補間 = keyframe::try_補間種別を変換する(補間元)?;
    let 時刻列 = try_時刻列を読む(&読み取り器)?;

    match プロパティ {
        gltf::animation::Property::Translation => {
            let 値列 = try_平行移動出力を読む(&読み取り器)?
                .into_iter()
                .map(|成分| 位置::try_fromxyz配列(成分).map_err(|_| TRSの成分の生成Error::平行移動が非有限))
                .collect::<Result<Vec<_>, _>>();
            格納先.平行移動 = Some(try_チャンネルを組み立てる(時刻列, 値列.map_err(ソースのglTFの読み取りError::キーフレームの値不正)?, 補間)?);
        }
        gltf::animation::Property::Rotation => {
            let 値列 = try_回転出力を読む(&読み取り器)?
                .into_iter()
                .map(|[x, y, z, w]| クォータニオン::try_new(x, y, z, w).map_err(|_| TRSの成分の生成Error::回転が不正))
                .collect::<Result<Vec<_>, _>>();
            格納先.回転 = Some(try_チャンネルを組み立てる(時刻列, 値列.map_err(ソースのglTFの読み取りError::キーフレームの値不正)?, 補間)?);
        }
        gltf::animation::Property::Scale => {
            let 値列 = try_スケール出力を読む(&読み取り器)?
                .into_iter()
                .map(|成分| 軸ごとの倍率::try_fromxyz配列(成分).map_err(|_| TRSの成分の生成Error::スケールが非有限))
                .collect::<Result<Vec<_>, _>>();
            格納先.スケール = Some(try_チャンネルを組み立てる(時刻列, 値列.map_err(ソースのglTFの読み取りError::キーフレームの値不正)?, 補間)?);
        }
        gltf::animation::Property::MorphTargetWeights => {}
    }
    Ok(())
}

fn try_チャンネルを組み立てる<値>(時刻列: Vec<f32>, 値列: Vec<値>, 補間: 補間Kind) -> Result<チャンネル<値>, ソースのglTFの読み取りError> {
    Ok(チャンネル::try_new(keyframe::try_時刻列を変換する(時刻列)?, 値列, 補間)?)
}

fn try_時刻列を読む<'a, 's, F>(読み取り器: &gltf::animation::util::Reader<'a, 's, F>) -> Result<Vec<f32>, ソースのglTFの読み取りError>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    読み取り器
        .read_inputs()
        .map(Iterator::collect)
        .ok_or_else(|| ソースのglTFの読み取りError::解析失敗("アニメーション入力の読み取りに失敗した".to_string()))
}
