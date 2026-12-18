//! @explain @see 音の世界: OS の音の出口と、ミキサーを回すスレッドと、主スレッドとの受け渡しを持つ。捨てると音が止まり、スレッドが終わる(判断1・判断2・判断7)。
//! 中身は OS ごとに違う。Windows では cpal で開いた出口、ほかの OS では開けない出口である。

use blitz_audio::音の波形;

use crate::音の出口を開けないError;

#[cfg(windows)]
type このOSの音の出口 = crate::開いた音の出口def::開いた音の出口;
#[cfg(not(windows))]
type このOSの音の出口 = crate::開けない音の出口def::開けない音の出口;

/// @explain 音の世界とは、OS の音の出口と、ミキサーを回すスレッドを持ち、主スレッドから声を鳴らす・止める指示を受ける専用の領域のことである。
#[derive(Debug)]
pub struct 音の世界 {
    出口: このOSの音の出口,
}

impl 音の世界 {
    /// @explain @contract 既定の出力機器を開く。Windows 以外では常に失敗する。
    pub fn try_開く() -> Result<Self, 音の出口を開けないError> {
        Ok(Self {
            出口: このOSの音の出口::try_開く()?
        })
    }

    /// @explain 鳴っている声を止め、この波形を頭から鳴らす。
    pub fn 声を鳴らす(&mut self, 波形: 音の波形) {
        self.出口.声を鳴らす(波形);
    }

    pub fn 声を止める(&mut self) {
        self.出口.声を止める();
    }
}
