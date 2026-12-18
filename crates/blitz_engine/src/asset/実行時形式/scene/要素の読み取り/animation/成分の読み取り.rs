//! @explain @coupled アニメーションのキーが持つ値と毎秒の接線の、成分の配列からの読み取り。平行移動・回転・スケールの3つの成分ごとに、値を作る関数と接線を作る関数を持つ。
//! 版8の読み取りと、値だけを持つ古い版の読み取りが共有する。

use crate::asset::TRSの成分Kind;
use crate::asset::TRSの成分の生成Error;
use crate::asset::実行時形式::{アニメーションの読み書きError, シーン内容の読み書きError, バイト列の読み書きError};
use blitz_math::{クォータニオン, ローカル, 位置, 位置の毎秒の接線, 倍率の毎秒の接線, 毎秒の接線, 軸ごとの倍率};

use super::super::super::bytes::読取位置;

pub(super) fn try_成分を読む<const 成分数: usize>(入力: &mut 読取位置<'_>) -> Result<[f32; 成分数], バイト列の読み書きError> {
    let mut 成分 = [0.0_f32; 成分数];
    for 要素 in &mut 成分 {
        *要素 = 入力.try_f32()?;
    }
    Ok(成分)
}

pub(super) fn try_平行移動を作る(成分: [f32; 3]) -> Result<位置<ローカル>, シーン内容の読み書きError> {
    位置::try_from_xyz配列(成分).map_err(|_| シーン内容の読み書きError::キーフレームの値が不正(TRSの成分の生成Error::平行移動が非有限))
}

pub(super) fn try_回転を作る(成分: [f32; 4]) -> Result<クォータニオン<ローカル, ローカル>, シーン内容の読み書きError> {
    クォータニオン::try_from単位長のxyzw配列(成分).map_err(|_| シーン内容の読み書きError::キーフレームの値が不正(TRSの成分の生成Error::回転が不正))
}

pub(super) fn try_スケールを作る(成分: [f32; 3]) -> Result<軸ごとの倍率, シーン内容の読み書きError> {
    軸ごとの倍率::try_from_xyz配列(成分).map_err(|_| シーン内容の読み書きError::キーフレームの値が不正(TRSの成分の生成Error::スケールが非有限))
}

pub(super) fn try_平行移動の接線を作る(成分: [f32; 3]) -> Result<位置の毎秒の接線<ローカル>, シーン内容の読み書きError> {
    位置の毎秒の接線::try_from_xyz配列(成分).map_err(|_| アニメーションの読み書きError::接線が非有限 { 成分: TRSの成分Kind::平行移動 }.into())
}

pub(super) fn try_回転の接線を作る(成分: [f32; 4]) -> Result<毎秒の接線<ローカル, ローカル>, シーン内容の読み書きError> {
    毎秒の接線::try_from_xyzw配列(成分).map_err(|_| アニメーションの読み書きError::接線が非有限 { 成分: TRSの成分Kind::回転 }.into())
}

pub(super) fn try_スケールの接線を作る(成分: [f32; 3]) -> Result<倍率の毎秒の接線, シーン内容の読み書きError> {
    倍率の毎秒の接線::try_from_xyz配列(成分).map_err(|_| アニメーションの読み書きError::接線が非有限 { 成分: TRSの成分Kind::スケール }.into())
}
