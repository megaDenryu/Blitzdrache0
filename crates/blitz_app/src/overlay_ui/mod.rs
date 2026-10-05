//! 画面へ重ねるUI(egui)のゲームの側(判断31〜34)。ゲームの画面と開発パネルの中身・表示の有無・フレーム時間を持つ。
//! eguiとwinitの統合とUI描画データへの変換は表示の据え付け(`crate::表示の据え付けの定義`)が持ち、blitz_renderは自前のUI描画語彙のみを知る(判断32)。
//! 重ねる中身は開発パネルが`panel`にある。開発パネルはF3で表示を切り替え、既定は非表示、`--dev-ui`で起動時から表示する。
//! 重ねるものが1つも無いフレームはeguiを一切実行しない。

mod font_setup;
mod frame_time;
mod game_screen;
mod overlay_content;
mod panel;
#[path = "ゲームの計器の面.rs"]
mod ゲームの計器の面;
#[cfg(test)]
#[path = "ゲーム画面の変換の基準値の試験.rs"]
mod ゲーム画面の変換の基準値の試験;

pub(crate) mod stats;

pub(crate) use game_screen::ゲーム画面の表示内容;
pub(crate) use overlay_content::画面へ重ねる内容;

use crate::error::起動エラー;
use crate::表示の据え付けの定義::{UIの描画成果, UI入力の扱い, 表示の据え付け};
use frame_time::フレーム時間計測;

pub(crate) struct 画面へ重ねるUI {
    フレーム時間: フレーム時間計測,
    開発パネルを表示するか: bool,
}

impl 画面へ重ねるUI {
    /// 日本語のフォントを表示の据え付けのeguiへ足す。eguiとwinitの統合は表示の据え付けが持つ。
    pub(crate) fn 生成する(コンテキスト: &egui::Context, 開発パネルの初期表示: bool) -> Self {
        font_setup::日本語フォントを追加する(コンテキスト);
        Self {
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
    /// eguiがマウスもキーも受け取らないため、イベントをeguiへ渡さない(消費しない)。ゲームの画面はキー操作を1つも持たず、
    /// 操作は共通入力層が確定するため、この判定は開発パネルの表示だけで決まる。
    pub(crate) fn ui入力の扱い(&self) -> UI入力の扱い {
        if self.開発パネルを表示するか { UI入力の扱い::渡す } else { UI入力の扱い::渡さない }
    }

    /// このフレームぶんの画面を表示の据え付けへ渡し、egui実行と、メッシュ変換・UIテクスチャ反映までを行わせる。
    /// 重ねるものが1つも無いフレームは画面を渡さないため、表示の据え付けはeguiを実行せず、winitの入力も取り出さない(判断34)。
    /// `露出`・`ブレンド`はスライダーが書き換えるため可変参照で受ける(判断39・45)。
    pub(crate) fn 描画データを作る(
        &mut self, 表示: &mut 表示の据え付け, 内容: 画面へ重ねる内容, 露出: &mut blitz_appearance::露出倍率, ブレンド: &mut crate::cli::アニメーションのブレンド係数
    ) -> Result<UIの描画成果, 起動エラー> {
        if 内容.重ねるものが無いか(self.開発パネルを表示するか) {
            return 表示.ui描画データを作る(None).map_err(crate::error::表示の据え付けエラーを起動エラーへ写す);
        }
        let mut 画面 = 内容.描く画面にする(self.開発パネルを表示するか, 露出, ブレンド);
        表示.ui描画データを作る(Some(&mut 画面)).map_err(crate::error::表示の据え付けエラーを起動エラーへ写す)
    }

    /// このフレームのCPU側経過時間を記録し、更新後の移動平均(ミリ秒)を返す。
    pub(crate) fn フレーム時間を記録する(&mut self) -> f64 {
        self.フレーム時間.記録する()
    }
}
