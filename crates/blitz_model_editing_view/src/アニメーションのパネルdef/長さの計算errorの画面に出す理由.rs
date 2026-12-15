//! 長さの計算Errorの画面に出す理由。長さの規則の誤りは読み替えの理由を使う。

use blitz_editor_view::{画面に出す理由, 画面の文};

use super::秒の文字列のparse_error::秒の文字列のparseError;
use super::長さの計算error::長さの計算Error;
use crate::誤りを画面の理由にする;

impl 画面に出す理由 for 長さの計算Error {
    fn 理由の文(&self) -> 画面の文 {
        match self {
            Self::秒の文字列を読めない(秒の文字列のparseError::数でない) => 画面の文::from定数("秒を10進の数として読めません。"),
            Self::秒の文字列を読めない(秒の文字列のparseError::小数の桁が多すぎる) => 画面の文::from定数("小数点以下の桁が多すぎます。"),
            Self::秒の文字列を読めない(秒の文字列のparseError::大きすぎる) => 画面の文::from定数("秒が大きすぎます。"),
            Self::長さにできない(エラー) => エラー.to画面の理由().理由の文(),
        }
    }

    fn 次にすること(&self) -> Option<画面の文> {
        match self {
            Self::秒の文字列を読めない(秒の文字列のparseError::数でない) => Some(画面の文::from定数("秒を10進の数で入力してください(例: 1.5)。")),
            Self::秒の文字列を読めない(秒の文字列のparseError::小数の桁が多すぎる) => Some(画面の文::from定数("小数点以下は9桁までで入力してください。")),
            Self::秒の文字列を読めない(秒の文字列のparseError::大きすぎる) => Some(画面の文::from定数("もっと小さい秒を入力してください。")),
            Self::長さにできない(エラー) => エラー.to画面の理由().次にすること(),
        }
    }
}
