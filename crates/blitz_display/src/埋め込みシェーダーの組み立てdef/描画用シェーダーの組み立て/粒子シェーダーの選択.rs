//! 粒子トイ・表面流・SPHの埋め込みSPIR-Vと、粒子のシェーダーの種類から1組を選ぶ工程。
//! この3つをここへまとめるのは、どれも同じ`粒子シェーダー`の形を持ち、粒子のシェーダーの種類が3つのうちの1つを選ぶ
//! という1つの規約でだけ結ばれているためである。選ばない指定では1組も作らない。

use blitz_render::粒子シェーダー;
use blitz_shader_spirv::粒子;

use super::super::{埋め込みシェーダーの組み立てError, 粒子のシェーダーKind};

// 指定の種類の1組。種類を指定しないときは1組も作らない。
pub(super) fn try_粒子のシェーダーを種類に応じて組む(種類: Option<粒子のシェーダーKind>) -> Result<Option<粒子シェーダー>, 埋め込みシェーダーの組み立てError> {
    let 一式 = match 種類 {
        None => None,
        Some(粒子のシェーダーKind::粒子トイ) => Some(super::super::埋め込みシェーダーの組み立て::try_粒子シェーダー一式を生成する(
            &粒子::粒子コンピュートSPIRV,
            &粒子::粒子頂点SPIRV,
            &粒子::粒子画素段SPIRV,
        )?),
        Some(粒子のシェーダーKind::表面流) => Some(super::super::埋め込みシェーダーの組み立て::try_粒子シェーダー一式を生成する(
            &粒子::表面流コンピュートSPIRV,
            &粒子::表面流頂点SPIRV,
            &粒子::表面流画素段SPIRV,
        )?),
        Some(粒子のシェーダーKind::粒子法流体) => Some(super::super::埋め込みシェーダーの組み立て::try_粒子シェーダー一式を生成する(
            &粒子::SPHコンピュートSPIRV,
            &粒子::SPH頂点SPIRV,
            &粒子::SPH画素段SPIRV,
        )?),
    };
    Ok(一式)
}
