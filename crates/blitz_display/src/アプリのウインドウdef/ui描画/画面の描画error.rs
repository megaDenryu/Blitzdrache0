use super::super::アプリのウインドウError;
use super::画面の応答;

/// @explain 画面を実行した後の変換またはGPUへの反映の失敗と、その画面の最後の応答。
pub struct 画面の描画Error<操作> {
    応答: 画面の応答<操作>,
    原因: アプリのウインドウError,
}

impl<操作> std::fmt::Debug for 画面の描画Error<操作> {
    fn fmt(&self, 表記: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        表記.debug_struct("画面の描画Error").field("原因", &self.原因).finish_non_exhaustive()
    }
}

impl<操作> std::fmt::Display for 画面の描画Error<操作> {
    fn fmt(&self, 表記: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.原因, 表記)
    }
}

impl<操作> std::error::Error for 画面の描画Error<操作> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.原因)
    }
}

impl<操作> 画面の描画Error<操作> {
    pub(in crate::アプリのウインドウdef) fn new(応答: 画面の応答<操作>, 原因: アプリのウインドウError) -> Self {
        Self { 応答, 原因 }
    }

    /// @purpose 描画が失敗しても操作を同じフレームで適用できるよう、応答と原因を渡す。
    pub fn into応答と原因(self) -> (画面の応答<操作>, アプリのウインドウError) {
        (self.応答, self.原因)
    }
}
