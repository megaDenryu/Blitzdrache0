//! @coupled @explain 明るさの圧縮の正本と、そのコピーの対応。突き合わせるのは、光のにじみの強さと、トーンカーブの5つの係数である。
//! 覆いの割合が1に満たない画素を背景の色と混ぜるかは特殊化定数で選ぶため、この表は照合しない。特殊化定数の番号の一致は`crates/blitz_render/src/テストツール/契約/明るさの圧縮の特殊化定数の宣言との一致.rs`が確かめる。
//! 光のにじみの強さとトーンカーブの係数がずれると、画素の混ぜ方の正本のテストが確かめた式と画素段の式が食い違う。
//! 画素段の式そのもの(割り戻しの順・覆いの割合0の分岐・トーンカーブの2つの形)は定数でないため、この表は照合しない。

use super::定数の組;

const 混ぜ方の正本: &str = "crates/blitz_engine/src/明るさの圧縮/画素の圧縮.rs";
const コピー: &str = "shaders/tonemap.slang";

pub(super) const 定数一覧: [定数の組; 6] = [
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const 光のにじみの強さ: f32 = ",
        コピーのパス: コピー,
        コピーの前置き: "static const float bloomStrength = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分子の二次の係数: f32 = ",
        コピーのパス: コピー,
        コピーの前置き: "static const float acesNumeratorQuadratic = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分子の一次の係数: f32 = ",
        コピーのパス: コピー,
        コピーの前置き: "static const float acesNumeratorLinear = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分母の二次の係数: f32 = ",
        コピーのパス: コピー,
        コピーの前置き: "static const float acesDenominatorQuadratic = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分母の一次の係数: f32 = ",
        コピーのパス: コピー,
        コピーの前置き: "static const float acesDenominatorLinear = ",
    },
    定数の組 {
        正本パス: 混ぜ方の正本,
        正本の前置き: "const トーンカーブの分母の定数項: f32 = ",
        コピーのパス: コピー,
        コピーの前置き: "static const float acesDenominatorConstant = ",
    },
];
