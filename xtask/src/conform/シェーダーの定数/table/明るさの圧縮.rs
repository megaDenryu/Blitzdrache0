//! 明るさの圧縮の正本と、その写しの対応。突き合わせるのは、覆いの割合が1に満たない画素を背景の色と混ぜるかの2つの番号と、光のにじみの強さと、トーンカーブの5つの係数である。
//! 番号がずれると、空を描く視点の画素を背景の色と混ぜるか、背景の色で塗る視点の背景を混ぜずに出す食い違いが絵にだけ出る。
//! 光のにじみの強さとトーンカーブの係数がずれると、画素の混ぜ方の正本の試験が確かめた式と画素段の式が食い違う。
//! 画素段の式そのもの(割り戻しの順・覆いの割合0の分岐・トーンカーブの2つの形)は定数でないため、この表は照合しない。

use super::定数の組;

const 正本: &str = "crates/blitz_render/src/vulkan/tonemap/明るさの圧縮の即時定数def.rs";
const 混ぜ方の正本: &str = "crates/blitz_engine/src/明るさの圧縮/画素の圧縮.rs";
const 写し: &str = "shaders/tonemap.slang";

pub(super) const 定数一覧: [定数の組; 8] = [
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
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分子の二次の係数: f32 = ",
        写しパス: 写し,
        写しの前置き: "static const float acesNumeratorQuadratic = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分子の一次の係数: f32 = ",
        写しパス: 写し,
        写しの前置き: "static const float acesNumeratorLinear = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分母の二次の係数: f32 = ",
        写しパス: 写し,
        写しの前置き: "static const float acesDenominatorQuadratic = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分母の一次の係数: f32 = ",
        写しパス: 写し,
        写しの前置き: "static const float acesDenominatorLinear = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分母の定数項: f32 = ",
        写しパス: 写し,
        写しの前置き: "static const float acesDenominatorConstant = ",
    },
];
