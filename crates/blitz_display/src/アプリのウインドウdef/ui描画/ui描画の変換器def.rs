//! GPUにもウィンドウにも触れないeguiの描画変換。固定入力のテストも本番と同じ変換を通す。
//! メインでないビューポートの入れ子の実行が出したテクスチャの差分は、メインのウインドウの実行の差分より先に鏡へ当てる。入れ子の実行はメインのウインドウの実行の途中で終わり、egui はその時点で差分を渡すためである。
//! 再描画の要求は、全部のビューポートが求めた待ち時間のうち最も短いものから決める。メインでないビューポートの描画もメインのウインドウの描画の中で行うためである。
//! メインでないビューポートへの命令も、メインのウインドウの実行の出力から取り出す。egui は入れ子の実行の中で送られた命令を、最上位の実行の出力にまとめて出すためである。
//! UIを描いた範囲は、作るときに計算すると決めた変換器だけが、テッセレーションへ渡す前の形から計算する(`UIを描いた範囲の計算の有無`)。

use super::super::{再描画の要求, 画面の応答, 画面の描画Error};
use super::ui描画の変換の成果def::UI描画の変換の成果;
use super::テクスチャミラーdef::テクスチャミラー;
use super::図形一覧の描画データへの変換;
use super::{UIを描いた範囲の計算の有無, 点あたり画素数};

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

    /// 画面を実行し、実行のあいだに入れ子の実行が出したテクスチャの差分(`入れ子の差分を引き取る` が返す)を先に、メインのウインドウの実行の差分を後に鏡へ当てて変換する。
    pub(crate) fn try_入れ子の差分と画面を描いて変換する<画面: UIへ描く画面 + ?Sized>(
        &mut self,
        画面: &mut 画面,
        入力: egui::RawInput,
        入れ子の差分を引き取る: impl FnOnce() -> Vec<egui::TexturesDelta>,
    ) -> Result<UI描画の変換の成果<画面::操作>, 画面の描画Error<画面::操作>> {
        let mut 応答 = None;
        let mut 出力 = self.コンテキスト.run(入力, |コンテキスト| 応答 = Some(画面.render_ui(コンテキスト)));
        // egui::Context::runは少なくとも1回画面を実行する。各回の操作を連結すると同じ設定を重複適用するため、最後の応答だけを残す。
        let 応答 = 応答.unwrap_or_else(|| panic!("eguiが画面を実行しなかった"));
        let 最も短い待ち時間 = 出力.viewport_output.values().map(|出力| 出力.repaint_delay).min();
        let メインでないビューポートへの命令 = 出力
            .viewport_output
            .iter_mut()
            .filter(|(識別子, _)| **識別子 != egui::ViewportId::ROOT)
            .map(|(識別子, 出力)| (*識別子, std::mem::take(&mut 出力.commands)))
            .filter(|(_, 命令)| !命令.is_empty())
            .collect();
        let eguiの要求 = 最も短い待ち時間.map_or(再描画の要求::要求なし, 再描画の要求::from_eguiの待ち時間);
        let 再描画の要求 = eguiの要求.早い方を選ぶ(応答.再描画の要求());
        let mut テクスチャの更新一覧 = Vec::new();
        for 差分 in 入れ子の差分を引き取る().iter().chain(std::iter::once(&出力.textures_delta)) {
            match self.ミラー.try_差分を反映して更新の列を作る(差分) {
                Ok(更新) => テクスチャの更新一覧.extend(更新),
                Err(原因) => return Err(画面の描画Error::new(応答, 原因.into())),
            }
        }
        let uiを描いた矩形 = self.uiを描いた範囲の計算.calc図形が描く範囲(&出力.shapes);
        let (ui描画データ, 倍率) = self.図形を描画データにする(出力.shapes, 出力.pixels_per_point);
        Ok(UI描画の変換の成果 {
            osへの出力: 出力.platform_output,
            メインでないビューポートへの命令,
            テクスチャの更新一覧,
            ui描画データ,
            点あたり画素数: 倍率,
            uiを描いた矩形,
            再描画の要求,
            画面の応答: 応答,
        })
    }

    /// 1回の実行が描いた図形を、その実行の点あたり画素数で分割してUI描画データにする。メインでないビューポートの図形も同じ分割を通す。
    pub(crate) fn 図形を描画データにする(&self, 図形: Vec<egui::epaint::ClippedShape>, eguiの倍率: f32) -> (blitz_render::UI描画データ, 点あたり画素数) {
        let 図形一覧 = self.コンテキスト.tessellate(図形, eguiの倍率);
        let 倍率 = 点あたり画素数::from_eguiの実行の倍率(eguiの倍率);
        (図形一覧の描画データへの変換::to_ui描画データ(&図形一覧, 倍率), 倍率)
    }
}
