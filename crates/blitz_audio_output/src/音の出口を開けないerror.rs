//! @purpose @see 音の出口(OS の音を出す機器)を開けなかったときの失敗。声を鳴らさずに続けるための理由として、ホストが1回だけログに出す(判断5)。

/// @explain 音の出口を開けないErrorとは、音の世界が OS の既定の出力機器を開けなかった失敗のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 音の出口を開けないError {
    /// @explain この OS では音の出口を開く作りになっていない(Windows のビルドだけが開ける)。
    #[error("このOSでは音の出口を開けない(Windowsだけが対応している)")]
    このOSでは開けない,
    #[error("既定の出力機器が無い")]
    出力機器が無い,
    /// @explain 機器はあったが、開けなかったか、音を出すスレッドを作れなかった。
    #[error("出力機器を開けない: {理由}")]
    機器を開けない {
        理由: String,
    },
}
