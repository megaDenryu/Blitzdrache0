//! エディターのウィンドウ: 待機型のイベントループの中で、表示の据え付けを開いてから閉じるまでの状態を持つ型。
//!
//! 開くのはイベントループが最初に再開を知らせたときであり、閉じるのは利用者がウィンドウを閉じたときである。
//! 閉じたときに表示の据え付けを手放すのは、レンダラーをイベントループが生きているうちに破棄するためである。
//! 開いている状態だけが表示の据え付けを箱に入れて持つのは、表示の据え付けが14キロバイトを超え、ほかの3つの状態まで同じ大きさにしないためである。箱は起動時に1回だけ確保する。

use blitz_display::表示の据え付けの定義::表示の据え付け;
use sengen_egui::{テーマ, 日本語フォントの候補, 明暗};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use super::エディターの起動エラーの定義::エディターの起動エラー;
use super::表示の生成条件の作成::シーンビューの見え方から表示の生成条件を作る;

/// ウィンドウの題名。
const ウィンドウの題名: &str = "Blitzdrache0 エディター";
/// エディターの画面全体の見た目。基調だけを決め、ほかの項目は SengenEgui の既定に任せる。
const 画面のテーマ: テーマ = テーマ::基調から作る(明暗::濃色);

/// エディターのウィンドウとは、イベントループの中でウィンドウを開く前・開いている・閉じた・開けなかったのどれにあるかと、開いている間の表示の据え付けのことである。
pub(crate) enum エディターのウィンドウ {
    開く前,
    開いている(Box<表示の据え付け>),
    閉じた,
    開けなかった(エディターの起動エラー),
}

impl エディターのウィンドウ {
    /// イベントループが終わった後に呼ぶ。開けなかったときだけ、その理由を返す。
    pub(crate) fn 閉じた後の結果を返す(self) -> Result<(), エディターの起動エラー> {
        match self {
            Self::開けなかった(誤り) => Err(誤り),
            Self::開く前 | Self::開いている(_) | Self::閉じた => Ok(()),
        }
    }

    // ウィンドウとレンダラーとeguiを据え、SengenEguiのテーマと日本語フォントをeguiへ設定する。
    // フォントが1つも読めなくても起動を続けるのは、日本語の字形が欠けるだけで、編集はできるためである。
    fn 表示を据える(event_loop: &ActiveEventLoop) -> Result<表示の据え付け, エディターの起動エラー> {
        let 条件 = シーンビューの見え方から表示の生成条件を作る()?;
        let 表示 = 表示の据え付け::生成する(event_loop, Window::default_attributes().with_title(ウィンドウの題名), 条件)?;
        画面のテーマ.適用する(表示.eguiの本体を見る());
        if let Err(失敗) = 日本語フォントの候補::標準で入っている候補().最初に読めたものを設定する(表示.eguiの本体を見る()) {
            eprintln!("[blitz_editor] {失敗}。表示が崩れる場合は OS へ日本語フォントを導入する");
        }
        Ok(表示)
    }
}

impl ApplicationHandler for エディターのウィンドウ {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if !matches!(self, Self::開く前) {
            return;
        }
        *self = match Self::表示を据える(event_loop) {
            Ok(表示) => Self::開いている(Box::new(表示)),
            Err(誤り) => {
                event_loop.exit();
                Self::開けなかった(誤り)
            }
        };
    }

    // ウィンドウの出来事は winit の列挙であり、版を上げると枝が増えうるため、扱わない出来事を残りの枝でまとめて受ける。
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _ウィンドウの識別子: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                *self = Self::閉じた;
                event_loop.exit();
            }
            WindowEvent::Resized(_) => {
                if let Self::開いている(表示) = self {
                    表示.提示寸法の変更を通知する();
                }
            }
            _ => {}
        }
    }
}
