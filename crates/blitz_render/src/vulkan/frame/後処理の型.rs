//! @explain ポスト処理の処理位置の描画入力: 光のにじみピラミッドと明るさの圧縮。どちらもフレーム構成にポスト処理の処理位置があるときだけ資源になる。
//! 影・布・UIと同じく、サブシステムごとに入力の型を分けて持つ。

use ash::vk;

/// @explain @contract 光のにじみピラミッド(判断41)1フレームぶんの入力。ポストプロセス有効時のみ`Some`で渡す。
/// セット一覧の長さは段数-1(縮小set[i]は縮小[i+1]へのパスの読み元、拡大set[i]は拡大[i]へのパスの読み元)。
pub(crate) struct 光のにじみ描画入力 {
    pub(crate) 前処理パイプライン: vk::Pipeline,
    pub(crate) 前処理レイアウト: vk::PipelineLayout,
    pub(crate) 縮小パイプライン: vk::Pipeline,
    pub(crate) 縮小レイアウト: vk::PipelineLayout,
    pub(crate) 拡大パイプライン: vk::Pipeline,
    pub(crate) 拡大レイアウト: vk::PipelineLayout,
    pub(crate) 前処理セット: vk::DescriptorSet,
    pub(crate) 縮小セット一覧: Vec<vk::DescriptorSet>,
    pub(crate) 拡大セット一覧: Vec<vk::DescriptorSet>,
}

/// @explain 明るさの圧縮パス(判断38・39)1フレームぶんの入力。ポストプロセス有効時のみ`Some`で渡す。
/// 時刻別固定の選択肢では`露出`がそのまま最終倍率になり、`自動か`が1のときだけ画素段がGPU上の露出状態を読む。
pub(crate) struct 明るさの圧縮描画入力 {
    pub(crate) パイプライン: vk::Pipeline,
    pub(crate) レイアウト: vk::PipelineLayout,
    pub(crate) ディスクリプタセット: vk::DescriptorSet,
    pub(crate) 露出: f32,                   // 明るさの圧縮前にHDR輝度へ掛ける露出倍率(プッシュ定数で渡す)
    pub(crate) 芸術的バイアスの補正段: f32, // ヒストグラム自動の選択肢だけが使う、基準倍率へ足す芸術的バイアスの段
    pub(crate) 自動か: u32,                 // ヒストグラム自動の選択肢かどうか
}
