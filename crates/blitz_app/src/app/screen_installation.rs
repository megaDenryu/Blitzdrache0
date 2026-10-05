//! 画面の据え付け。レンダラー・画面へ重ねるUI・ウィンドウの3つは、起動の途中(カタログを読んだ後)に
//! `resume`の同じ地点で揃って据わり、終了時に同じ地点で揃って消える。同時に生まれて同時に消える状態を
//! 別々の`Option`で持つと「一部だけ据わっている」という起こり得ない組み合わせが型の上で表現可能になるため、
//! 1つの型へまとめる。
//! 参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断11」、グローバルCLAUDE.md「不在・未設定・使用不可」。

use std::sync::Arc;

use winit::event::WindowEvent;
use winit::window::Window;

use blitz_render::{UI描画データ, ウィンドウ寸法, レンダラー};

use crate::error::起動エラー;
use crate::overlay_ui::stats::開発UI統計;
use crate::overlay_ui::{画面へ重ねるUI, 画面へ重ねる内容};

/// レンダラーはウィンドウの複製を自分で所有し、描画面(サーフェス)を破棄した後に手放す。ウィンドウは最後の複製が捨てられたときに消えるため、フィールドの宣言順に依らず、描画面の破棄はウィンドウの破棄より先に起こる。
/// 宣言順は、レンダラーを先に捨てる今の順のまま保つ。
pub(in crate::app) struct 画面の据え付け {
    レンダラー: レンダラー,
    画面へ重ねるui: 画面へ重ねるUI,
    window: Arc<Window>,
}

impl 画面の据え付け {
    pub(in crate::app) fn 据える(レンダラー: レンダラー, 画面へ重ねるui: 画面へ重ねるUI, window: Arc<Window>) -> Self {
        Self { レンダラー, 画面へ重ねるui, window }
    }

    /// 描画の下流が据え付けを無条件に借りる口。
    ///
    /// 注意: 据え付けの無い描画機会は描画の入口(`一フレーム実行する`)が弾く。その不変条件が破れたときは
    /// 回復のしようが無いため、`Option`を返して呼び出し側へ到達しない防御を書かせるのではなく、ここで落とす。
    /// 据え付けの枠(`Option`)を引数で受けるのは、呼び出し側が`アプリ`の他のフィールドと同時に借りられるようにするためである。
    pub(in crate::app) fn 描画の最中に借りる(据え付けの枠: &mut Option<Self>) -> &mut Self {
        match 据え付けの枠 {
            Some(据え付け) => 据え付け,
            None => panic!("描画の下流が据え付けの無い状態へ到達した(描画の入口が据え付けの無い描画機会を弾く不変条件が破れている)"),
        }
    }

    /// `描画の最中に借りる`の読み取りだけの対。不変条件も落ちる理由も同じである。
    pub(in crate::app) fn 描画の最中に見る(据え付けの枠: &Option<Self>) -> &Self {
        match 据え付けの枠 {
            Some(据え付け) => 据え付け,
            None => panic!("描画の下流が据え付けの無い状態へ到達した(描画の入口が据え付けの無い描画機会を弾く不変条件が破れている)"),
        }
    }

    pub(in crate::app) fn レンダラーを借りる(&mut self) -> &mut レンダラー {
        &mut self.レンダラー
    }

    pub(in crate::app) fn レンダラーを見る(&self) -> &レンダラー {
        &self.レンダラー
    }

    pub(in crate::app) fn ウィンドウを見る(&self) -> &Window {
        &self.window
    }

    /// 毎描画で寸法を読む視点の履歴と布の配線にwinitの型を見せないため、ここでウィンドウ寸法へ写して渡す。
    pub(in crate::app) fn ウィンドウの物理寸法(&self) -> ウィンドウ寸法 {
        let 寸法 = self.window.inner_size();
        ウィンドウ寸法::生成する(寸法.width, 寸法.height)
    }

    pub(in crate::app) fn 次の描画を要求する(&self) {
        self.window.request_redraw();
    }

    pub(in crate::app) fn 画面の寸法の変化をレンダラーへ通知する(&mut self, 寸法: ウィンドウ寸法) {
        self.レンダラー.サイズ変更を通知する(寸法);
    }

    /// eguiがこのwinitイベントを消費したかを返す。消費されたイベントは呼び出し元がカメラ入力へ流さない。
    pub(in crate::app) fn uiがwinitイベントを消費したか(&mut self, event: &WindowEvent) -> bool {
        self.画面へ重ねるui.winitイベントを取り込む(&self.window, event)
    }

    pub(in crate::app) fn 開発パネルの表示を切り替える(&mut self) {
        self.画面へ重ねるui.開発パネルの表示を切り替える();
    }

    /// 開発パネルへ載せる統計。レンダラーの計器とUI自身のフレーム時間の両方を読むため、この型が組む。
    pub(in crate::app) fn 開発パネルの統計を採る(&mut self) -> Option<開発UI統計> {
        let フレーム時間ms = self.画面へ重ねるui.フレーム時間を記録する();
        if !self.画面へ重ねるui.開発パネルを表示するか() {
            return None;
        }
        Some(開発UI統計 {
            パス別gpu時間: self.レンダラー.パス別gpu時間を取得する(),
            フレーム時間ms,
            検証件数: self.レンダラー.検証カウンタを取得する().件数を読む(),
        })
    }

    /// このフレームぶんのUI描画データを組む。`露出`と`ブレンド`はスライダーが書き換えるため可変で受ける。
    pub(in crate::app) fn ui描画データを作る(
        &mut self, 内容: 画面へ重ねる内容, 露出: &mut blitz_appearance::露出倍率, ブレンド: &mut crate::cli::アニメーションのブレンド係数
    ) -> Result<Option<UI描画データ>, 起動エラー> {
        self.画面へ重ねるui.描画データを作る(&self.window, &mut self.レンダラー, 内容, 露出, ブレンド)
    }
}
