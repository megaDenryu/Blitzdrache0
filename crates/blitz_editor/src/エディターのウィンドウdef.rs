//! エディターのウィンドウ: 待機型のイベントループの中で、エディターを開いてから閉じるまでの状態を持ち、イベントループの出来事をエディターへ配る型。
//!
//! 開くのはイベントループが最初に再開を知らせたときであり、閉じるのは利用者がウィンドウを閉じたとき、決まった回数を描く起動が描き終えたとき、開けなかったとき、描画か筆の適用の後の地面の映し直しが失敗したときである。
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

use super::エディターdef::エディター;
use super::エディターの描画エラーdef::エディターの描画Error;
use super::エディターの起動エラーdef::エディターの起動Error;
use super::決まった回数を描き終えた結果def::決まった回数を描き終えた観測結果;
use super::起動の指定def::起動の指定;

/// エディターが止まった理由とは、エディターを開けなかったか、開いた後の描画が失敗したかのことである。
#[derive(Debug, Error)]
pub(crate) enum エディターの停止Error {
    #[error(transparent)]
    開けなかった(#[from] エディターの起動Error),
    #[error(transparent)]
    描画が失敗した(#[from] エディターの描画Error),
}

/// 閉じた後の終わり方とは、イベントループが終わった後に、エディターが利用者の手で閉じられたか、決まった回数を描く起動(画面の確かめと地形の焼き直しの計測)が描き終えたかの区別のことである。結果を`Box`に入れるのは、結果が200バイトを超え、データを持たない`閉じられた`まで同じ大きさにしないためである。
pub(crate) enum 閉じた後の終わり方 {
    閉じられた,
    決まった回数を描き終えた(Box<決まった回数を描き終えた観測結果>, 検証カウンタ), // 検証層の指摘の件数は、エディターを手放した後にこの複製から読む
}

/// エディターのウィンドウとは、イベントループの中でエディターを開く前・開いている・閉じた・止まったのどれにあるかのことである。決まった回数を描き終えたことは、閉じた状態が持つ終わり方で表す。
pub(crate) enum エディターのウィンドウ {
    開く前(起動の指定),
    開いている(Box<エディター>),
    閉じた(閉じた後の終わり方),
    止まった(エディターの停止Error),
}

impl エディターのウィンドウ {
    /// イベントループが終わった後に呼ぶ。止まったなら、その理由を返す。
    pub(crate) fn try_into閉じた後の終わり方(self) -> Result<閉じた後の終わり方, エディターの停止Error> {
        match self {
            Self::止まった(理由) => Err(理由),
            Self::閉じた(終わり方) => Ok(終わり方),
            Self::開く前(_) | Self::開いている(_) => Ok(閉じた後の終わり方::閉じられた),
        }
    }

    // 描画を1回通す。決まった回数を描く起動が描き終えたか描画が失敗したら、次の状態を返してイベントループを終える。エディターは次の状態へ置き換えたときに手放す。
    fn 描画を通す(エディター: &mut エディター, イベントループ: &ActiveEventLoop, 今: Instant) -> Option<Self> {
        let 次の状態 = match エディター.try_描画を1回行う(今) {
            Ok(None) => return None,
            Ok(Some(結果)) => Self::閉じた(閉じた後の終わり方::決まった回数を描き終えた(Box::new(結果), エディター.検証カウンタ())),
            Err(誤り) => Self::止まった(誤り.into()),
        };
        イベントループ.exit();
        Some(次の状態)
    }
}

impl ApplicationHandler for エディターのウィンドウ {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        let Self::開く前(指定) = self else {
            return;
        };
        *self = match エディター::try_開く(イベントループ, 指定.clone(), Instant::now()) {
            Ok(エディター) => Self::開いている(Box::new(エディター)),
            Err(誤り) => {
                イベントループ.exit();
                Self::止まった(誤り.into())
            }
        };
    }

    // ウィンドウの出来事は winit の列挙であり、版を上げると選択肢が増えうるため、描画と閉じる要求のほかはエディターへまとめて配る。
    fn window_event(&mut self, イベントループ: &ActiveEventLoop, _ウィンドウの識別子: WindowId, ウィンドウの出来事: WindowEvent) {
        let Self::開いている(エディター) = self else {
            return;
        };
        let 今 = Instant::now();
        match ウィンドウの出来事 {
            // 閉じるボタンと Alt+F4 は、ファイルを閉じる手順(未保存なら確認)を通し、ファイルが無くなったときだけエディターを閉じる。
            WindowEvent::CloseRequested => {
                if エディター.ウィンドウを閉じる前にファイルを閉じる(今) {
                    *self = Self::閉じた(閉じた後の終わり方::閉じられた);
                    イベントループ.exit();
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(次の状態) = Self::描画を通す(エディター, イベントループ, 今) {
                    *self = 次の状態;
                }
            }
            _ => {
                if let Err(誤り) = エディター.try_onウィンドウの出来事(&ウィンドウの出来事, 今) {
                    イベントループ.exit();
                    *self = Self::止まった(誤り.into());
                }
            }
        }
    }

    fn about_to_wait(&mut self, イベントループ: &ActiveEventLoop) {
        if let Self::開いている(エディター) = self {
            if エディター.メニューからの終了が決まったか() {
                *self = Self::閉じた(閉じた後の終わり方::閉じられた);
                イベントループ.exit();
                return;
            }
            エディター.次の描画を予約する(イベントループ, Instant::now());
        }
    }
}
