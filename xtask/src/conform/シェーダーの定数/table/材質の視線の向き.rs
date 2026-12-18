//! @coupled @explain 材質の視線の向きが読む映し方の番号の、CPUの正本とビュー定数のシェーダーのコピーの対応。
//! 番号がずれると、平行投影の画素の視線が透視投影の式で計算されるため、2つの番号を突き合わせる。

use super::定数の組;

const 映し方の番号の正本: &str = "crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs";
const 映し方の番号のコピー: &str = "shaders/view_uniform.slang";

pub(super) const 定数一覧: [定数の組; 2] = [
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 透視投影のシェーダーの番号: u32 = ",
        コピーのパス: 映し方の番号のコピー,
        コピーの前置き: "static const uint viewPerspectiveProjection = ",
    },
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 平行投影のシェーダーの番号: u32 = ",
        コピーのパス: 映し方の番号のコピー,
        コピーの前置き: "static const uint viewOrthographicProjection = ",
    },
];
