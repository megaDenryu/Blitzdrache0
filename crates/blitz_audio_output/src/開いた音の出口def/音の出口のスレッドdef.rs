//! 音の出口のスレッド: OS の音の出口の機器とストリームを作って持ち続ける専用のスレッドと、そのスレッドへ終わりを知らせる送信側(判断7)。
//! 機器とストリームを主スレッドで作らないのは、cpal が機器を作るスレッドで COM を STA で初期化し、そのスレッドが終わるまで持ち続けるためである。主スレッドの COM の方式は winit が決めるものなので、音の出口がそれに触れないようにする。

use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use super::cpalの出口;
use super::声の受け渡し所def::声の受け渡し所;
use crate::音の出口を開けないError;

/// 音の出口のスレッドとは、音の出口のストリームを作って持ち続けるスレッドのハンドルと、そのスレッドへ終了を知らせる送信側の組のことである。
#[derive(Debug)]
pub(super) struct 音の出口のスレッド {
    終了通知の送信側: Sender<()>,
    スレッドハンドル: Option<JoinHandle<()>>, // 終了後は None
}

impl 音の出口のスレッド {
    /// スレッドを作り、その中で既定の出力機器を開いて鳴らし始める。開けたかをスレッドから受け取ってから返す。
    pub(super) fn try_開く(受け渡し所: Arc<声の受け渡し所>) -> Result<Self, 音の出口を開けないError> {
        let (起動結果の送信側, 起動結果の受信側) = mpsc::sync_channel(1);
        let (終了通知の送信側, 終了通知の受信側) = mpsc::channel();
        let スレッドハンドル = thread::Builder::new()
            .name("音の出口".to_owned())
            .spawn(move || cpalの出口::開いて終わりまで鳴らす(受け渡し所, 起動結果の送信側, 終了通知の受信側))
            .map_err(|エラー| 音の出口を開けないError::機器を開けない {
                理由: format!("音の出口のスレッドを作れない: {エラー}"),
            })?;
        match 起動結果の受信側.recv() {
            Ok(Ok(())) => Ok(Self {
                終了通知の送信側,
                スレッドハンドル: Some(スレッドハンドル),
            }),
            Ok(Err(エラー)) => {
                let _ = スレッドハンドル.join();
                Err(エラー)
            }
            Err(_) => {
                let _ = スレッドハンドル.join();
                Err(音の出口を開けないError::機器を開けない {
                    理由: "音の出口のスレッドが、起動結果を知らせずに終わった".to_owned(),
                })
            }
        }
    }

    /// スレッドへ終了を知らせ、ストリームを破棄してスレッドが終わるまで待つ。2回目からは何もしない。
    pub(super) fn 終わらせる(&mut self) {
        let _ = self.終了通知の送信側.send(());
        if let Some(スレッドハンドル) = self.スレッドハンドル.take() {
            let _ = スレッドハンドル.join();
        }
    }
}
