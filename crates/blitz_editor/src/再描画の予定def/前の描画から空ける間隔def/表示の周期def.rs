//! 表示の周期: ウィンドウが開いたときにいたモニタが、絵を1枚出してから次の1枚を出すまでの時間(リフレッシュレートの逆数)。
//!
//! モニタを読むのはウィンドウを開いたときの1回だけである。開いた後でウィンドウを別のモニタへ動かしても、周期は開いたときのモニタのまま変えない。

use std::time::Duration;

use blitz_design::{MValueObject, M不変Data};
use winit::window::Window;

/// リフレッシュレートが取れないときの、表示の周期の分母(毎秒の表示の回数)。
const 既定の毎秒の表示の回数: u32 = 60;

/// 表示の周期とは、モニタが絵を1枚出してから次の1枚を出すまでの時間のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 表示の周期(Duration);

impl M不変Data for 表示の周期 {}
impl MValueObject for 表示の周期 {}

impl 表示の周期 {
    /// ウィンドウが今いるモニタのリフレッシュレートから求める。モニタかリフレッシュレートが取れなければ60分の1秒にする。
    pub(crate) fn fromウィンドウのモニタ(ウィンドウ: &Window) -> Self {
        Self::fromリフレッシュレートのミリヘルツ(ウィンドウ.current_monitor().and_then(|モニタ| モニタ.refresh_rate_millihertz()))
    }

    /// リフレッシュレート(ミリヘルツ。1ヘルツが1000)の逆数にする。無いか0なら60分の1秒にする。
    pub(crate) fn fromリフレッシュレートのミリヘルツ(ミリヘルツ: Option<u32>) -> Self {
        match ミリヘルツ.filter(|値| *値 > 0) {
            Some(値) => Self(Duration::from_secs(1000) / 値),
            None => Self(Duration::from_secs(1) / 既定の毎秒の表示の回数),
        }
    }

    /// 周期の長さ。
    pub(crate) fn 長さ(&self) -> Duration {
        self.0
    }

    /// 周期の半分の長さ。
    pub(crate) fn 半分の長さ(&self) -> Duration {
        self.0 / 2
    }
}
