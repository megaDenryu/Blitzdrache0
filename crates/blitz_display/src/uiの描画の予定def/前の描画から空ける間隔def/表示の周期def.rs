//! @purpose @explain 表示の周期: ウインドウが開いたときにいたモニタが、絵を1枚出してから次の1枚を出すまでの時間(リフレッシュレートの逆数)。
//!
//! モニタを読むのはウインドウを開いたときの1回だけである。開いた後でウインドウを別のモニタへ動かしても、周期は開いたときのモニタのまま変えない。

use std::time::Duration;

use blitz_design::{MValueObject, M不変Data};
use winit::window::Window;

/// @explain リフレッシュレートが取れないときの、表示の周期の分母(毎秒の表示の回数)。
const 既定の毎秒の表示の回数: u32 = 60;

/// @explain 表示の周期とは、モニタが絵を1枚出してから次の1枚を出すまでの時間のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 表示の周期(Duration);

impl M不変Data for 表示の周期 {}
impl MValueObject for 表示の周期 {}

impl 表示の周期 {
    /// @explain ウインドウが今いるモニタのリフレッシュレートから求める。モニタかリフレッシュレートが取れなければ60分の1秒にする。
    pub fn fromウインドウのモニタ(ウインドウ: &Window) -> Self {
        Self::fromリフレッシュレートのミリヘルツ(ウインドウ.current_monitor().and_then(|モニタ| モニタ.refresh_rate_millihertz()))
    }

    /// @explain リフレッシュレート(ミリヘルツ。1ヘルツが1000)の逆数にする。無いか0なら60分の1秒にする。
    pub fn fromリフレッシュレートのミリヘルツ(ミリヘルツ: Option<u32>) -> Self {
        match ミリヘルツ.filter(|値| *値 > 0) {
            Some(値) => Self(Duration::from_secs(1000) / 値),
            None => Self(Duration::from_secs(1) / 既定の毎秒の表示の回数),
        }
    }

    pub fn 半分の長さ(&self) -> Duration {
        self.0 / 2
    }
}
