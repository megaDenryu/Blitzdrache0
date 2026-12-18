//! @explain 粒子のシェーダーの種類の指定から、粒子トイの埋め込みSPIR-Vで`粒子シェーダー`の1組を作る。選ばない指定では1組も作らない。

use blitz_render::粒子シェーダー;
use blitz_shader_spirv::粒子;

use super::super::{埋め込みシェーダーの組み立てError, 粒子のシェーダーKind};

// @explain 指定の種類の1組。種類を指定しないときは1組も作らない。
pub(super) fn try_粒子のシェーダーを種類に応じて組む(種類: Option<粒子のシェーダーKind>) -> Result<Option<粒子シェーダー>, 埋め込みシェーダーの組み立てError> {
    let シェーダー = match 種類 {
        None => None,
        Some(粒子のシェーダーKind::粒子トイ) => Some(super::super::埋め込みシェーダーの組み立て::try_粒子シェーダーを生成する(
            &粒子::粒子コンピュートSPIRV,
            &粒子::粒子頂点SPIRV,
            &粒子::粒子画素段SPIRV,
        )?),
    };
    Ok(シェーダー)
}
