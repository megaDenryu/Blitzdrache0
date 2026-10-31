//! resumed時のアプリのウインドウ(ウィンドウ・レンダラー・eguiの統合)の生成。起動時の世界を読んで載せるのは動いている世界の起動であり、ここは表示だけを作る。
//!
//! レンダラーはアプリのウインドウがblitz_renderのビルダー`レンダラーの作り方`で生成する。部品が揃ったことを検査して完成させるメソッドはblitz_render側が持つため、
//! ここは半端な状態を引き受ける型を作らない。作ると同じ検査が2箇所に並ぶ。

#[path = "window_setup/window_create.rs"]
mod window_create;
#[path = "window_setup/粒子の描画の指定.rs"]
mod 粒子の描画の指定;

use winit::event_loop::ActiveEventLoop;

use crate::cli::粒子表示モード;
use crate::error::起動Error;
use blitz_display::アプリのウインドウdef::{アプリのウインドウ, 表示の生成条件, 重ね描きの描画の指定};
use blitz_render::{提示の方式, 簡単な描き方の有無};

// 起動時に決まり、以降は変わらない画面の作り方。見え方から決まる値の1つの組と、ゲームの起動指定と計測の要求が決めた値を持つ。
pub(in crate::app) struct 画面の作り方 {
    pub(in crate::app) レンダラーの生成条件: blitz_render::レンダラーの生成条件, // 天空の見え方と見え方の方式の組が決めた7つ
    pub(in crate::app) 粒子表示: 粒子表示モード,
    pub(in crate::app) 開発ui初期有効: bool,
    pub(in crate::app) 実表示計測要求: blitz_render::実表示計測要求,
}

impl 画面の作り方 {
    // アプリのウインドウにウィンドウとレンダラーを作らせる。
    pub(in crate::app) fn try_表示を作る(&self, event_loop: &ActiveEventLoop) -> Result<アプリのウインドウ, 起動Error> {
        let 粒子 = self.粒子表示.try_to粒子の描画の指定()?;
        // ゲームは重ね描きの層へ線も面も渡さないため、重ね描きの処理位置と資源を作らない。ゲームは簡単な描き方の視点を作らないため、簡単な描き方のパイプラインを作らない。
        // ゲームは垂直同期を待って提示し、絵の出る間隔を表示の周期に揃える。
        let 条件 = 表示の生成条件::new(self.レンダラーの生成条件, 粒子, 重ね描きの描画の指定::使わない, 簡単な描き方の有無::使わない, self.実表示計測要求, 提示の方式::垂直同期を待つ);
        Ok(アプリのウインドウ::try_new(event_loop, window_create::ウィンドウの属性を作る(), 条件)?)
    }
}
