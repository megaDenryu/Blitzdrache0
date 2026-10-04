//! ビルド時に埋め込まれたクラスタの選別のコンピュートシェーダー(SPIR-V)。
//! 局所可視性補正と同じくホットリロードは非対応(ビルド時コンパイルのみ)であり、
//! バイト列は`blitz_shader_spirv::クラスタ選別`が持つ。

use blitz_render::コンピュートシェーダー;
use blitz_shader_spirv::クラスタ選別::選別SPIRV;

use crate::error::起動エラー;

pub(crate) fn 埋め込みクラスタ選別シェーダーを生成する() -> Result<コンピュートシェーダー, 起動エラー> {
    Ok(コンピュートシェーダー::生成する(選別SPIRV.to_vec())?)
}
