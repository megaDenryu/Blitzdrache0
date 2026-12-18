//! @explain 先に動いているランチャーが無いときに、ロック、利用者ごとの設定のパス、ファイルの選び方を受け取り、ランチャーを動かす。閉じられるまで待ち、成功か停止の理由を返す。
// @explain @purpose @contract 動かすとは、ロックを取った直後に前のランチャーが残した連絡先を消し、利用者の出来事を持つイベントループを作り、前に出す頼みの待ち受けを識別子なしで始め、連絡先を書いてから、ウインドウを開いて待つことである。
// 注意: 連絡先のファイルの値は、引数のロックより先に消える(関数の中の値は、引数より先に捨てられる)。ロックを持たない間に連絡先が残る時間帯を作らないためである。値が消えるときは自分の書いたものかを確認してから消すため、この順序が崩れても、次のランチャーの連絡先を消すことはない。
use super::ランチャーerror::ランチャーError;
use super::ランチャーのイベントループの届け先def::ランチャーのイベントループの届け先;
use super::ランチャーの利用者の出来事def::ランチャーの利用者の出来事;
use super::ランチャーの受け手def::ランチャーの受け手;
use super::ランチャーの排他ロックdef::ランチャーの排他ロック;
use super::ランチャーの連絡先def::ランチャーの連絡先;
use crate::エディターのウインドウdef::エディターの停止Error;
use crate::エディターの起動エラーdef::エディターの起動Error;
use crate::前に出す頼みの通信::前に出す頼みの待ち受けdef::前に出す頼みの待ち受け;
use blitz_editor_core::エディターの利用者ごとの設定のパス;
use blitz_editor_view::ファイルの選び方;
use std::sync::Arc;
use winit::event_loop::{ControlFlow, EventLoop};

pub(super) fn try_動かして閉じられるまで待つ(
    ロック: ランチャーの排他ロック, 保存先: エディターの利用者ごとの設定のパス, 選び方: ファイルの選び方
) -> Result<(), エディターの停止Error> {
    if let Err(失敗) = ロック.try_前の起動が残した連絡先を消す() {
        log::warn!("[blitz_launcher] 前のランチャーが残した連絡先のファイルを消せなかった。この後、新しい連絡先で書き換える: {失敗}");
    }
    let イベントループ = EventLoop::<ランチャーの利用者の出来事>::with_user_event().build().map_err(エディターの起動Error::from)?;
    イベントループ.set_control_flow(ControlFlow::Wait);
    let 届け先 = Arc::new(ランチャーのイベントループの届け先::from出来事の送り手(イベントループ.create_proxy()));
    let 待ち受け = 前に出す頼みの待ち受け::try_始める(None, 届け先.clone()).map_err(ランチャーError::from)?;
    let _連絡先のファイル = ロック.try_write連絡先(&ランチャーの連絡先::from前に出す頼みのポート(待ち受け.ポート())).map_err(ランチャーError::from)?;
    let mut 受け手 = ランチャーの受け手::from保存先と選び方と届け先(保存先, 選び方, 届け先);
    イベントループ.run_app(&mut 受け手).map_err(エディターの起動Error::from)?;
    受け手.try_into結果()?;
    Ok(())
}
