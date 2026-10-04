//! ビルド時に埋め込まれた時間再構成の頂点段と画素段(SPIR-V)。
//! 明るさの圧縮と同じくホットリロードは非対応(ビルド時コンパイルのみ)であり、
//! バイト列は`blitz_shader_spirv::時間再構成`が持つ。

use blitz_render::temporal_reconstruction::時間再構成のシェーダー一式;
use blitz_render::シェーダー一式;
use blitz_shader_spirv::時間再構成::{画素段SPIRV, 頂点SPIRV};

use crate::error::起動エラー;

pub(crate) fn 埋め込み時間再構成シェーダーを生成する() -> Result<時間再構成のシェーダー一式, 起動エラー> {
    Ok(時間再構成のシェーダー一式 {
        再構成: シェーダー一式::生成する(頂点SPIRV.to_vec(), 画素段SPIRV.to_vec())?,
    })
}
