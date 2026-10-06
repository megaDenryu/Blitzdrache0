//! エディターのウィンドウ: 待機型のイベントループの中で、エディターを開いてから閉じるまでの状態を持ち、イベントループの出来事をエディターへ配る型。
//!
//! 開くのはイベントループが最初に再開を知らせたときであり、閉じるのは利用者がウィンドウを閉じたとき、画面の確かめが描き終えたとき、開けなかったとき、描画が失敗したときである。
//! 閉じたときにエディターを手放すのは、レンダラーをイベントループが生きているうちに破棄するためである。
//! 開いている状態だけがエディターを箱に入れて持つのは、表示の据え付けが14キロバイトを超え、ほかの状態まで同じ大きさにしないためである。箱は起動時に1回だけ確保する。
//! 時計はイベントループの1つの出来事を受けるたびに1回だけ読み、その時刻をエディターの工程へ渡す。

use std::time::Instant;

use blitz_render::検証カウンタ;
use thiserror::Error;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use super::エディターの定義::エディター;
use super::エディターの描画エラーの定義::エディターの描画エラー;
use super::エディターの起動エラーの定義::エディターの起動エラー;
use super::画面の確かめの定義::画面の確かめの結果;
use super::起動の指定の定義::起動の指定;

/// エディターが止まった理由とは、エディターを開けなかったか、開いた後の描画が失敗したかのことである。
#[derive(Debug, Error)]
pub(crate) enum エディターが止まった理由 {
    #[error(transparent)]
    開けなかった(#[from] エディターの起動エラー),
    #[error(transparent)]
    描画が失敗した(#[from] エディターの描画エラー),
}

/// 閉じた後の終わり方とは、イベントループが終わった後に、エディターが利用者の手で閉じられたか、画面の確かめを描き終えたかの区別のことである。
pub(crate) enum 閉じた後の終わり方 {
    閉じられた,
    確かめを描き終えた(画面の確かめの結果, 検証カウンタ), // 検証層の指摘の件数は、エディターを手放した後にこの複製から読む
}

/// エディターのウィンドウとは、イベントループの中でエディターを開く前・開いている・閉じた・止まったのどれにあるかのことである。画面の確かめを描き終えたことは、閉じた状態が持つ終わり方で表す。
pub(crate) enum エディターのウィンドウ {
    開く前(起動の指定),
    開いている(Box<エディター>),
    閉じた(閉じた後の終わり方),
    止まった(エディターが止まった理由),
}

impl エディターのウィンドウ {
    /// イベントループが終わった後に呼ぶ。止まったなら、その理由を返す。
    pub(crate) fn 閉じた後の終わり方を返す(self) -> Result<閉じた後の終わり方, エディターが止まった理由> {
        match self {
            Self::止まった(理由) => Err(理由),
            Self::閉じた(終わり方) => Ok(終わり方),
            Self::開く前(_) | Self::開いている(_) => Ok(閉じた後の終わり方::閉じられた),
        }
    }

    // 描画を1回通す。画面の確かめを描き終えたか描画が失敗したら、次の状態を返してイベントループを終える。エディターは次の状態へ置き換えたときに手放す。
    fn 描画を通す(エディター: &mut エディター, event_loop: &ActiveEventLoop, 今: Instant) -> Option<Self> {
        let 次の状態 = match エディター.一描画を通す(今) {
            Ok(None) => return None,
            Ok(Some(結果)) => Self::閉じた(閉じた後の終わり方::確かめを描き終えた(結果, エディター.検証カウンタを取得する())),
            Err(誤り) => Self::止まった(誤り.into()),
        };
        event_loop.exit();
        Some(次の状態)
    }
}

impl ApplicationHandler for エディターのウィンドウ {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Self::開く前(指定) = self else {
            return;
        };
        *self = match エディター::開く(event_loop, *指定, Instant::now()) {
            Ok(エディター) => Self::開いている(Box::new(エディター)),
            Err(誤り) => {
                event_loop.exit();
                Self::止まった(誤り.into())
            }
        };
    }

    // ウィンドウの出来事は winit の列挙であり、版を上げると選択肢が増えうるため、描画と閉じる要求のほかはエディターへまとめて配る。
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _ウィンドウの識別子: WindowId, event: WindowEvent) {
        let Self::開いている(エディター) = self else {
            return;
        };
        let 今 = Instant::now();
        match event {
            WindowEvent::CloseRequested => {
                *self = Self::閉じた(閉じた後の終わり方::閉じられた);
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Some(次の状態) = Self::描画を通す(エディター, event_loop, 今) {
                    *self = 次の状態;
                }
            }
            _ => エディター.ウィンドウの出来事を受ける(&event, 今),
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Self::開いている(エディター) = self {
            エディター.次の描画を予約する(event_loop, Instant::now());
        }
    }
}
