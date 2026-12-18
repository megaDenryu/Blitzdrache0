//! @explain @see 開けない音の出口: Windows 以外のビルドの音の世界の中身。値を作れない型であり、開くと常に「この OS では開けない」を返す(判断2)。
//! cpal は Windows のビルドだけに入るので、ほかの OS では受け渡しもスレッドも作らない。

use blitz_audio::音の波形;

use crate::音の出口を開けないError;

/// @explain 開けない音の出口とは、この OS では音の出口を開けないことを、値の無い型で表したもののことである。
#[derive(Debug)]
pub(crate) enum 開けない音の出口 {}

impl 開けない音の出口 {
    /// @explain 常に「この OS では開けない」を返す。
    pub(crate) fn try_開く() -> Result<Self, 音の出口を開けないError> {
        Err(音の出口を開けないError::このOSでは開けない)
    }

    /// @explain 値が無いので呼ばれない。
    pub(crate) fn 声を鳴らす(&mut self, _波形: 音の波形) {
        match *self {}
    }

    /// @explain 値が無いので呼ばれない。
    pub(crate) fn 声を止める(&mut self) {
        match *self {}
    }
}
