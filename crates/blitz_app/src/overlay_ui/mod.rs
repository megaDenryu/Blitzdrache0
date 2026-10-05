//! 画面へ重ねるUI(egui)の統合(判断31〜34)。egui/egui-winitへの依存はblitz_appにのみ閉じ、
//! blitz_renderは自前のUI描画語彙のみを知る(判断32)。重ねる中身は開発パネルが`panel`にある。
//! 開発パネルはF3で表示を切り替え、既定は非表示、`--dev-ui`で起動時から表示する。
//! 重ねるものが1つも無いフレームはeguiを一切実行しない。

mod font_setup;
mod frame_time;
mod game_screen;
mod mesh_convert;
mod overlay_content;
mod panel;
mod scissor_convert;
mod texture_id_map;
mod texture_mirror;
mod texture_sync;
#[cfg(test)]
#[path = "ui描画の変換の基準値の試験.rs"]
mod ui描画の変換の基準値の試験;
#[path = "ui描画の変換器の定義.rs"]
mod ui描画の変換器の定義;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "ui描画の試験の共通.rs"]
mod ui描画の試験の共通;
#[path = "ゲームの計器の面.rs"]
mod ゲームの計器の面;
#[cfg(test)]
#[path = "ゲーム画面の変換の基準値の試験.rs"]
mod ゲーム画面の変換の基準値の試験;

pub(crate) mod stats;

pub(crate) use game_screen::ゲーム画面の表示内容;
pub(crate) use overlay_content::画面へ重ねる内容;

use winit::event::WindowEvent;
use winit::window::Window;

use crate::error::起動エラー;
use frame_time::フレーム時間計測;
use texture_sync::UIテクスチャの更新;
use ui描画の変換器の定義::UI描画の変換器;

pub(crate) struct 画面へ重ねるUI {
    変換器: UI描画の変換器,
    winit統合: egui_winit::State,
    フレーム時間: フレーム時間計測,
    開発パネルを表示するか: bool,
}

impl 画面へ重ねるUI {
    pub(crate) fn 生成する(window: &Window, 開発パネルの初期表示: bool) -> Self {
        let コンテキスト = egui::Context::default();
        font_setup::日本語フォントを追加する(&コンテキスト);
        let 初期ppp = egui_winit::pixels_per_point(&コンテキスト, window);
        let winit統合 = egui_winit::State::new(コンテキスト.clone(), egui::ViewportId::ROOT, window, Some(初期ppp), window.theme(), None);
        Self {
            変換器: UI描画の変換器::生成する(コンテキスト),
            winit統合,
            フレーム時間: フレーム時間計測::生成する(),
            開発パネルを表示するか: 開発パネルの初期表示,
        }
    }

    pub(crate) fn 開発パネルの表示を切り替える(&mut self) {
        self.開発パネルを表示するか = !self.開発パネルを表示するか;
    }

    pub(crate) fn 開発パネルを表示するか(&self) -> bool {
        self.開発パネルを表示するか
    }

    /// eguiが消費したイベントは呼び出し元(入力層)へ渡さない。開発パネルを表示していないフレームは
    /// eguiがマウスもキーも受け取らないため常にfalse(消費しない)を返す。ゲームの画面はキー操作を1つも持たず、
    /// 操作は共通入力層が確定するため、この判定は開発パネルの表示だけで決まる。
    pub(crate) fn winitイベントを取り込む(&mut self, window: &Window, event: &WindowEvent) -> bool {
        if !self.開発パネルを表示するか {
            return false;
        }
        self.winit統合.on_window_event(window, event).consumed
    }

    /// このフレームぶんのegui実行と、メッシュ変換・UIテクスチャ反映までを行う。
    /// 重ねるものが1つも無いフレームはeguiを実行せず、winitの入力も取り出さずに`None`を返す(判断34)。この判定は入力を取り出す前に行う。
    /// `露出`・`ブレンド`はスライダーが書き換えるため可変参照で受ける(判断39・45)。
    pub(crate) fn 描画データを作る(
        &mut self,
        window: &Window,
        レンダラー: &mut blitz_render::レンダラー,
        内容: 画面へ重ねる内容,
        露出: &mut blitz_appearance::露出倍率,
        ブレンド: &mut crate::cli::アニメーションのブレンド係数,
    ) -> Result<Option<blitz_render::UI描画データ>, 起動エラー> {
        if 内容.重ねるものが無いか(self.開発パネルを表示するか) {
            return Ok(None);
        }
        let mut 画面 = 内容.描く画面にする(self.開発パネルを表示するか, 露出, ブレンド);
        let 入力 = self.winit統合.take_egui_input(window);
        let 成果 = self.変換器.画面を描いて変換する(&mut 画面, 入力)?;
        self.winit統合.handle_platform_output(window, 成果.osへの出力);
        for 更新 in 成果.テクスチャの更新一覧 {
            テクスチャの更新をレンダラーへ反映する(更新, レンダラー)?;
        }
        Ok(Some(成果.ui描画データ))
    }

    /// このフレームのCPU側経過時間を記録し、更新後の移動平均(ミリ秒)を返す。
    pub(crate) fn フレーム時間を記録する(&mut self) -> f64 {
        self.フレーム時間.記録する()
    }
}

// 変換器はGPUに触らないため、変換器が作った更新の列をレンダラーへ反映するのはこの呼び出し側だけである。
fn テクスチャの更新をレンダラーへ反映する(更新: UIテクスチャの更新, レンダラー: &mut blitz_render::レンダラー) -> Result<(), blitz_render::レンダラーエラー> {
    match 更新 {
        UIテクスチャの更新::登録(識別子, 素材) => レンダラー.uiテクスチャを登録する(識別子, 素材),
        UIテクスチャの更新::削除(識別子) => {
            レンダラー.uiテクスチャを削除する(識別子);
            Ok(())
        }
    }
}
