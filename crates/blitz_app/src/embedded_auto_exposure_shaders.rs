//! ビルド時に埋め込まれた自動露出のコンピュートシェーダー(SPIR-V)。
//! 明るさの圧縮と同じくホットリロードは非対応(ビルド時コンパイルのみ)であり、
//! バイト列は`blitz_shader_spirv::自動露出`が持つ。

use blitz_render::auto_exposure::自動露出のシェーダー一式;
use blitz_render::コンピュートシェーダー;
use blitz_shader_spirv::自動露出::{導出と適応SPIRV, 集計SPIRV};

use crate::error::起動エラー;

pub(crate) fn 埋め込み自動露出シェーダーを生成する() -> Result<自動露出のシェーダー一式, 起動エラー> {
    Ok(自動露出のシェーダー一式 {
        集計シェーダー: コンピュートシェーダー::生成する(集計SPIRV.to_vec())?,
        導出と適応: コンピュートシェーダー::生成する(導出と適応SPIRV.to_vec())?,
    })
}
