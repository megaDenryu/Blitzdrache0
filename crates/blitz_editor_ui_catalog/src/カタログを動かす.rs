// イベントループを作り、受け手を走らせて、ウインドウが閉じられるまで待つ工程。入力は無く、出力はイベントループの終わり方である。
// 待機型のイベントループは、描画を続ける理由(UIの描画の予定が答える)が無いあいだ眠る。
use winit::event_loop::{ControlFlow, EventLoop};

use crate::カタログerrordef::カタログError;
use crate::カタログの受け手def::カタログの受け手;

pub(crate) fn try_カタログのウインドウを開いて閉じられるまで待つ() -> Result<(), カタログError> {
    let イベントループ = EventLoop::new()?;
    イベントループ.set_control_flow(ControlFlow::Wait);
    let mut 受け手 = カタログの受け手::new();
    イベントループ.run_app(&mut 受け手)?;
    受け手.try_into結果()
}
