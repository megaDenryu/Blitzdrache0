//! ビルド時に埋め込まれた局所可視性補正のコンピュートシェーダー(SPIR-V)。
//! 自動露出と同じくホットリロードは非対応(ビルド時コンパイルのみ)であり、
//! バイト列は`blitz_shader_spirv::局所可視性`が持つ。

use blitz_render::local_visibility::局所可視性のシェーダー一式;
use blitz_render::コンピュートシェーダー;
use blitz_shader_spirv::局所可視性::{両側ぼかしSPIRV, 遮蔽の標本化SPIRV};

use crate::error::起動エラー;

pub(crate) fn 埋め込み局所可視性シェーダーを生成する() -> Result<局所可視性のシェーダー一式, 起動エラー> {
    Ok(局所可視性のシェーダー一式 {
        遮蔽の標本化: コンピュートシェーダー::生成する(遮蔽の標本化SPIRV.to_vec())?,
        両側ぼかし: コンピュートシェーダー::生成する(両側ぼかしSPIRV.to_vec())?,
    })
}
