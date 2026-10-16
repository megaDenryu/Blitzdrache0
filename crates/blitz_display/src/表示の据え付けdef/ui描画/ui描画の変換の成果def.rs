use super::super::{UIの描画成果, 再描画の要求, 画面の応答};
use super::uiテクスチャの更新def::UIテクスチャの更新;
use super::{UIを描いた範囲, 点あたり画素数, 論理座標の矩形};
use blitz_render::ウィンドウ寸法;

/// GPUへ反映する前のUI描画データ、画像の更新、OSへの出力、図形の分割に使った点あたり画素数、形が画素を描いた論理座標の矩形、再描画の要求、最後の画面の応答。
// OSへの出力はUIの入力と変換がウィンドウへ反映して取り出し、UIテクスチャの更新は表示の据え付けがレンダラーへ反映して取り出す。
pub struct UI描画の変換の成果<操作> {
    pub(super) osへの出力: egui::PlatformOutput,
    pub(super) テクスチャの更新一覧: Vec<UIテクスチャの更新>,
    pub(super) ui描画データ: blitz_render::UI描画データ,
    pub(super) 点あたり画素数: 点あたり画素数,
    pub(super) uiを描いた矩形: Vec<論理座標の矩形>, // テッセレーションの前の形ごとの範囲
    pub(super) 再描画の要求: 再描画の要求,
    pub(super) 画面の応答: 画面の応答<操作>,
}

impl<操作> UI描画の変換の成果<操作> {
    // OSへの出力をウィンドウへ反映するために取り出し、成果には空の出力を残す。
    pub(super) fn osへの出力を引き取る(&mut self) -> egui::PlatformOutput {
        std::mem::take(&mut self.osへの出力)
    }

    // UIテクスチャの更新をレンダラーへ反映するために取り出し、成果には空の列を残す。
    pub(in super::super) fn テクスチャの更新一覧を引き取る(&mut self) -> Vec<UIテクスチャの更新> {
        std::mem::take(&mut self.テクスチャの更新一覧)
    }

    // 形が描いた論理座標の矩形を、メインのウインドウの物理寸法で物理画素へ写したUIを描いた範囲。
    pub(super) fn uiを描いた範囲(&self, メインの寸法: ウィンドウ寸法) -> UIを描いた範囲 {
        UIを描いた範囲::from論理座標の矩形(&self.uiを描いた矩形, self.点あたり画素数, メインの寸法)
    }

    // 反映の後に残った描画データ・点あたり画素数・再描画の要求・画面の応答を、呼び出し側へ返す組にする。
    pub(in super::super) fn into_uiの描画成果(self) -> UIの描画成果<操作> {
        UIの描画成果::new(self.ui描画データ, self.点あたり画素数, self.再描画の要求, self.画面の応答)
    }

    /// eguiの差分の順序のまま登録を先、削除を後に並べた更新を観測する。
    pub fn テクスチャの更新を見る(&self) -> &[UIテクスチャの更新] {
        &self.テクスチャの更新一覧
    }

    /// 変換の成果を消費して最後の画面の応答を渡す。
    pub fn into画面の応答(self) -> 画面の応答<操作> {
        self.画面の応答
    }
}
