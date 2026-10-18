//! D32の並びを読み、標準Zと逆Zを同じビュー空間の奥行きへ戻す。

use super::error::逆Z検収Error;

pub(crate) const 近クリップ: f32 = 0.1;
pub(crate) const 遠クリップ: f32 = 10000.0;

pub(crate) struct 深度画像 {
    深度: Vec<f32>,
}

impl 深度画像 {
    pub(crate) fn try_バイト列から読む(バイト列: &[u8], 期待画素数: usize) -> Result<Self, 逆Z検収Error> {
        let mut 塊一覧 = バイト列.chunks_exact(4);
        let mut 深度 = Vec::with_capacity(塊一覧.len());
        for 塊 in &mut 塊一覧 {
            深度.push(f32::from_le_bytes([塊[0], 塊[1], 塊[2], 塊[3]]));
        }
        if !塊一覧.remainder().is_empty() {
            return Err(逆Z検収Error::深度のバイト長が4の倍数でない(バイト列.len()));
        }
        if 深度.len() != 期待画素数 {
            return Err(逆Z検収Error::深度の画素数が違う { 期待: 期待画素数, 実際: 深度.len() });
        }
        Ok(Self { 深度 })
    }

    pub(super) fn 深度列(&self) -> &[f32] {
        &self.深度
    }
}

pub(crate) fn 標準深度の奥行き(深度: f32) -> f64 {
    let 近 = f64::from(近クリップ);
    let 遠 = f64::from(遠クリップ);
    遠 * 近 / (遠 - f64::from(深度) * (遠 - 近))
}

pub(crate) fn 逆向き深度の奥行き(深度: f32) -> f64 {
    let 近 = f64::from(近クリップ);
    let 遠 = f64::from(遠クリップ);
    遠 * 近 / (近 + f64::from(深度) * (遠 - 近))
}

pub(super) fn 標準投影の深度(距離: f32) -> f32 {
    let 係数 = 遠クリップ / (近クリップ - 遠クリップ);
    let 定数 = 近クリップ * 遠クリップ / (近クリップ - 遠クリップ);
    (係数 * -距離 + 定数) / 距離
}

pub(crate) fn 逆向き投影の深度(距離: f32) -> f32 {
    let 係数 = 近クリップ / (遠クリップ - 近クリップ);
    let 定数 = 遠クリップ * 近クリップ / (遠クリップ - 近クリップ);
    (係数 * -距離 + 定数) / 距離
}
