//! GPUにもウィンドウにも触れないeguiの描画変換。固定入力のテストも本番と同じ変換を通す。
//! メインでないビューポートの入れ子の実行が出したテクスチャの差分は、メインのウインドウの実行の差分より先に鏡像へ当てる。入れ子の実行はメインのウインドウの実行の途中で終わり、egui はその時点で差分を渡すためである。
//! 再描画の要求は、全部のビューポートが求めた待ち時間のうち最も短いものから決める。メインでないビューポートの描画もメインのウインドウの描画の中で行うためである。
//! メインとメインでないビューポートへの命令を、メインのウインドウの実行の出力から取り出す。egui は入れ子の実行の中で送られた命令を、最上位の実行の出力にまとめて出すためである。
//! 差分は実行の点あたり画素数と組で受け、グリフアトラスだけを倍率別の画像へ写す。差分が無い実行も倍率の使用を表し、使われなくなった倍率の画像は削除へ写す。
//! UIを描いた範囲は、作るときに計算すると決めた変換器だけが、テッセレーションへ渡す前の形から計算する(`UIを描いた範囲の計算の有無`)。

use super::super::{再描画の要求, 画面の応答, 画面の描画Error};
use super::ui描画の変換の成果def::UI描画の変換の成果;
use super::テクスチャミラーdef::テクスチャミラー;
use super::図形listの描画データへの変換;
use super::{UIを描いた範囲の計算の有無, 実行のテクスチャの差分, 点あたり画素数};

/// 呼び出し側が画面を描き、操作と再描画の要求を返す契約。
pub trait UIへ描く画面 {
    /// 画面から呼び出し側へ渡す操作の型。
    type 操作;
    /// eguiが複数回呼ぶ場合も編集値を持ち続け、最後の実行の応答を返す。
    fn render_ui(&mut self, コンテキスト: &egui::Context) -> 画面の応答<Self::操作>;
}

/// eguiの入力からUI描画データと画像の更新を作るGPU不要の変換器。
pub struct UI描画の変換器 {
    コンテキスト: egui::Context,
    ミラー: テクスチャミラー,
    uiを描いた範囲の計算: UIを描いた範囲の計算の有無,
}

impl UI描画の変換器 {
    /// フォントとテーマを呼び出し側が設定したContextと、UIを実行するたびにUIを描いた範囲を計算するかを受け取る。
    pub fn new(コンテキスト: egui::Context, uiを描いた範囲の計算: UIを描いた範囲の計算の有無) -> Self {
        Self {
            コンテキスト,
            ミラー: テクスチャミラー::new(),
            uiを描いた範囲の計算,
        }
    }

    /// 固定入力でも本番の入力でも同じ変換を行い、失敗時も最後の画面の応答を返す。
    pub fn try_画面を描いて変換する<画面: UIへ描く画面 + ?Sized>(&mut self, 画面: &mut 画面, 入力: egui::RawInput) -> Result<UI描画の変換の成果<画面::操作>, 画面の描画Error<画面::操作>> {
        self.try_入れ子の差分と画面を描いて変換する(画面, 入力, Vec::new)
    }

    /// 画面を実行し、実行のあいだに入れ子の実行が出したテクスチャの差分(`take入れ子の差分` が返す)を先に、メインのウインドウの実行の差分を後に鏡像へ当てて変換する。
    pub(in crate::アプリのウインドウdef) fn try_入れ子の差分と画面を描いて変換する<画面: UIへ描く画面 + ?Sized>(
        &mut self,
        画面: &mut 画面,
        入力: egui::RawInput,
        take入れ子の差分: impl FnOnce() -> Vec<実行のテクスチャの差分>,
    ) -> Result<UI描画の変換の成果<画面::操作>, 画面の描画Error<画面::操作>> {
        let mut 応答 = None;
        let mut 出力 = self.コンテキスト.run(入力, |コンテキスト| 応答 = Some(画面.render_ui(コンテキスト)));
        // egui::Context::runは少なくとも1回画面を実行する。各回の操作を連結すると同じ設定を重複適用するため、最後の応答だけを残す。
        let 応答 = 応答.unwrap_or_else(|| panic!("eguiが画面を実行しなかった"));
        let 最も短い待ち時間 = 出力.viewport_output.values().map(|出力| 出力.repaint_delay).min();
        let メインのウインドウへの命令list = 出力.viewport_output.get_mut(&egui::ViewportId::ROOT).map(|出力| std::mem::take(&mut 出力.commands)).unwrap_or_default();
        let メインでないビューポートへの命令 = 出力
            .viewport_output
            .iter_mut()
            .filter(|(識別子, _)| **識別子 != egui::ViewportId::ROOT)
            .map(|(識別子, 出力)| (*識別子, std::mem::take(&mut 出力.commands)))
            .filter(|(_, 命令)| !命令.is_empty())
            .collect();
        let eguiの要求 = 最も短い待ち時間.map_or(再描画の要求::要求なし, 再描画の要求::from_eguiの待ち時間);
        let 再描画の要求 = eguiの要求.早い方を選ぶ(応答.再描画の要求());
        let このウインドウの差分 = 実行のテクスチャの差分::from_eguiの実行の出力(出力.textures_delta, 出力.pixels_per_point);
        let 倍率 = このウインドウの差分.倍率();
        let mut 実行のテクスチャの差分list = take入れ子の差分();
        実行のテクスチャの差分list.push(このウインドウの差分);
        let テクスチャの更新list = match self.ミラー.try_実行の差分を反映する(&実行のテクスチャの差分list) {
            Ok(テクスチャの更新list) => テクスチャの更新list,
            Err(原因) => return Err(画面の描画Error::new(応答, 原因.into())),
        };
        let uiを描いた矩形 = self.uiを描いた範囲の計算.calc図形が描く範囲(&出力.shapes);
        let ui描画データ = self.図形を描画データにする(出力.shapes, 倍率);
        Ok(UI描画の変換の成果 {
            osへの出力: 出力.platform_output,
            メインのウインドウへの命令list,
            メインでないビューポートへの命令,
            テクスチャの更新list,
            ui描画データ,
            点あたり画素数: 倍率,
            uiを描いた矩形,
            再描画の要求,
            画面の応答: 応答,
        })
    }

    /// 1回の実行が描いた図形を、その実行の点あたり画素数で分割してUI描画データにする。メインでないビューポートの図形も同じ分割を通す。
    pub(in crate::アプリのウインドウdef) fn 図形を描画データにする(&self, 図形: Vec<egui::epaint::ClippedShape>, 倍率: 点あたり画素数) -> blitz_render::UI描画データ {
        let 図形list = self.コンテキスト.tessellate(図形, 倍率.eguiへ渡す値());
        図形listの描画データへの変換::to_ui描画データ(&図形list, 倍率)
    }
}
