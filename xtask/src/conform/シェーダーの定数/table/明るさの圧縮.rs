//! 明るさの圧縮の正本と、その写しの対応。突き合わせるのは、覆いの割合が1に満たない画素を背景の色と混ぜるかの2つの番号と、光のにじみの強さである。
//! 番号がずれると、空を描く視点の画素を背景の色と混ぜるか、背景の色で塗る視点の背景を混ぜずに出す食い違いが絵にだけ出る。
//! 光のにじみの強さがずれると、画素の混ぜ方の正本の試験が確かめた式と画素段の式が食い違う。

use super::定数の組;

const 正本: &str = "crates/blitz_render/src/vulkan/tonemap/明るさの圧縮の即時定数def.rs";
const 混ぜ方の正本: &str = "crates/blitz_engine/src/明るさの圧縮/画素の圧縮.rs";
const 写し: &str = "shaders/tonemap.slang";

pub(super) const 定数一覧: [定数の組; 3] = [
    定数の組 {
        正本パス: 正本,
        正本の前置き: "const 混ぜないの番号: u32 = ",
        写しパス: 写し,
        写しの前置き: "static const uint backgroundBlendNone = ",
    },
    定数の組 {
        正本パス: 正本,
        正本の前置き: "const 背景の色と混ぜるの番号: u32 = ",
        写しパス: 写し,
        写しの前置き: "static const uint backgroundBlendWithColor = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const 光のにじみの強さ: f32 = ",
        写しパス: 写し,
        写しの前置き: "static const float bloomStrength = ",
    },
];
