//! @explain 粒子系GPUパスの初期状態を、起動時に選ばれたテスト対象から構築する。

use blitz_render::粒子素材;

use crate::cli::粒子表示モード;
use crate::error::起動Error;
use blitz_display::アプリのウインドウdef::{粒子のシェーダーKind, 粒子の描画の指定};

const 粒子トイ要素数: u32 = 4096;
const 要素バイト数: usize = 32;

// @contract @explain 起動指定の粒子表示モードを、アプリのウインドウへ渡す粒子の描画の指定へ変換する。シェーダーの種類と素材を同じ選択肢から1度に決め、2つが食い違う組を作らない。
impl 粒子表示モード {
    pub(super) fn try_to粒子の描画の指定(self) -> Result<粒子の描画の指定, 起動Error> {
        let 使う = |シェーダーの種類, 素材| 粒子の描画の指定::使う { シェーダーの種類, 素材 };
        Ok(match self {
            粒子表示モード::なし => 粒子の描画の指定::使わない,
            粒子表示モード::粒子トイ => 使う(粒子のシェーダーKind::粒子トイ, try_粒子トイ素材を作る()?),
        })
    }
}

fn try_粒子トイ素材を作る() -> Result<粒子素材, 起動Error> {
    let 件数 = usize::try_from(粒子トイ要素数).unwrap_or_else(|_| panic!("u32がusizeへ変換できないプラットフォームは対象外"));
    let mut バイト列 = Vec::with_capacity(件数 * 要素バイト数);
    let mut 乱数状態 = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..件数 {
        let (x, y, z) = 次の球面座標を作る(&mut 乱数状態);
        for 成分 in [x, y, z, 0.0, 0.0, 0.0, 0.0, 0.0] {
            バイト列.extend_from_slice(&成分.to_le_bytes());
        }
    }
    Ok(粒子素材::try_new(バイト列, 粒子トイ要素数)?)
}

fn 次の球面座標を作る(乱数状態: &mut u64) -> (f32, f32, f32) {
    let 経度 = 次の一様乱数を作る(乱数状態) * std::f32::consts::TAU;
    let 余弦緯度 = 次の一様乱数を作る(乱数状態) * 2.0 - 1.0;
    let 正弦緯度 = (1.0 - 余弦緯度 * 余弦緯度).max(0.0).sqrt();
    (2.0 * 正弦緯度 * 経度.cos(), 2.0 * 余弦緯度, 2.0 * 正弦緯度 * 経度.sin())
}

fn 次の一様乱数を作る(乱数状態: &mut u64) -> f32 {
    *乱数状態 = 乱数状態.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *乱数状態;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    let ビット = u32::try_from(z & 0xFFFF_FFFF).unwrap_or_else(|_| panic!("マスク済みの値がu32に収まらない"));
    f32::from_bits((127u32 << 23) | (ビット >> 9)) - 1.0
}
