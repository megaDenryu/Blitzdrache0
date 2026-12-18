//! @explain @contract @coupled 方向光レコードをバイト列へ組み立てる工程。受け取るのはレコード内容、返すのは
//! shaders/lighting_query.slangのDirectionalLightRecordと同じ順のバイト列である。
//!
//! 注意: 列はシェーダー側の宣言順と完全に一致させること。ここを崩すと値化けとして現れる。

use super::方向光レコード内容def::方向光レコード内容;
use crate::vulkan::uniform::バイト列の書き込み::{uvec4を書き込む, vec4を書き込む, ベクトル3をvec4化};
use crate::フレーム照明入力::直接光の可視性;

/// @explain バイト長: float4が2個(32) + uint4が1個(16) = 48。
pub(crate) const バイト長: usize = 48;

/// @coupled 可視性の種別の生値。shaders/lighting_query.slangのdirectionalVisibilityNoneと同じ値である。
const 影なしの種別: u32 = 0;
/// @coupled 可視性の種別の生値。shaders/lighting_query.slangのdirectionalVisibilityCascadedShadowと同じ値である。
const 多段影の種別: u32 = 1;

pub(crate) fn to方向光レコード内容のバイト列(内容: &方向光レコード内容) -> [u8; バイト長] {
    let mut バイト列 = [0u8; バイト長];
    let mut 位置 = 0usize;
    vec4を書き込む(&mut バイト列, &mut 位置, ベクトル3をvec4化(内容.光へ向かう方向, 内容.強度));
    vec4を書き込む(&mut バイト列, &mut 位置, ベクトル3をvec4化(内容.色, 0.0));
    uvec4を書き込む(&mut バイト列, &mut 位置, to可視性のuvec4(内容.可視性));
    バイト列
}

/// @rejected @explain @contract 「影なし」は添字の番兵でなく種別そのもので表す。影なしの選択肢では資源添字を書かない。
fn to可視性のuvec4(可視性: 直接光の可視性) -> [u32; 4] {
    match 可視性 {
        直接光の可視性::影なし => [影なしの種別, 0, 0, 0],
        直接光の可視性::多段影 { 資源添字 } => [多段影の種別, 資源添字.値(), 0, 0],
    }
}
