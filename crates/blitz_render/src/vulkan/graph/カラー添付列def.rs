//! @explain @contract @rejected @purpose @coupled グラフィックスパスが書く色系アタッチメントの並び。担うのは、並びの取りうる形を型で数え上げることと、
//! その列をdynamic renderingのアタッチメント記述へ展開することである。
//!
//! 添字つきの一般の列にせず選択肢で数え上げるのは、第2添字が何を意味するかが選択肢ごとに1つに定まるためである。
//! シーン描画と空の第2添付は常に動きベクトルであり、時間再構成の第2添付は常に履歴の書き込み側、覆いの割合つきの履歴を書く時間再構成の第3添付は常に履歴の覆いの割合の書き込み側である。
//! 一般の列にすると、書く側のシェーダーの出力番号と列の添字が対応することを型の外で守る約束になる。
//!
//! 注意: 動きベクトルのクリア値は零である。零は「前のフレームでも同じ位置に見えていた」を表す規約上の値であり
//! (`blitz_engine::temporal_reconstruction::動きベクトル::動いていない`)、ジオメトリも空も書かなかった画素へ
//! この値が残ることは意味の上で正しい。

use arrayvec::ArrayVec;
use ash::vk;

use super::handle::画像ハンドル;
use super::registry::画像レジストリ;

/// @explain @contract @coupled @external グラフィックスパスが書く色系アタッチメントの列を選択肢ごとに数え上げる。
///
/// 注意: `色と履歴`と`色と覆いの割合つきの履歴`の履歴と履歴の覆いの割合のレイアウトはGENERALである。`画像用途::履歴のカラー出力`が導くレイアウトと
/// 一致させる。食い違うと検証層がdynamic renderingの添付のレイアウト不一致を報告する。
#[derive(Clone, Copy)]
pub(crate) enum カラー添付列 {
    無し,                 // 深度だけを書くパス(シャドウ・深度プリパス)。
    色だけ(画像ハンドル), // 色を1枚だけ書くパス。
    色と動きベクトル {
        色: 画像ハンドル,
        動きベクトル: 画像ハンドル,
    }, // 色と動きベクトルを書くパス(シーン描画と空)。
    色と履歴 {
        色: 画像ハンドル,
        履歴: 画像ハンドル,
    }, // 再構成後の色と、その色に今の奥行きを添えた履歴を書くパス(色と奥行きだけの履歴の組の時間再構成)。
    色と覆いの割合つきの履歴 {
        色: 画像ハンドル,
        履歴: 画像ハンドル,
        履歴の覆いの割合: 画像ハンドル,
    }, // 再構成後の色と、その色に今の奥行きを添えた履歴と、再構成後の覆いの割合の履歴を書くパス(覆いの割合つきの履歴の組の時間再構成)。
}

impl カラー添付列 {
    /// @explain render_areaの基準に使う先頭のハンドル。1枚も無いパスでは深度が基準になる。
    pub(super) fn 先頭(self) -> Option<画像ハンドル> {
        match self {
            Self::無し => None,
            Self::色だけ(色) | Self::色と動きベクトル { 色, .. } | Self::色と履歴 { 色, .. } | Self::色と覆いの割合つきの履歴 { 色, .. } => Some(色),
        }
    }

    pub(super) fn 一枚も無いか(self) -> bool {
        matches!(self, Self::無し)
    }

    /// @explain @contract @coupled dynamic renderingへ渡すアタッチメント記述の並び。ロード操作は全部の添付で揃える。
    /// 色を消去するフレームは第2添付と第3添付も消去し、色を読み込むフレームはそれらも読み込む。
    /// 揃えないと、色を消去した画素に前のフレームの動きベクトルが残る。
    ///
    /// 注意: 添付のレイアウトは選択肢ごとに違う。動きベクトルは毎フレーム消去して書く画像であるためカラー添付の
    /// 最適レイアウトを取り、履歴はフレームをまたいで中身を保つためGENERALに固定してある
    /// (`画像用途::履歴のカラー出力`が導くレイアウトと同じ値でなければならない)。
    pub(super) fn 記述を並べる(self, レジストリ: &画像レジストリ, ロード操作: vk::AttachmentLoadOp, 色のクリア値: vk::ClearValue) -> ArrayVec<vk::RenderingAttachmentInfo<'static>, 3> {
        let 添付の最適 = vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL;
        let 動いていない値 = vk::ClearValue {
            color: vk::ClearColorValue { float32: [0.0; 4] },
        };
        let 色の記述 = |色| 記述を作る(レジストリ, 色, ロード操作, 色のクリア値, 添付の最適);
        match self {
            Self::無し => ArrayVec::new(),
            Self::色だけ(色) => [色の記述(色)].into_iter().collect(),
            Self::色と動きベクトル { 色, 動きベクトル } => [色の記述(色), 記述を作る(レジストリ, 動きベクトル, ロード操作, 動いていない値, 添付の最適)].into_iter().collect(),
            Self::色と履歴 { 色, 履歴 } => [色の記述(色), 記述を作る(レジストリ, 履歴, ロード操作, 色のクリア値, vk::ImageLayout::GENERAL)].into_iter().collect(),
            Self::色と覆いの割合つきの履歴 { 色, 履歴, 履歴の覆いの割合 } => [
                色の記述(色),
                記述を作る(レジストリ, 履歴, ロード操作, 色のクリア値, vk::ImageLayout::GENERAL),
                記述を作る(レジストリ, 履歴の覆いの割合, ロード操作, 色のクリア値, vk::ImageLayout::GENERAL),
            ]
            .into_iter()
            .collect(),
        }
    }
}

fn 記述を作る(レジストリ: &画像レジストリ, ハンドル: 画像ハンドル, ロード操作: vk::AttachmentLoadOp, クリア値: vk::ClearValue, レイアウト: vk::ImageLayout) -> vk::RenderingAttachmentInfo<'static> {
    vk::RenderingAttachmentInfo::default()
        .image_view(レジストリ.ビュー(ハンドル))
        .image_layout(レイアウト)
        .load_op(ロード操作)
        .store_op(vk::AttachmentStoreOp::STORE)
        .clear_value(クリア値)
}
