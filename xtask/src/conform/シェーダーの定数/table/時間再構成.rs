//! @rejected @coupled @explain 時間再構成の正本と、そのコピーの対応。突き合わせるのは、相対輝度の3つの重みと、映し方の2つの番号と、履歴の奥行きの半精度の相対丸め誤差である。
//!
//! 重みの3つを2組で見るのは、コピーが2箇所にあるからである。1つはslangのコピーであり、GPUの混合はCPU正本と同じ重みで
//! 明るい側の寄与を下げなければならない。値がずれると残像の抑え方が正本と食い違うが、絵はそれらしく出てしまう。
//! もう1つは自動露出のCPU正本であり、こちらはコピーでなく2つ目の正本である。同じ線形の色に対して2つの輝度の定義が
//! 並ぶと、露出が明るいと判定した画素を混合が暗いと重み付ける食い違いが起こる。
//!
//! 列の長さ・ハルトン列の基数・今のフレームの寄与率・出現領域の相対許容はここに現れない。画素内ずらしはCPUだけで
//! 回してビュー射影へ畳み込むため列のコピーが要らず、混合の2つの数は即時定数としてGPUへ運ぶため値のコピーが要らない。
//! コピーの無い定数を台帳へ載せると、突き合わせのためだけの2つ目の宣言を作ることになる。
//!
//! 映し方の番号は、blitz_render が映し方をシェーダーの番号へ変える1つの口(`crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs`)とslangのコピーで突き合わせる。ずれると、平行投影の視点の深度を透視投影の式で戻す食い違いが絵にだけ出る。
//! 履歴の奥行きの半精度の相対丸め誤差は、`blitz_engine`の正本と、`blitz_engine`に依らない描画側が平行投影の許容を作り直すコピーで突き合わせる。

use super::定数の組;

const 正本: &str = "crates/blitz_engine/src/時間再構成/constants.rs";
const シェーダーのコピー: &str = "shaders/temporal_reconstruction_blend.slang";
const 自動露出の正本: &str = "crates/blitz_engine/src/自動露出/luminance.rs";
const 映し方の番号の正本: &str = "crates/blitz_render/src/vulkan/シェーダーへ渡す映し方の番号def.rs";
const 即時定数のコピー: &str = "shaders/temporal_reconstruction_setting.slang";

pub(super) const 定数一覧: [定数の組; 9] = [
    定数の組 {
        正本パス: 正本,
        正本の前置き: "pub(super) const 赤の重み: f32 = ",
        コピーのパス: シェーダーのコピー,
        コピーの前置き: "static const float temporalRedWeight = ",
    },
    定数の組 {
        正本パス: 正本,
        正本の前置き: "pub(super) const 緑の重み: f32 = ",
        コピーのパス: シェーダーのコピー,
        コピーの前置き: "static const float temporalGreenWeight = ",
    },
    定数の組 {
        正本パス: 正本,
        正本の前置き: "pub(super) const 青の重み: f32 = ",
        コピーのパス: シェーダーのコピー,
        コピーの前置き: "static const float temporalBlueWeight = ",
    },
    定数の組 {
        正本パス: 正本,
        正本の前置き: "pub(super) const 赤の重み: f32 = ",
        コピーのパス: 自動露出の正本,
        コピーの前置き: "pub(super) const 赤の重み: f32 = ",
    },
    定数の組 {
        正本パス: 正本,
        正本の前置き: "pub(super) const 緑の重み: f32 = ",
        コピーのパス: 自動露出の正本,
        コピーの前置き: "pub(super) const 緑の重み: f32 = ",
    },
    定数の組 {
        正本パス: 正本,
        正本の前置き: "pub(super) const 青の重み: f32 = ",
        コピーのパス: 自動露出の正本,
        コピーの前置き: "pub(super) const 青の重み: f32 = ",
    },
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 透視投影のシェーダーの番号: u32 = ",
        コピーのパス: 即時定数のコピー,
        コピーの前置き: "static const uint temporalPerspectiveProjection = ",
    },
    定数の組 {
        正本パス: 映し方の番号の正本,
        正本の前置き: "const 平行投影のシェーダーの番号: u32 = ",
        コピーのパス: 即時定数のコピー,
        コピーの前置き: "static const uint temporalOrthographicProjection = ",
    },
    定数の組 {
        正本パス: 正本,
        正本の前置き: "pub(super) const 履歴の奥行きの半精度の相対丸め誤差: f32 = ",
        コピーのパス: "crates/blitz_render/src/時間再構成/時間再構成が読む射影の量def.rs",
        コピーの前置き: "const 履歴の奥行きの半精度の相対丸め誤差: f32 = ",
    },
];
