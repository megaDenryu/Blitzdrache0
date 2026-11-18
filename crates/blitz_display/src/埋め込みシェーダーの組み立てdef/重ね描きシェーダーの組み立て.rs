//! ビルド時に埋め込まれた重ね描きの層のSPIR-Vと、その組み立て。担当するのは「重ね描きのシェーダーを1つ作る」ことである。
//! 重ね描きの層を使うエディターだけが組む。バイト列は `blitz_shader_spirv::重ね描き` が持ち、どちらも feature `重ね描き` の後ろにある。

use blitz_render::シェーダー;
use blitz_shader_spirv::重ね描き;

use super::埋め込みシェーダーの組み立てError;

pub(crate) fn try_埋め込み重ね描きシェーダーを生成する() -> Result<シェーダー, 埋め込みシェーダーの組み立てError> {
    super::埋め込みシェーダーの組み立て::try_布シェーダー組を生成する(&重ね描き::重ね描きの頂点SPIRV, &重ね描き::重ね描きの画素段SPIRV)
}
