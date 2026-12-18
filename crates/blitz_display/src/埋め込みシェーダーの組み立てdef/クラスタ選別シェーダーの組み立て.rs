//! @explain @contract ビルド時に埋め込まれたクラスタの選別のコンピュートシェーダー(SPIR-V)。
//! 局所可視性補正と同じくホットリロードは非対応(ビルド時コンパイルのみ)であり、
//! バイト列は`blitz_shader_spirv::クラスタ選別`が持つ。

use blitz_render::コンピュートシェーダー;
use blitz_shader_spirv::クラスタ選別;

use super::埋め込みシェーダーの組み立てError;

pub(crate) fn try_埋め込みクラスタ選別シェーダーを生成する() -> Result<コンピュートシェーダー, 埋め込みシェーダーの組み立てError> {
    super::埋め込みシェーダーの組み立て::try_コンピュートシェーダーを生成する(&クラスタ選別::選別SPIRV)
}
