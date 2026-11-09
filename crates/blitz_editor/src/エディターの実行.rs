// 起動の仕方を受け、イベントループの生成・実行・終了後の結果の読み取りを行い、閉じた後の終わり方を返す工程を持つ。
use winit::event_loop::{ControlFlow, EventLoop};

use crate::イベントループの受け手def::イベントループの受け手;
use crate::エディターのウィンドウdef::{エディターの停止Error, 閉じた後の終わり方};
use crate::エディターの利用者の出来事def::エディターの利用者の出来事;
use crate::エディターの起動の仕方def::{エディターの実行指定, エディターの起動の仕方};
use crate::エディターの起動エラーdef::エディターの起動Error;

pub(crate) fn try_エディターを開いて閉じられるまで待つ(仕方: エディターの起動の仕方) -> Result<閉じた後の終わり方, エディターの停止Error> {
    match 仕方 {
        エディターの起動の仕方::ブリッツランチャーを開く => crate::ブリッツランチャーdef::try_開いて閉じられるまで待つ(),
        エディターの起動の仕方::ウィンドウを開く(指定) => try_エディターの指定で待つ(エディターの実行指定::ウィンドウを開く(指定)),
        エディターの起動の仕方::画面なしで動かす(指定) => try_エディターの指定で待つ(エディターの実行指定::画面なしで動かす(指定)),
    }
}
fn try_エディターの指定で待つ(仕方: エディターの実行指定) -> Result<閉じた後の終わり方, エディターの停止Error> {
    let イベントループ = EventLoop::<エディターの利用者の出来事>::with_user_event().build().map_err(エディターの起動Error::from)?;
    イベントループ.set_control_flow(ControlFlow::Wait);
    let mut 受け手 = イベントループの受け手::try_from起動の仕方(仕方, イベントループ.create_proxy())?;
    イベントループ.run_app(&mut 受け手).map_err(エディターの起動Error::from)?;
    受け手.try_into閉じた後の終わり方()
}
