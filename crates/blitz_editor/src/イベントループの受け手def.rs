//! イベントループの受け手: winit のイベントループが知らせる出来事を受ける最上位の型。要求の受け手と、ウィンドウの状態と、ゲートウェイを並べて持つ。
//!
//! ウィンドウの出来事はウィンドウの状態(画面なしの起動では持たない)へ配り、ゲートウェイが届けたWebの要求は要求を受けて返す係へ渡す。同じ列で処理するため、ブラウザとネイティブの操作が1つの編集ファイルを1本の列で触る(設計正本の判断1)。
//! 持たせるのは、ゲートウェイを起動する起動(画面なしの起動)だけである。ウィンドウのある起動でゲートウェイを動かすのは、設定のファイルとあわせて後の単位が行う。
//! 参照: `_doc/設計/エディターのWeb配信基盤の段1の実装の設計.md`「イベントループへ要求を送る trait と、変更の通知」。

#[path = "イベントループの受け手def/イベントループの届け先def.rs"]
pub(crate) mod イベントループの届け先def;
#[path = "イベントループの受け手def/要求を受けて返す係def.rs"]
pub(crate) mod 要求を受けて返す係def;

use blitz_editor_gateway::動いているゲートウェイ;
use blitz_editor_web_core::{起動の印, 道具の通信の変換の登録簿のビルダー};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::WindowId;

use crate::エディターのウィンドウdef::{エディターのウィンドウ, エディターの停止Error, 閉じた後の終わり方};
use crate::エディターの利用者の出来事def::エディターの利用者の出来事;
use crate::エディターの起動の仕方def::エディターの起動の仕方;
use crate::エディターの起動エラーdef::エディターの起動Error;
use 要求を受けて返す係def::要求を受けて返す係;

/// イベントループの受け手とは、要求を受けて返す係と、動いているゲートウェイ(無いこともある)と、エディターのウィンドウ(画面なしの起動では無い)の組のことである。
pub(crate) struct イベントループの受け手 {
    係: 要求を受けて返す係,
    ゲートウェイ: Option<動いているゲートウェイ>, // 画面なしの起動が持つ。止めるのは終えるの出来事を受けたときである
    ウィンドウ: Option<エディターのウィンドウ>,
}

impl イベントループの受け手 {
    /// 起動の仕方から、イベントループの受け手を作る。画面なしの起動は、ゲートウェイを起動し、配信の URL の行を標準出力へ出す。ウィンドウのある起動は、道具もゲートウェイも持たない。
    pub(crate) fn try_from起動の仕方(仕方: エディターの起動の仕方, 出来事の送り手: EventLoopProxy<エディターの利用者の出来事>) -> Result<Self, エディターの起動Error> {
        match 仕方 {
            エディターの起動の仕方::ウィンドウを開く(指定) => {
                let 登録簿 = 道具の通信の変換の登録簿のビルダー::default().try_into登録簿()?;
                Ok(Self {
                    係: 要求を受けて返す係::new(登録簿, None, 起動の印::from今の時刻と乱数の種()),
                    ゲートウェイ: None,
                    ウィンドウ: Some(エディターのウィンドウ::開く前(指定)),
                })
            }
            エディターの起動の仕方::画面なしで動かす(指定) => {
                let (係, ゲートウェイ) = 指定.try_始める(出来事の送り手)?;
                Ok(Self {
                    係,
                    ゲートウェイ: Some(ゲートウェイ),
                    ウィンドウ: None,
                })
            }
        }
    }

    /// イベントループが終わった後に呼ぶ。ウィンドウのある起動は、止まったならその理由を返す。画面なしの起動は、閉じられたとして返す。
    pub(crate) fn try_into閉じた後の終わり方(self) -> Result<閉じた後の終わり方, エディターの停止Error> {
        match self.ウィンドウ {
            Some(ウィンドウ) => ウィンドウ.try_into閉じた後の終わり方(),
            None => Ok(閉じた後の終わり方::閉じられた),
        }
    }
}

impl ApplicationHandler<エディターの利用者の出来事> for イベントループの受け手 {
    fn resumed(&mut self, イベントループ: &ActiveEventLoop) {
        if let Some(ウィンドウ) = &mut self.ウィンドウ {
            ウィンドウ.on再開(イベントループ);
        }
    }

    fn window_event(&mut self, イベントループ: &ActiveEventLoop, ウィンドウの識別子: WindowId, ウィンドウの出来事: WindowEvent) {
        if let Some(ウィンドウ) = &mut self.ウィンドウ {
            ウィンドウ.onウィンドウの出来事(イベントループ, ウィンドウの識別子, ウィンドウの出来事);
        }
    }

    fn about_to_wait(&mut self, イベントループ: &ActiveEventLoop) {
        if let Some(ウィンドウ) = &mut self.ウィンドウ {
            ウィンドウ.on待機に入る前(イベントループ);
        }
    }

    fn user_event(&mut self, イベントループ: &ActiveEventLoop, 出来事: エディターの利用者の出来事) {
        match 出来事 {
            エディターの利用者の出来事::要求が届いた(届いた) => self.係.受けて返す(届いた),
            // 保存していない変更は捨てる。保存は明示の操作である。
            エディターの利用者の出来事::終える => {
                if let Some(ゲートウェイ) = self.ゲートウェイ.take() {
                    ゲートウェイ.止める();
                }
                イベントループ.exit();
            }
        }
    }
}
