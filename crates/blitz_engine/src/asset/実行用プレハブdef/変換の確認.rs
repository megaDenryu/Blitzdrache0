//! @contract 根と形の置き方に使える変換の条件を確認する。

use blitz_math::{クォータニオン, ローカル, 変換};

use super::プレハブの生成Error;
use crate::asset::静的TRS;

pub(super) fn checkアフィン変換(値: 変換<ローカル, ローカル>) -> Result<(), プレハブの生成Error> {
    let [x, y, z, w] = 値.gpu境界用の列優先配列();
    if !値.全成分が有限か() || [x[3], y[3], z[3], w[3]] != [0.0, 0.0, 0.0, 1.0] || !値.逆変換する().全成分が有限か() {
        return Err(プレハブの生成Error::アフィン変換が不正);
    }
    Ok(())
}

pub(super) fn checkローカル変換(値: 静的TRS) -> Result<(), プレハブの生成Error> {
    if !値.平行移動().有限か() {
        return Err(プレハブの生成Error::位置が非有限);
    }
    クォータニオン::<ローカル, ローカル>::try_from単位長のxyzw配列(値.回転().境界用xyzw配列())?;
    if !値.スケール().境界用xyz配列().into_iter().all(|倍率| 倍率.is_finite() && 倍率 > 0.0) {
        return Err(プレハブの生成Error::大きさが不正);
    }
    Ok(())
}
