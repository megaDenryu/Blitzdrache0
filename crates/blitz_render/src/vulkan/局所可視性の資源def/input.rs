//! @explain @contract 局所可視性の資源を、フレームの命令を積む工程が読む1フレーム入力へ平坦化する。
//! 呼び出しタイミング: 毎フレームの描画入力組み立て時(生成完了後・破棄前であることは保持側の`レンダラー`が保証する)。

use ash::vk;

use super::setting::即時定数を組み立てる;
use super::{局所可視性の映し方ごとのパイプライン, 局所可視性の資源};
use crate::局所可視性補正::位置を戻す射影の量;

/// @explain @coupled 遮蔽の標本化とぼかしのパスが要るハンドルと即時定数。拡散間接方式が環境のみの世界ではパスを積まないため使われない。
///
/// `layout`・`セット`・`即時定数`は遮蔽の標本化と両側ぼかしの2本のパイプラインが共有する。`セット`のどちらが
/// どの束縛を触るかはレンダーグラフのパス宣言が持ち、`即時定数`のバイト列の並びは
/// `shaders/local_visibility_setting.slang`の`LocalVisibilitySetting`と一致させる。
#[derive(Clone)]
pub(crate) struct 局所可視性描画入力 {
    pub(crate) 生の画像: vk::Image,
    pub(crate) 生の画像ビュー: vk::ImageView,
    pub(crate) ぼかし後の画像: vk::Image,
    pub(crate) ぼかし後の画像ビュー: vk::ImageView,
    pub(crate) 遮蔽の標本化パイプライン: vk::Pipeline,
    pub(crate) 両側ぼかしパイプライン: vk::Pipeline,
    pub(crate) レイアウト: vk::PipelineLayout,
    pub(crate) セット: vk::DescriptorSet,
    pub(crate) 即時定数: Vec<u8>,
}

impl 局所可視性の資源 {
    /// @explain 射影の量の型が映し方を決める。透視投影の量を渡す呼び出しと平行投影の量を渡す呼び出しは、即時定数の射影の欄と、`パイプライン`から選ぶ映し方の変種だけが違う。
    pub(crate) fn to描画入力<射: 位置を戻す射影の量>(&self, 射影: 射, 寸法: vk::Extent2D, パイプライン: &局所可視性の映し方ごとのパイプライン) -> 局所可視性描画入力 {
        let 変種 = パイプライン.映し方のパイプライン(射::映し方);
        局所可視性描画入力 {
            生の画像: self.画像組.生.画像,
            生の画像ビュー: self.画像組.生.画像ビュー,
            ぼかし後の画像: self.画像組.ぼかし後.画像,
            ぼかし後の画像ビュー: self.画像組.ぼかし後.画像ビュー,
            遮蔽の標本化パイプライン: 変種.遮蔽の標本化,
            両側ぼかしパイプライン: 変種.両側ぼかし,
            レイアウト: 変種.レイアウト,
            セット: self.ディスクリプタ.セットのハンドル(),
            即時定数: 即時定数を組み立てる(射影, 寸法, self.描画設定.補正の設定),
        }
    }

    /// @explain 消費側のセット(set3)が結ぶ、ぼかし後の画像のビュー。
    pub(crate) fn ぼかし後のビュー(&self) -> vk::ImageView {
        self.画像組.ぼかし後.画像ビュー
    }
}
