//! 音の出口のスレッド: OS の音の出口の機器とストリームを作って持ち続ける専用のスレッドと、そのスレッドへ終わりを知らせる送信側(判断7)。
//! 機器とストリームを主スレッドで作らないのは、cpal が機器を作るスレッドで COM を STA で初期化し、そのスレッドが終わるまで持ち続けるためである。主スレッドの COM の方式は winit が決めるものなので、音の出口がそれに触れないようにする。

use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

use super::cpalの出口;
use super::声の受け渡し所def::声の受け渡し所;
use crate::音の出口を開けないError;

/// 音の出口のスレッドとは、音の出口のストリームを作って持ち続けるスレッドの持ち手と、そのスレッドへ終わりを知らせる送信側の組のことである。
#[derive(Debug)]
pub(super) struct 音の出口のスレッド {
    終わりの知らせ: Sender<()>,
    持ち手: Option<JoinHandle<()>>, // 終わらせた後は無し
}

impl 音の出口のスレッド {
    /// スレッドを作り、その中で既定の出力の機器を開いて鳴らし始める。開けたかをスレッドから受け取ってから返す。
    pub(super) fn try_開く(受け渡し所: Arc<声の受け渡し所>) -> Result<Self, 音の出口を開けないError> {
        let (開けたかの知らせ, 開けたか) = mpsc::sync_channel(1);
        let (終わりの知らせ, 終わりの受信側) = mpsc::channel();
        let 持ち手 = thread::Builder::new()
            .name("音の出口".to_owned())
            .spawn(move || cpalの出口::開いて終わりまで鳴らす(受け渡し所, 開けたかの知らせ, 終わりの受信側))
            .map_err(|エラー| 音の出口を開けないError::機器を開けない { 理由: format!("音の出口のスレッドを作れない: {エラー}") })?;
        match 開けたか.recv() {
            Ok(Ok(())) => Ok(Self { 終わりの知らせ, 持ち手: Some(持ち手) }),
            Ok(Err(エラー)) => {
                let _ = 持ち手.join();
                Err(エラー)
            }
            Err(_) => {
                let _ = 持ち手.join();
                Err(音の出口を開けないError::機器を開けない { 理由: "音の出口のスレッドが、開けたかを知らせずに終わった".to_owned() })
            }
        }
    }

    /// スレッドへ終わりを知らせ、ストリームを捨ててスレッドが終わるまで待つ。2回目からは何もしない。
    pub(super) fn 終わらせる(&mut self) {
        let _ = self.終わりの知らせ.send(());
        if let Some(持ち手) = self.持ち手.take() {
            let _ = 持ち手.join();
        }
    }
}
