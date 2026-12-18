//! @coupled @explain 局所可視性の正本と、そのコピーの対応。突き合わせるのは、映し方の2つの番号である。
//!
//! 映し方の番号は、blitz_render が映し方をシェーダーの番号へ変える1つの口(`crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs`)と、
//! 局所可視性のslangのコピーで突き合わせる。ずれると、平行投影の視点の深度を透視投影の式で戻し、遮蔽の陰りが絵の上でだけ食い違う。

use super::定数の組;

const 映し方の番号の正本: &str = "crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs";
const 映し方の番号のコピー: &str = "shaders/local_visibility_projection_kind.slang";

pub(super) const 定数一覧: [定数の組; 2] = [
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 透視投影のシェーダーの番号: u32 = ",
        コピーのパス: 映し方の番号のコピー,
        コピーの前置き: "static const uint localVisibilityPerspectiveProjection = ",
    },
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 平行投影のシェーダーの番号: u32 = ",
        コピーのパス: 映し方の番号のコピー,
        コピーの前置き: "static const uint localVisibilityOrthographicProjection = ",
    },
];
