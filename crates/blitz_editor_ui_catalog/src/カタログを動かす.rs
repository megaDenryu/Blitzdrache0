// @explain @external 起動の指定から受け手を作り、イベントループを作って受け手を走らせ、ウインドウが閉じられるか書き出しを終えるまで待つ工程。入力は起動の指定、出力はイベントループの終わり方である。
// 待機型のイベントループは、描画を続ける理由(UIの描画の予定が答える)が無いあいだ眠る。
use winit::event_loop::{ControlFlow, EventLoop};

use crate::カタログerror::カタログError;
use crate::カタログの受け手def::カタログの受け手;
use crate::起動の指定def::起動の指定;

pub(crate) fn try_カタログのウインドウを開いて閉じられるまで待つ(指定: 起動の指定) -> Result<(), カタログError> {
    let mut 受け手 = カタログの受け手::try_from起動の指定(指定)?;
    let イベントループ = EventLoop::new()?;
    イベントループ.set_control_flow(ControlFlow::Wait);
    イベントループ.run_app(&mut 受け手)?;
    受け手.try_into結果()
}
