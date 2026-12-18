//! @explain @contract 自動露出の資源を、フレームの命令を積む工程が読む1フレーム入力へ平坦化する。
//! 呼び出しタイミング: 毎フレームの描画入力組み立て時(生成完了後・破棄前であることは保持側の`レンダラー`が保証する)。

use ash::vk;
use blitz_math::秒;

use super::{自動露出のパイプライン, 自動露出の資源};

/// @explain 集計と導出のパスが要るハンドルと即時定数。露出方式が時刻別固定の世界ではパスを積まないため使われない。
#[derive(Clone)]
pub(crate) struct 自動露出描画入力 {
    pub(crate) ヒストグラムバッファ: vk::Buffer,
    pub(crate) 露出状態バッファ: vk::Buffer,
    pub(crate) 集計パイプライン: vk::Pipeline,
    pub(crate) 集計レイアウト: vk::PipelineLayout,
    pub(crate) 導出パイプライン: vk::Pipeline,
    pub(crate) 導出レイアウト: vk::PipelineLayout,
    pub(crate) セット: vk::DescriptorSet, // 集計と導出が共有する1つのセット。どちらがどの束縛を触るかはレンダーグラフのパス宣言が持つ。
    pub(crate) 導出の即時定数: [f32; 6],  // 順は`shaders/auto_exposure_resolve.slang`の`ResolveSetting`と一致させる。
}

impl 自動露出の資源 {
    /// @explain @purpose 経過秒を単精度の生値へ戻すのは、導出の即時定数へ詰めるここだけである(GPU境界)。`パイプライン`はレンダラーが全視点で共有して持つ集計と導出の2本である。
    pub(crate) fn to描画入力(&self, 経過秒: 秒, パイプライン: &自動露出のパイプライン) -> 自動露出描画入力 {
        自動露出描画入力 {
            ヒストグラムバッファ: self.バッファ.ヒストグラム,
            露出状態バッファ: self.バッファ.露出状態,
            集計パイプライン: パイプライン.集計,
            集計レイアウト: パイプライン.集計レイアウト,
            導出パイプライン: パイプライン.導出,
            導出レイアウト: パイプライン.導出レイアウト,
            セット: self.ディスクリプタ.セットのハンドル(),
            導出の即時定数: [
                self.設定.目標中間灰の対数輝度,
                self.設定.補正段の下限,
                self.設定.補正段の上限,
                self.設定.補正段を下げる速さ,
                self.設定.補正段を上げる速さ,
                経過秒.値(),
            ],
        }
    }

    /// @explain 世界が宣言した露出の決め方。パスを積むかと、明るさの圧縮へ渡す芸術的バイアスの段を決める。
    pub(crate) fn 方式(&self) -> crate::自動露出::露出方式 {
        self.設定.方式
    }
}
