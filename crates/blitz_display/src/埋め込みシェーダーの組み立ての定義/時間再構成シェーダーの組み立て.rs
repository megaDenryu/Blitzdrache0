//! ビルド時に埋め込まれた時間再構成の頂点段と画素段(SPIR-V)。
//! 明るさの圧縮と同じくホットリロードは非対応(ビルド時コンパイルのみ)であり、
//! バイト列は`blitz_shader_spirv::時間再構成`が持つ。

use blitz_render::temporal_reconstruction::時間再構成のシェーダー;
use blitz_shader_spirv::時間再構成;

use super::埋め込みシェーダーの組み立てError;

pub(crate) fn try_埋め込み時間再構成シェーダーを生成する() -> Result<時間再構成のシェーダー, 埋め込みシェーダーの組み立てError> {
    Ok(時間再構成のシェーダー {
        再構成: super::埋め込みシェーダーの組み立て::try_シェーダー一式を生成する(&時間再構成::頂点SPIRV, &時間再構成::画素段SPIRV)?,
    })
}
