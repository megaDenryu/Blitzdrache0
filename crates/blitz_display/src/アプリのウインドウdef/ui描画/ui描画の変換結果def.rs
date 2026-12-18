//! @purpose @explain GPU と OS へ渡す UI の変換成果。メインとメインでないビューポートの命令を分けて保持し、OS のウインドウを扱う `UI描画の入力と変換` へ渡す。

use super::super::{UIの描画出力, 再描画の要求, 画面の応答};
use super::uiを描いた範囲def::図形が描く論理座標の範囲;
use super::uiテクスチャの更新def::UIテクスチャの更新;
use super::{UIを描いた範囲, 論理画素あたりの物理画素数};
use blitz_render::ウインドウ寸法;

/// @explain GPUへ反映する前のUI描画データ、画像の更新、OSへの出力、図形の分割に使った論理画素あたりの物理画素数、形が画素を描いた論理座標の範囲(計算しない変換器では無い)、再描画の要求、最後の画面の応答。
// @explain OSへの出力はUI描画の入力と変換がウインドウへ反映するために取り出し、UIテクスチャの更新はアプリのウインドウがレンダラーへ反映するために取り出す。
pub struct UI描画の変換結果<操作> {
    pub(super) osへの出力: egui::PlatformOutput,
    pub(super) メインのウインドウへの命令list: Vec<egui::ViewportCommand>,
    pub(super) メインでないビューポートへの命令: egui::ViewportIdMap<Vec<egui::ViewportCommand>>, // 命令の無いビューポートは入れない
    pub(super) テクスチャの更新list: Vec<UIテクスチャの更新>,
    pub(super) ui描画データ: blitz_render::UI描画データ,
    pub(super) 論理画素あたりの物理画素数: 論理画素あたりの物理画素数,
    pub(super) 図形が描く範囲: Option<Vec<図形が描く論理座標の範囲>>, // テッセレーションの前の形ごとの範囲
    pub(super) 再描画の要求: 再描画の要求,
    pub(super) 画面の応答: 画面の応答<操作>,
}

impl<操作> UI描画の変換結果<操作> {
    // @explain OS を持つ層が命令を適用するために取り出す。固定入力の変換では OS を持たず、成果に命令を残す。
    pub(super) fn takeメインのウインドウへの命令list(&mut self) -> Vec<egui::ViewportCommand> {
        std::mem::take(&mut self.メインのウインドウへの命令list)
    }

    // @explain OSへの出力をウインドウへ反映するために取り出し、成果には空の出力を残す。
    pub(super) fn take_osへの出力(&mut self) -> egui::PlatformOutput {
        std::mem::take(&mut self.osへの出力)
    }

    // @explain メインでないビューポートへの命令をそれぞれの OS のウインドウへ適用するために取り出し、成果には空の表を残す。
    pub(super) fn takeメインでないビューポートへの命令(&mut self) -> egui::ViewportIdMap<Vec<egui::ViewportCommand>> {
        std::mem::take(&mut self.メインでないビューポートへの命令)
    }

    // @explain UIテクスチャの更新をレンダラーへ反映するために取り出し、成果には空の列を残す。
    pub(in super::super) fn takeテクスチャの更新list(&mut self) -> Vec<UIテクスチャの更新> {
        std::mem::take(&mut self.テクスチャの更新list)
    }

    // @explain 反映の後に残った描画データ・論理画素あたりの物理画素数・再描画の要求・画面の応答と、形が描いた論理座標の範囲をメインのウインドウの物理寸法で物理画素へ変換したUIを描いた範囲を、呼び出し側へ返す組にする。
    pub(crate) fn into_uiの描画出力(self, メインの寸法: ウインドウ寸法) -> UIの描画出力<操作> {
        let 範囲 = self.図形が描く範囲.map(|図形| UIを描いた範囲::from図形が描く範囲(図形, self.論理画素あたりの物理画素数, メインの寸法));
        UIの描画出力::new(self.ui描画データ, self.論理画素あたりの物理画素数, self.再描画の要求, self.画面の応答, 範囲)
    }

    /// @explain @contract 各実行の差分を順に反映したテクスチャの更新のスライスを返す。先頭に、前の変換が持ち越した削除(egui が解放を知らせた画像と、使われなくなった倍率のアトラス)が並ぶ。前の変換の成果のメッシュは、この成果の更新を反映する前に描き終えるか捨てる。
    pub fn テクスチャの更新list(&self) -> &[UIテクスチャの更新] {
        &self.テクスチャの更新list
    }

    pub fn into画面の応答(self) -> 画面の応答<操作> {
        self.画面の応答
    }
}
