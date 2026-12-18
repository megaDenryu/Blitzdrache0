//! @explain @coupled シーンの画素段が本番の色の代わりに出す診断出力の種別。
//! 担当するのは、どの診断を出すかの選択と、定数の正本を持つことである。描画も判定も行わない。

/// @explain @coupled 多段影定数へ載せる診断の種別の番号。
/// 注意: `shaders/pixel_diagnostic.slang`の`pixelDiagnosticCascadeBands`と`pixelDiagnosticShadowVisibility`が写しであり、
/// `cargo xtask conform`が値の一致を見る。
const 距離区分の可視化の番号: f32 = 1.0;
const 影可視度の診断の番号: f32 = 2.0;

/// @explain @purpose シーンの画素段が出す診断の種別。本番の絵を出す実行は`診断なし`である。
///
/// `距離区分の可視化`はどの距離区分を参照したかと影の中かを色で出し、継ぎ目の検収が読む。
/// `影可視度の診断`は多段影の評価直後の影可視度を赤に載せ、遠景の検収が読む。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum 画素診断 {
    #[default]
    診断なし,
    距離区分の可視化,
    影可視度の診断,
}

impl 画素診断 {
    pub(crate) fn 番号(self) -> f32 {
        match self {
            Self::診断なし => 0.0,
            Self::距離区分の可視化 => 距離区分の可視化の番号,
            Self::影可視度の診断 => 影可視度の診断の番号,
        }
    }
}
